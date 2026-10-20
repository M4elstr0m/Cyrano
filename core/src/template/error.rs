/// Errors raised while loading, rendering or converting templates.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A filesystem operation failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// The template marker file could not be parsed.
    #[error(transparent)]
    Parse(#[from] toml::de::Error),

    /// A value could not be serialized to TOML.
    #[error(transparent)]
    Serialize(#[from] toml::ser::Error),

    /// Rendering the template failed.
    #[error(transparent)]
    Tera(#[from] tera::Error),

    /// Converting the rendered HTML to PDF failed.
    #[error(transparent)]
    Mestra(#[from] mestra_core::Error),

    /// The template folder has no marker file.
    #[error("template folder does not contain a marker file")]
    NoMarker,

    // mostly because no valid name
    /// The marker file is malformed, for example with a blank name.
    #[error("template's marker file is corrupted or malformed")]
    InvalidMarker,

    /// The marker file does not point to an existing entry file.
    #[error("template's marker file has no valid template entry point")]
    NoEntry,

    // mostly security issues
    /// The entry file has an unsupported or unsafe form.
    #[error("template entry file is corrupted or malformed")]
    InvalidEntry,

    /// No template exists at the given location.
    #[error("no template was found at this location")]
    NotFound,

    /// A required asset was not provided.
    #[error("asset is missing")]
    MissingAsset(String),

    /// A provided asset has an unsupported format.
    #[error("asset is not supported")]
    BadAsset(String),
}
