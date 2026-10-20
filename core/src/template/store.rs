use crate::{cv_data::CvData, profile::Asset};

use super::{Error, RenderedTemplate, Template};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// Every template found in the templates folder.
pub struct Store {
    templates: HashMap<PathBuf, Template>,
}

impl Store {
    /// Scans the templates folder, returning the store and a warning for each broken template.
    pub fn load(templates_dir: &Path) -> Result<(Self, Vec<(PathBuf, Error)>), Error> {
        std::fs::create_dir_all(templates_dir)?;

        let mut templates: HashMap<PathBuf, Template> = HashMap::new();

        let mut marker_warnings: Vec<(PathBuf, Error)> = Vec::new();

        for entry in std::fs::read_dir(templates_dir)? {
            let template_dir = entry?.path();

            if !template_dir.is_dir() {
                continue;
            }

            match Template::load(&template_dir) {
                Ok(t) => {
                    templates.insert(template_dir, t);
                }
                Err(Error::NoMarker) => {
                    continue;
                }
                Err(e) => marker_warnings.push((template_dir, e)),
            }
        }

        Ok((Store { templates }, marker_warnings))
    }

    /// Returns the template of the given folder, if any.
    pub fn template(&self, template_dir: &Path) -> Option<&Template> {
        self.templates.get(template_dir)
    }

    /// Lists every template with its folder.
    pub fn all_templates(&self) -> Vec<(&Path, &Template)> {
        self.templates
            .iter()
            .map(|(path, template)| (path.as_path(), template))
            .collect()
    }

    /// Renders the template of the given folder with the CV data and assets.
    pub fn render(
        &self,
        template_dir: &Path,
        cv_data: &CvData,
        assets: &[Asset],
    ) -> Result<RenderedTemplate, Error> {
        let template = self.templates.get(template_dir).ok_or(Error::NotFound)?;

        template.render(template_dir, cv_data, assets)
    }

    /// Deletes a template folder from disk and forgets the template.
    pub fn delete_template(&mut self, template_dir: &Path) -> Result<(), Error> {
        if !self.templates.contains_key(template_dir) {
            return Err(Error::NotFound);
        }

        std::fs::remove_dir_all(template_dir)?;

        self.templates.remove(template_dir);

        Ok(())
    }
}
