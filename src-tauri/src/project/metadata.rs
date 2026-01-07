use anyhow::{Context, Result};
use chrono::NaiveDate;
use log::debug;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BinderItem {
    #[serde(rename = "id")]
    pub mId: Uuid,

    #[serde(rename = "children", default)]
    pub mChildren: Vec<BinderItem>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectMetadata {
    #[serde(rename = "title")]
    pub mTitle: String,

    #[serde(rename = "author")]
    pub mAuthor: String,

    #[serde(rename = "summary", default)]
    pub mSummary: String,

    #[serde(rename = "created")]
    pub mCreated: NaiveDate,

    #[serde(rename = "modified")]
    pub mModified: NaiveDate,

    #[serde(rename = "binder", default)]
    pub mBinder: Vec<BinderItem>,
}

impl ProjectMetadata {
    // GEN02 : Commentaire en français
    /// Charge les métadonnées du projet depuis le fichier spécifié.
    pub fn load(pPath: &Path) -> Result<Self> {
        debug!("E>> load pPath={:?}", pPath);

        let content = fs::read_to_string(pPath).context("Failed to read project.yml")?;

        let metadata: ProjectMetadata =
            serde_yaml::from_str(&content).context("Failed to parse project.yml")?;

        Ok(metadata)
    }

    /// Sauvegarde les métadonnées du projet dans le fichier spécifié.
    pub fn save(&self, pPath: &Path) -> Result<()> {
        debug!("E>> save pPath={:?}", pPath);

        let content =
            serde_yaml::to_string(self).context("Failed to serialize project metadata")?;

        fs::write(pPath, content).context("Failed to write project.yml")?;

        Ok(())
    }

    /// Crée une nouvelle instance par défaut.
    pub fn newDefault(pTitle: &str) -> Self {
        debug!("E>> newDefault pTitle={}", pTitle);
        let now = chrono::Local::now().date_naive();
        ProjectMetadata {
            mTitle: pTitle.to_string(),
            mAuthor: "Unknown".to_string(),
            mSummary: String::new(),
            mCreated: now,
            mModified: now,
            mBinder: Vec::new(),
        }
    }
}
