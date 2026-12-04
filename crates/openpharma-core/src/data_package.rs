use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;

const MAGIC: &[u8; 8] = b"OPDATA1\n";
const MAX_HEADER_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPackageHeader {
    pub format_version: u32,
    pub data_version: String,
    pub schema_version: i64,
    pub database_file_sha256: String,
    pub database_content_sha256: String,
    pub manifest: Value,
}

#[derive(Debug, Error, PartialEq)]
pub enum DataPackageError {
    #[error("data package magic is invalid")]
    InvalidMagic,
    #[error("data package header is missing or too large")]
    InvalidHeaderLength,
    #[error("data package header is not valid JSON: {0}")]
    InvalidHeader(String),
    #[error("unsupported data package format version {0}")]
    UnsupportedFormat(u32),
    #[error("data package is missing its SQLite database")]
    MissingDatabase,
    #[error("database file SHA-256 does not match its manifest")]
    ChecksumMismatch,
    #[error("database content checksum does not match its manifest")]
    ManifestMismatch,
}

pub fn decode_data_package(bytes: &[u8]) -> Result<(DataPackageHeader, &[u8]), DataPackageError> {
    if bytes.get(..MAGIC.len()) != Some(MAGIC.as_slice()) {
        return Err(DataPackageError::InvalidMagic);
    }
    let length_bytes: [u8; 4] = bytes
        .get(MAGIC.len()..MAGIC.len() + 4)
        .ok_or(DataPackageError::InvalidHeaderLength)?
        .try_into()
        .map_err(|_| DataPackageError::InvalidHeaderLength)?;
    let header_length = u32::from_le_bytes(length_bytes) as usize;
    if header_length == 0 || header_length > MAX_HEADER_BYTES {
        return Err(DataPackageError::InvalidHeaderLength);
    }
    let header_start = MAGIC.len() + 4;
    let database_start = header_start + header_length;
    let header_bytes = bytes
        .get(header_start..database_start)
        .ok_or(DataPackageError::InvalidHeaderLength)?;
    let database_bytes = bytes
        .get(database_start..)
        .filter(|payload| !payload.is_empty())
        .ok_or(DataPackageError::MissingDatabase)?;
    let header: DataPackageHeader = serde_json::from_slice(header_bytes)
        .map_err(|error| DataPackageError::InvalidHeader(error.to_string()))?;
    if header.format_version != 1 {
        return Err(DataPackageError::UnsupportedFormat(header.format_version));
    }
    if header.data_version.trim().is_empty() {
        return Err(DataPackageError::InvalidHeader(
            "dataVersion is empty".into(),
        ));
    }
    if sha256_hex(database_bytes) != header.database_file_sha256 {
        return Err(DataPackageError::ChecksumMismatch);
    }
    if header
        .manifest
        .get("database_content_sha256")
        .and_then(Value::as_str)
        != Some(header.database_content_sha256.as_str())
    {
        return Err(DataPackageError::ManifestMismatch);
    }
    Ok((header, database_bytes))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn package(database: &[u8]) -> Vec<u8> {
        let content_hash = "content-hash";
        let header = DataPackageHeader {
            format_version: 1,
            data_version: "2026.12-test".into(),
            schema_version: 11,
            database_file_sha256: sha256_hex(database),
            database_content_sha256: content_hash.into(),
            manifest: json!({"database_content_sha256": content_hash}),
        };
        let header = serde_json::to_vec(&header).unwrap();
        let mut bytes = MAGIC.to_vec();
        bytes.extend_from_slice(&(header.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&header);
        bytes.extend_from_slice(database);
        bytes
    }

    #[test]
    fn package_decoder_checks_header_and_database_hash() {
        let bytes = package(b"sqlite payload");
        let (header, database) = decode_data_package(&bytes).unwrap();
        assert_eq!(header.data_version, "2026.12-test");
        assert_eq!(database, b"sqlite payload");
        let mut changed = bytes;
        *changed.last_mut().unwrap() ^= 1;
        assert_eq!(
            decode_data_package(&changed),
            Err(DataPackageError::ChecksumMismatch)
        );
    }

    #[test]
    fn package_decoder_rejects_truncated_and_unknown_formats() {
        assert_eq!(
            decode_data_package(b"bad"),
            Err(DataPackageError::InvalidMagic)
        );
        let mut bytes = package(b"db");
        bytes[12] = b'!';
        assert!(matches!(
            decode_data_package(&bytes),
            Err(DataPackageError::InvalidHeader(_))
        ));
    }
}
