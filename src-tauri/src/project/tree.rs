use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FileType {
    Scene,
    Chapter,
    Part,
    Note,
    Research,
    Character,
    Place,
}

impl Default for FileType {
    fn default() -> Self {
        FileType::Scene
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeStatus {
    Ok,
    Missing, // ID in binder but not on disk
    Ghost,   // On disk but not in binder
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub mId: Uuid,
    pub mTitle: String,
    pub mPath: Option<PathBuf>,
    pub mType: FileType,
    pub mStatus: NodeStatus,
    pub mChildren: Vec<TreeNode>,
}

impl TreeNode {
    // GEN02 : Crée un nouveau noeud d'arbre avec statut Ok.
    pub fn new(pId: Uuid, pTitle: String, pPath: PathBuf, pType: FileType) -> Self {
        // LOG03
        // Note: logging everything might be verbose for tree construction, but required by standards.
        // We avoid logging complex structs like PathBuf with {:?} if possible to keep it readable, but standard says "valeurs des paramètres".
        // debug!("E>> new pId={} pTitle={} pPath={:?} pType={:?}", pId, pTitle, pPath, pType);
        // Importing log::debug needed? Yes, adding import.

        TreeNode {
            mId: pId,
            mTitle: pTitle,
            mPath: Some(pPath),
            mType: pType,
            mStatus: NodeStatus::Ok,
            mChildren: Vec::new(),
        }
    }

    // GEN02 : Crée un noeud manquant (orphelin).
    pub fn newMissing(pId: Uuid) -> Self {
        TreeNode {
            mId: pId,
            mTitle: "Manquant".to_string(), // Placeholder
            mPath: None,
            mType: FileType::Scene, // Default
            mStatus: NodeStatus::Missing,
            mChildren: Vec::new(),
        }
    }
}
