use zeroize::Zeroizing;

use super::{Asset, Error, Identity, LockedProfile};
use crate::crypto;
use crate::cv_data::CvData;
use std::path::Path;

/// A decrypted profile holding its CV data and the key needed to save it.
pub struct UnlockedProfile {
    // Identity
    identity: Identity,

    // Data
    data: CvData,
    initial_data_hash: blake3::Hash,

    // Security
    salt: crypto::Salt,
    key: Zeroizing<crypto::DerivedKey>,
}

impl UnlockedProfile {
    pub(super) fn new(
        identity: Identity,
        data: CvData,
        salt: crypto::Salt,
        key: Zeroizing<crypto::DerivedKey>,
    ) -> Result<Self, Error> {
        let initial_data_hash = data.content_hash()?;

        Ok(UnlockedProfile {
            identity,
            data,
            initial_data_hash,
            salt,
            key,
        })
    }

    /// Returns the identity of the profile.
    pub fn identity(&self) -> &Identity {
        &self.identity
    }

    /// Returns the CV data of the profile.
    pub fn data(&self) -> &CvData {
        &self.data
    }

    /// Returns the CV data of the profile for modification.
    pub fn data_mut(&mut self) -> &mut CvData {
        &mut self.data
    }

    fn refresh_data_hash(&mut self) -> Result<(), Error> {
        self.initial_data_hash = self.data.content_hash()?;

        Ok(())
    }

    /// Tells whether the CV data changed since it was loaded or last saved.
    pub fn is_modified(&self) -> Result<bool, Error> {
        Ok(self.data.content_hash()? != self.initial_data_hash)
    }

    pub(super) fn lock(self) -> LockedProfile {
        LockedProfile::new(self.identity)
    }

    /// Encrypts the CV data and writes it into the profile folder.
    pub fn save(&mut self, profile_dir: &Path) -> Result<(), Error> {
        let plaintext = self.data.to_bytes()?;
        let key_blob = crypto::encrypt_with_key(&self.key, &plaintext)?;

        let mut blob = Vec::with_capacity(self.salt.len() + key_blob.len());
        blob.extend_from_slice(&self.salt);
        blob.extend_from_slice(&key_blob);

        std::fs::write(super::data_path(profile_dir), blob)?;

        self.refresh_data_hash()?;

        Ok(())
    }

    /// Encrypts an asset and stores it in the profile folder.
    pub fn save_asset(&self, profile_dir: &Path, asset: &Asset) -> Result<(), Error> {
        let assets_dir = super::assets_dir(profile_dir);

        std::fs::create_dir_all(&assets_dir)?;

        let blob = crypto::encrypt_with_key(&self.key, asset.bytes())?;

        std::fs::write(assets_dir.join(asset.name()), blob)?;

        Ok(())
    }

    /// Reads and decrypts a stored asset by file name.
    pub fn load_asset(&self, profile_dir: &Path, filename: &str) -> Result<Asset, Error> {
        let blob = std::fs::read(super::assets_dir(profile_dir).join(filename))?;

        Ok(Asset::new(
            filename.to_owned(),
            crypto::decrypt_with_key(&self.key, &blob)?,
        ))
    }
}
