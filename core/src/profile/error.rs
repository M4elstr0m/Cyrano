/// Errors raised while managing profiles.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A filesystem operation failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// The system clock is set before the Unix epoch.
    #[error(transparent)]
    Time(#[from] std::time::SystemTimeError),

    /// A TOML file could not be parsed.
    #[error(transparent)]
    Parse(#[from] toml::de::Error),

    /// A value could not be serialized to TOML.
    #[error(transparent)]
    Serialize(#[from] toml::ser::Error),

    /// A cryptographic operation failed.
    #[error(transparent)]
    Crypto(#[from] crate::crypto::Error),

    /// CV data could not be serialized or deserialized.
    #[error(transparent)]
    CvData(#[from] crate::cv_data::Error),

    /// The profile data file is corrupted or truncated.
    #[error("profile data is corrupted or truncated")]
    CorruptedProfileFile,

    /// The profile folder has no identity marker file.
    #[error("profile folder does not contain an identity marker file")]
    NoIdentity,

    // mostly because no valid name
    /// The profile identity is malformed, for example with a blank name.
    #[error("profile's identity is corrupted or malformed")]
    InvalidIdentity,

    /// No profile exists at the given location.
    #[error("no profile was found at this location")]
    NotFound,

    /// An asset has a file format that is not recognized.
    #[error("an asset format is not recognized")]
    UnrecognizedAssetFormat,
}
