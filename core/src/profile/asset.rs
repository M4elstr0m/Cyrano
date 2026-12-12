use super::Error;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

/// A named binary file stored with a profile, such as a profile picture.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    name: String,
    bytes: Vec<u8>,
}

impl Asset {
    /// Creates an asset from a file name and its raw bytes.
    pub fn new(name: String, bytes: Vec<u8>) -> Self {
        Self { name, bytes }
    }

    /// Returns the file name of the asset.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the raw bytes of the asset.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn mime_type(&self) -> Option<&'static str> {
        if is_svg(&self.bytes) {
            Some("image/svg+xml")
        } else {
            infer::get(&self.bytes).map(|kind| kind.mime_type())
        }
    }

    /// Encodes the asset as a base64 data URI, failing if its format is not recognized.
    pub fn data_uri(&self) -> Result<String, Error> {
        let mime = self.mime_type().ok_or(Error::UnrecognizedAssetFormat)?;

        Ok(format!(
            "data:{mime};base64,{}",
            STANDARD.encode(&self.bytes)
        ))
    }
}

fn is_svg(bytes: &[u8]) -> bool {
    let sample_len = bytes.len().min(512);
    String::from_utf8_lossy(&bytes[..sample_len])
        .to_ascii_lowercase()
        .contains("<svg")
}
