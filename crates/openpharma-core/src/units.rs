use std::{fmt, str::FromStr};

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Metric {
    Ki,
    Kd,
    Ic50,
    Ec50,
    Ac50,
    Emax,
    AssociationRateConstant,
    DissociationRateConstant,
}

impl Metric {
    pub fn px_label(self) -> Option<&'static str> {
        match self {
            Self::Ki => Some("pKi"),
            Self::Kd => Some("pKd"),
            Self::Ic50 => Some("pIC50"),
            Self::Ec50 => Some("pEC50"),
            Self::Ac50 => Some("pAC50"),
            Self::Emax | Self::AssociationRateConstant | Self::DissociationRateConstant => None,
        }
    }
}

impl fmt::Display for Metric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ki => "Ki",
            Self::Kd => "Kd",
            Self::Ic50 => "IC50",
            Self::Ec50 => "EC50",
            Self::Ac50 => "AC50",
            Self::Emax => "Emax",
            Self::AssociationRateConstant => "kon",
            Self::DissociationRateConstant => "koff",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Qualifier {
    LessThan,
    GreaterThan,
    Approximate,
    Exact,
    Interval,
}

impl Qualifier {
    fn reciprocal(self) -> Self {
        match self {
            Self::LessThan => Self::GreaterThan,
            Self::GreaterThan => Self::LessThan,
            other => other,
        }
    }
}

impl fmt::Display for Qualifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LessThan => "<",
            Self::GreaterThan => ">",
            Self::Approximate => "~",
            Self::Exact => "=",
            Self::Interval => "interval",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcentrationUnit {
    Molar,
    Millimolar,
    Micromolar,
    Nanomolar,
    Picomolar,
    Femtomolar,
}

impl ConcentrationUnit {
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Molar => "M",
            Self::Millimolar => "mM",
            Self::Micromolar => "µM",
            Self::Nanomolar => "nM",
            Self::Picomolar => "pM",
            Self::Femtomolar => "fM",
        }
    }

    const fn molar_factor(self) -> f64 {
        match self {
            Self::Molar => 1.0,
            Self::Millimolar => 1e-3,
            Self::Micromolar => 1e-6,
            Self::Nanomolar => 1e-9,
            Self::Picomolar => 1e-12,
            Self::Femtomolar => 1e-15,
        }
    }
}

impl FromStr for ConcentrationUnit {
    type Err = ConversionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "M" | "mol/L" => Ok(Self::Molar),
            "mM" | "mmol/L" => Ok(Self::Millimolar),
            "µM" | "μM" | "uM" | "umol/L" => Ok(Self::Micromolar),
            "nM" | "nmol/L" => Ok(Self::Nanomolar),
            "pM" | "pmol/L" => Ok(Self::Picomolar),
            "fM" | "fmol/L" => Ok(Self::Femtomolar),
            unknown => Err(ConversionError::UnknownUnit(unknown.to_owned())),
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum ConversionError {
    #[error("concentration must be a finite positive number, got {0}")]
    InvalidConcentration(f64),
    #[error(
        "an interval requires finite positive bounds with lower <= upper (got {lower}, {upper})"
    )]
    InvalidInterval { lower: f64, upper: f64 },
    #[error("metric {0} is not a concentration metric and has no pX conversion")]
    UnsupportedMetric(Metric),
    #[error("unknown or ambiguous unit: {0}")]
    UnknownUnit(String),
    #[error("pX value must be finite, got {0}")]
    InvalidPx(f64),
}

/// A concentration observation; `lower` is the reported limit for scalar qualifiers.
/// For an interval it is the lower endpoint and `upper` must be present.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QualifiedConcentration {
    pub qualifier: Qualifier,
    pub lower: f64,
    pub upper: Option<f64>,
    pub unit: ConcentrationUnit,
}

