use crate::project::tree::FileType;
use log::debug;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct Frontmatter {
    pub id: Option<Uuid>,
    pub title: Option<String>,
    #[serde(rename = "type")]
    pub mType: Option<FileType>,
}

// GEN02 : Commentaire en français
/// Extrait et analyse le frontmatter YAML d'une chaîne de contenu Markdown.
pub fn parseFrontmatter(pContent: &str) -> Option<Frontmatter> {
    debug!("E>> parseFrontmatter (content length={})", pContent.len());

    if !pContent.trim_start().starts_with("---") {
        return None;
    }

    // Trouver la fin du bloc YAML
    // On cherche la deuxième occurrence de "---"
    // Note: ceci est une implémentation simplifiée
    let parts: Vec<&str> = pContent.splitn(3, "---").collect();
    if parts.len() < 3 {
        return None;
    }

    let yamlContent = parts[1];
    let fm: Frontmatter = match serde_yaml::from_str(yamlContent) {
        Ok(v) => v,
        Err(_) => return None,
    };

    Some(fm)
}
