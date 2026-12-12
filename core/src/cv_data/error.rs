/// Errors raised while handling CV data.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// CV data could not be serialized or deserialized.
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
}
