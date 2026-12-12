/// Errors raised by the cryptographic primitives.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The encrypted blob is too short to hold a nonce.
    #[error("blob is too short to contain a salt and nonce")]
    InvalidBlob,

    /// Key derivation failed.
    #[error(transparent)]
    Argon2(#[from] argon2::Error),

    /// The system random generator failed.
    #[error(transparent)]
    Random(#[from] getrandom::Error),

    /// Encryption or decryption failed, for example because of a wrong key.
    #[error(transparent)]
    Chacha(#[from] chacha20poly1305::Error),
}
