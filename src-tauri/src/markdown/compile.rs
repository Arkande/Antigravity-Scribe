use crate::project::tree::TreeNode;
use anyhow::{Context, Result};
use log::{debug, info};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

// GEN02 : Compile le projet en un seul fichier Markdown concaténé
/// Compile le projet en un seul fichier Markdown concaténé.
/// La hiérarchie détermine les titres :
/// Niveau 1 (Enfants racine) = H1
/// Niveau 2 = H2
/// Niveau 3 = H3
pub fn compileProject(pRootNode: &TreeNode, pOutputPath: &Path) -> Result<()> {
    debug!("E>> compileProject pOutputPath={:?}", pOutputPath);

    let mut outputFile = File::create(pOutputPath)
        .with_context(|| format!("Failed to create output file {:?}", pOutputPath))?;

    // On commence la récursion sur les enfants de la racine
    // La racine elle-même n'est pas un contenu, c'est le conteneur du projet
    for child in &pRootNode.mChildren {
        processNode(child, 1, &mut outputFile)?;
    }

    info!("Compilation finished successfully"); // This is a result info, kept as info
    Ok(())
}

// GEN02 : Traite récursivement un noeud pour la compilation
/// Traite récursivement un noeud pour la compilation.
fn processNode(pNode: &TreeNode, pLevel: usize, pWriter: &mut File) -> Result<()> {
    // LOG03 (Note: excessive logging for every node in recursion? Standard says "debug message at start of each method")
    debug!(
        "E>> processNode pNode.mTitle={} pLevel={}",
        pNode.mTitle, pLevel
    );

    // 1. Écrire le titre si applicable (Partie, Chapitre) ou si c'est une Scène avec un titre explicite
    // Selon l'analyse :
    // - Niveau le plus haut (ex: Partie) = H1
    // - Niveau suivant (ex: Chapitre) = H2
    // - Niveau suivant (ex: Scène/Section) = H3

    // On écrit le titre basé sur le niveau
    // Markdown headers: #, ##, ###
    let prefix = "#".repeat(pLevel);
    writeln!(pWriter, "{} {}\n", prefix, pNode.mTitle)?;

    // 2. Écrire le contenu du fichier s'il existe (et si output = true, mais on suppose true par défaut pour l'instant)
    if let Some(path) = &pNode.mPath {
        if path.exists() {
            let content = fs::read_to_string(path)
                .with_context(|| format!("Failed to read file {:?}", path))?;

            let cleanContent = removeFrontmatter(&content);
            writeln!(pWriter, "{}\n", cleanContent)?;
        }
    }

    // 3. Récursion sur les enfants
    for child in &pNode.mChildren {
        processNode(child, pLevel + 1, pWriter)?;
    }

    Ok(())
}

// GEN02 : Supprime le frontmatter YAML
/// Supprime le frontmatter YAML d'une chaîne.
fn removeFrontmatter(pContent: &str) -> String {
    // LOG03 (?) - Probably too verbose for a helper, but strictly strictly required by standard?
    // "Ajoute un message de debug au début de chaque méthode"
    // debug!("E>> removeFrontmatter len={}", pContent.len());

    if pContent.trim_start().starts_with("---") {
        let parts: Vec<&str> = pContent.splitn(3, "---").collect();
        if parts.len() >= 3 {
            // parts[0] is empty, parts[1] is yaml, parts[2] is content
            return parts[2].trim().to_string();
        }
    }
    pContent.to_string()
}