impl QualifiedConcentration {
    pub fn new(
        qualifier: Qualifier,
        lower: f64,
        upper: Option<f64>,
        unit: ConcentrationUnit,
    ) -> Result<Self, ConversionError> {
        validate_positive(lower)?;
        match (qualifier, upper) {
            (Qualifier::Interval, Some(high))
                if high.is_finite() && high > 0.0 && lower <= high => {}
            (Qualifier::Interval, Some(high)) => {
                return Err(ConversionError::InvalidInterval { lower, upper: high });
            }
            (Qualifier::Interval, None) => {
                return Err(ConversionError::InvalidInterval {
                    lower,
                    upper: f64::NAN,
                });
            }
            (_, Some(high)) => return Err(ConversionError::InvalidInterval { lower, upper: high }),
            (_, None) => {}
        }
        Ok(Self {
            qualifier,
            lower,
            upper,
            unit,
        })
    }

    pub fn convert_to(self, unit: ConcentrationUnit) -> Self {
        let ratio = self.unit.molar_factor() / unit.molar_factor();
        Self {
            qualifier: self.qualifier,
            lower: self.lower * ratio,
            upper: self.upper.map(|high| high * ratio),
            unit,
        }
    }

    pub fn to_px(self, metric: Metric) -> Result<QualifiedPx, ConversionError> {
        if metric.px_label().is_none() {
            return Err(ConversionError::UnsupportedMetric(metric));
        }
        let molar = self.convert_to(ConcentrationUnit::Molar);
        let to_px = |concentration: f64| -concentration.log10();
        let (lower, upper) = match (self.qualifier, molar.upper) {
            (Qualifier::Interval, Some(high)) => (to_px(high), Some(to_px(molar.lower))),
            (_, None) => (to_px(molar.lower), None),
            _ => unreachable!("constructor validates interval shape"),
        };
        Ok(QualifiedPx {
            metric,
            qualifier: self.qualifier.reciprocal(),
            lower,
            upper,
        })
    }
}

/// pX value tied to its originating metric; Ki, Kd, IC50, EC50, and AC50 stay distinct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QualifiedPx {
    pub metric: Metric,
    pub qualifier: Qualifier,
    pub lower: f64,
    pub upper: Option<f64>,
}

impl QualifiedPx {
    pub fn to_concentration(
        self,
        unit: ConcentrationUnit,
    ) -> Result<QualifiedConcentration, ConversionError> {
        if self.metric.px_label().is_none() {
            return Err(ConversionError::UnsupportedMetric(self.metric));
        }
        if !self.lower.is_finite() {
            return Err(ConversionError::InvalidPx(self.lower));
        }
        let (lower, upper) = match (self.qualifier, self.upper) {
            (Qualifier::Interval, Some(high)) if high.is_finite() && self.lower <= high => {
                (10_f64.powf(-high), Some(10_f64.powf(-self.lower)))
            }
            (Qualifier::Interval, Some(high)) => {
                return Err(ConversionError::InvalidInterval {
                    lower: self.lower,
                    upper: high,
                });
            }
            (Qualifier::Interval, None) => {
                return Err(ConversionError::InvalidInterval {
                    lower: self.lower,
                    upper: f64::NAN,
                });
            }
            (_, Some(high)) => {
                return Err(ConversionError::InvalidInterval {
                    lower: self.lower,
                    upper: high,
                });
            }
            (_, None) => (10_f64.powf(-self.lower), None),
        };
        let concentration = QualifiedConcentration::new(
            self.qualifier.reciprocal(),
            lower,
            upper,
            ConcentrationUnit::Molar,
        )?;
        Ok(concentration.convert_to(unit))
    }
}

