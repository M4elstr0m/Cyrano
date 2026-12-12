use crate::{crypto, cv_data::CvData};

use super::{Error, Identity, LockedProfile, UnlockedProfile};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// Every profile found in the profiles folder, either locked or unlocked.
pub struct Store {
    profiles_dir: PathBuf,
    locked: HashMap<PathBuf, LockedProfile>,
    unlocked: HashMap<PathBuf, UnlockedProfile>,
}

impl Store {
    /// Scans the profiles folder, returning the store and a warning for each unreadable profile.
    pub fn load(profiles_dir: &Path) -> Result<(Self, Vec<(PathBuf, Error)>), Error> {
        std::fs::create_dir_all(profiles_dir)?;

        let mut locked: HashMap<PathBuf, LockedProfile> = HashMap::new();

        let mut identity_warnings: Vec<(PathBuf, Error)> = Vec::new();

        for entry in std::fs::read_dir(profiles_dir)? {
            let profile_dir = entry?.path();

            if !profile_dir.is_dir() {
                continue;
            }

            match Identity::load(&profile_dir) {
                Ok(identity) => {
                    locked.insert(profile_dir, LockedProfile::new(identity));
                }
                Err(Error::NoIdentity) => {
                    // just check for data to decide whether warn or not
                    if super::data_path(&profile_dir).exists() {
                        identity_warnings.push((profile_dir, Error::NoIdentity));
                    }
                    continue;
                }
                Err(e) => identity_warnings.push((profile_dir, e)),
            }
        }

        Ok((
            Store {
                profiles_dir: profiles_dir.to_path_buf(),
                locked,
                unlocked: HashMap::new(),
            },
            identity_warnings,
        ))
    }

    /// Creates a new password-protected profile and leaves it unlocked.
    pub fn create_profile(&mut self, name: String, password: &str) -> Result<PathBuf, Error> {
        let identity = Identity::new(name.clone())?;
        let profile_dir = self.profiles_dir.join(identity.generate_folder_name()?);
        std::fs::create_dir_all(&profile_dir)?;
        identity.save(&profile_dir)?;

        let salt = crypto::generate_salt()?;
        let key = crypto::derive_key(password, &salt)?;

        let data = CvData::new(name);

        let mut profile = UnlockedProfile::new(identity, data, salt, key)?;
        profile.save(&profile_dir)?;

        self.unlocked.insert(profile_dir.clone(), profile);

        Ok(profile_dir)
    }

    /// Lists every locked profile with its folder.
    pub fn all_locked(&self) -> Vec<(&Path, &LockedProfile)> {
        self.locked
            .iter()
            .map(|(path, profile)| (path.as_path(), profile))
            .collect()
    }

    /// Lists every unlocked profile with its folder.
    pub fn all_unlocked(&self) -> Vec<(&Path, &UnlockedProfile)> {
        self.unlocked
            .iter()
            .map(|(path, profile)| (path.as_path(), profile))
            .collect()
    }

    /// Returns the locked profile of the given folder, if any.
    pub fn locked(&self, profile_dir: &Path) -> Option<&LockedProfile> {
        self.locked.get(profile_dir)
    }

    /// Returns the locked profile of the given folder for modification, if any.
    pub fn locked_mut(&mut self, profile_dir: &Path) -> Option<&mut LockedProfile> {
        self.locked.get_mut(profile_dir)
    }

    /// Returns the unlocked profile of the given folder, if any.
    pub fn unlocked(&self, profile_dir: &Path) -> Option<&UnlockedProfile> {
        self.unlocked.get(profile_dir)
    }

    /// Returns the unlocked profile of the given folder for modification, if any.
    pub fn unlocked_mut(&mut self, profile_dir: &Path) -> Option<&mut UnlockedProfile> {
        self.unlocked.get_mut(profile_dir)
    }

    /// Drops the decryption key of a profile and moves it back to the locked set.
    pub fn lock_profile(&mut self, profile_dir: &Path) -> Result<(), Error> {
        let unlocked = self.unlocked.remove(profile_dir).ok_or(Error::NotFound)?;

        self.locked
            .insert(profile_dir.to_path_buf(), unlocked.lock());

        Ok(())
    }

    /// Decrypts a profile with its password and moves it to the unlocked set.
    pub fn unlock_profile(&mut self, profile_dir: &Path, password: &str) -> Result<(), Error> {
        let locked = self.locked.get(profile_dir).ok_or(Error::NotFound)?;

        let unlocked = locked.unlock(profile_dir, password)?;

        self.locked.remove(profile_dir);
        self.unlocked.insert(profile_dir.to_path_buf(), unlocked);

        Ok(())
    }

    /// Deletes a profile folder from disk and forgets the profile.
    pub fn delete_profile(&mut self, profile_dir: &Path) -> Result<(), Error> {
        if !self.locked.contains_key(profile_dir) && !self.unlocked.contains_key(profile_dir) {
            return Err(Error::NotFound);
        }

        std::fs::remove_dir_all(profile_dir)?;

        self.locked.remove(profile_dir);
        self.unlocked.remove(profile_dir);

        Ok(())
    }
}
