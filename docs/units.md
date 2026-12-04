# Concentration and pX conversions

The implementation is in `crates/openpharma-core/src/units.rs`. The reported value, original unit, and qualifier remain separate from any converted value; callers should persist the original fields unchanged and store normalized output separately.

## Concentration units

Supported units and factors to molar concentration are:

| Unit | Factor to M |
| --- | ---: |
| M | 1 |
| mM | 10⁻³ |
| µM | 10⁻⁶ |
| nM | 10⁻⁹ |
| pM | 10⁻¹² |
| fM | 10⁻¹⁵ |

For a source value `x` in unit `u`, the value in molar is `x × factor(u)`. Conversion from molar to unit `v` is `x_M / factor(v)`. Parsing accepts these symbols, `uM`/`μM` for micromolar, and the corresponding `mol/L` spellings. Unknown or ambiguous strings return an error. No mass concentration is converted to molar without a molecular mass supplied as explicit, separately sourced input.

## pX metrics

For a positive concentration `c` expressed in molar, `pX = −log₁₀(c)`. The result is labeled by the original metric: Ki → pKi, Kd → pKd, IC50 → pIC50, EC50 → pEC50, and AC50 → pAC50. These labels remain distinct. The API does not provide conversions between Ki, Kd, IC50, EC50, or AC50.

The inverse operation is `c = 10^(−pX)` molar. Both directions preserve the metric tag. Emax, association rate constants (`kon`), and dissociation rate constants (`koff`) are not concentration metrics and are rejected for pX conversion. Their separate dimensional conversion rules are not implemented here.

## Qualifiers and intervals

`<`, `>`, `~`, and `=` are represented as `LessThan`, `GreaterThan`, `Approximate`, and `Exact`. An interval stores both endpoints. Unit scaling preserves the qualifier. Because `−log₁₀` is decreasing, `< c` becomes `> pX(c)` and `> c` becomes `< pX(c)`. An interval `[low, high]` becomes `[pX(high), pX(low)]`; approximate and exact qualifiers remain approximate and exact.

Inputs must be finite and positive, and interval bounds must be ordered. A missing source value remains `NULL` in storage; it is not passed to a numeric conversion or replaced with zero.

## Verification

Unit tests include hand-calculated reference values, property-based concentration and pX round trips, monotonicity, qualifier direction, and rejection of invalid units and non-concentration metrics.