fn validate_positive(value: f64) -> Result<(), ConversionError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(ConversionError::InvalidConcentration(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn hand_calculated_unit_and_px_examples() {
        let value =
            QualifiedConcentration::new(Qualifier::Exact, 10.0, None, ConcentrationUnit::Nanomolar)
                .unwrap();
        assert_eq!(value.convert_to(ConcentrationUnit::Molar).lower, 1e-8);
        assert!((value.to_px(Metric::Ki).unwrap().lower - 8.0).abs() < 1e-12);
        assert!((value.to_px(Metric::Ic50).unwrap().lower - 8.0).abs() < 1e-12);
        assert_eq!(Metric::Ki.px_label(), Some("pKi"));
        assert_eq!(Metric::Kd.px_label(), Some("pKd"));
        assert_eq!(Metric::Ic50.px_label(), Some("pIC50"));
        assert_eq!(Metric::Ec50.px_label(), Some("pEC50"));
        assert_eq!(Metric::Ac50.px_label(), Some("pAC50"));
    }

    #[test]
    fn limits_reverse_direction_when_converted_to_px() {
        let below = QualifiedConcentration::new(
            Qualifier::LessThan,
            10.0,
            None,
            ConcentrationUnit::Nanomolar,
        )
        .unwrap()
        .to_px(Metric::Kd)
        .unwrap();
        assert_eq!(below.qualifier, Qualifier::GreaterThan);
        assert!((below.lower - 8.0).abs() < 1e-12);

        let interval = QualifiedConcentration::new(
            Qualifier::Interval,
            1.0,
            Some(100.0),
            ConcentrationUnit::Nanomolar,
        )
        .unwrap()
        .to_px(Metric::Ic50)
        .unwrap();
        assert_eq!(interval.qualifier, Qualifier::Interval);
        assert!((interval.lower - 7.0).abs() < 1e-12);
        assert!((interval.upper.unwrap() - 9.0).abs() < 1e-12);
    }

    #[test]
    fn rejects_metrics_that_are_not_concentrations() {
        let value =
            QualifiedConcentration::new(Qualifier::Exact, 1.0, None, ConcentrationUnit::Molar)
                .unwrap();
        assert_eq!(
            value.to_px(Metric::Emax),
            Err(ConversionError::UnsupportedMetric(Metric::Emax))
        );
        assert_eq!(
            value.to_px(Metric::AssociationRateConstant),
            Err(ConversionError::UnsupportedMetric(
                Metric::AssociationRateConstant
            ))
        );
    }

    #[test]
    fn rejects_unknown_units_and_invalid_values() {
        assert_eq!(
            "mg/mL".parse::<ConcentrationUnit>(),
            Err(ConversionError::UnknownUnit("mg/mL".into()))
        );
        assert!(matches!(
            QualifiedConcentration::new(Qualifier::Exact, 0.0, None, ConcentrationUnit::Molar),
            Err(ConversionError::InvalidConcentration(_))
        ));
        assert!(matches!(
            QualifiedConcentration::new(
                Qualifier::Interval,
                5.0,
                Some(2.0),
                ConcentrationUnit::Molar
            ),
            Err(ConversionError::InvalidInterval { .. })
        ));
    }

    proptest! {
        #[test]
        fn concentration_unit_roundtrip_is_stable(value in 1e-12f64..1e3) {
            let original = QualifiedConcentration::new(Qualifier::Exact, value, None, ConcentrationUnit::Molar).unwrap();
            let roundtrip = original.convert_to(ConcentrationUnit::Nanomolar).convert_to(ConcentrationUnit::Molar);
            prop_assert!((roundtrip.lower / value - 1.0).abs() < 1e-12);
            prop_assert_eq!(roundtrip.qualifier, Qualifier::Exact);
        }

        #[test]
        fn p_x_roundtrip_preserves_concentration(value in 1e-15f64..1e-1) {
            let original = QualifiedConcentration::new(Qualifier::Exact, value, None, ConcentrationUnit::Molar).unwrap();
            let recovered = original.to_px(Metric::Ki).unwrap().to_concentration(ConcentrationUnit::Molar).unwrap();
            prop_assert!((recovered.lower / value - 1.0).abs() < 1e-12);
        }

        #[test]
        fn more_concentrated_means_lower_p_x(low in 1e-15f64..1e-6, factor in 1.01f64..100.0) {
            let high = low * factor;
            let lower_px = QualifiedConcentration::new(Qualifier::Exact, low, None, ConcentrationUnit::Molar).unwrap().to_px(Metric::Kd).unwrap().lower;
            let higher_px = QualifiedConcentration::new(Qualifier::Exact, high, None, ConcentrationUnit::Molar).unwrap().to_px(Metric::Kd).unwrap().lower;
            prop_assert!(higher_px < lower_px);
        }
    }
}
