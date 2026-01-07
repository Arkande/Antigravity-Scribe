use anyhow::{Context, Result};
use log::{debug, info};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;
use walkdir::WalkDir;

use crate::markdown::parse::parseFrontmatter;
use crate::project::metadata::{BinderItem, ProjectMetadata};
use crate::project::tree::{FileType, NodeStatus, TreeNode};

struct FileInfo {
    mPath: PathBuf,
    mTitle: String,
    mType: FileType,
}

// GEN02 : Commentaire en français
/// Charge le projet complet (métadonnées + scan fichiers) et construit l'arbre en mémoire.
/// Si project.yml est absent, il est initialisé automatiquement.
/// Les fichiers présents sur le disque mais absents de project.yml (ghosts) sont ajoutés.
pub fn loadProject(pRoot: &Path) -> Result<TreeNode> {
    debug!("E>> loadProject pRoot={:?}", pRoot);

    let metaPath = pRoot.join("project.yml");

    // Chargement ou Initialisation par défaut
    let mut metadata = if metaPath.exists() {
        ProjectMetadata::load(&metaPath).context("Impossible de charger project.yml")?
    } else {
        info!("project.yml missing, initializing default project");
        let title = pRoot
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        ProjectMetadata::newDefault(&title)
    };

    // Scan pour trouver tous les fichiers du disque et leurs IDs
    // Note: modifie les fichiers sans ID pour leur en injecter un.
    let mut scannedFiles = scanDirectory(pRoot)?;

    // Construit l'arbre à partir du binder (ordre) et des fichiers trouvés (contenu)
    let mut rootChildren = Vec::new();

    for item in &metadata.mBinder {
        rootChildren.push(buildNode(item, &mut scannedFiles));
    }

    // Gestion des ghosts (fichiers non référencés dans le binder)
    // Ceux qui restent dans scannedFiles n'ont pas été consommés par buildNode
    let mut ghosts_found = false;
    if !scannedFiles.is_empty() {
        ghosts_found = true;
        info!(
            "Found {} ghost files not in binder, adding them",
            scannedFiles.len()
        );

        // Trier pour stabilité (par titre)
        let mut ghosts: Vec<_> = scannedFiles.drain().collect();
        ghosts.sort_by(|a, b| a.1.mTitle.cmp(&b.1.mTitle));

        for (id, info) in ghosts {
            debug!("Adding Ghost: {} ({})", info.mTitle, id);

            // Création du noeud mémoire
            let node = TreeNode::new(id, info.mTitle, info.mPath, info.mType);
            rootChildren.push(node);

            // Ajout au Binder pour persistance (racine pour l'instant)
            metadata.mBinder.push(BinderItem {
                mId: id,
                mChildren: vec![],
            });
        }
    }

    // Sauvegarder si nouveau projet ou si ghosts trouvés
    if !metaPath.exists() || ghosts_found {
        metadata.save(&metaPath)?;
    }

    // Créer le noeud racine du projet
    let rootNode = TreeNode {
        mId: Uuid::nil(), // ID spécial pour la racine
        mTitle: metadata.mTitle.clone(),
        mPath: Some(pRoot.to_path_buf()),
        mType: FileType::Part, // Type par défaut pour la racine
        mStatus: NodeStatus::Ok,
        mChildren: rootChildren,
    };

    Ok(rootNode)
}

/// Scanne le répertoire récursivement pour trouver les fichiers .md
fn scanDirectory(pRoot: &Path) -> Result<HashMap<Uuid, FileInfo>> {
    debug!("E>> scanDirectory pRoot={:?}", pRoot);
    let mut map = HashMap::new();
    let walker = WalkDir::new(pRoot).follow_links(false);

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() && path.extension().map_or(false, |ext| ext == "md") {
            // Ignorer certains dossiers (export, node_modules, .git)
            if path
                .components()
                .any(|c| c.as_os_str() == "export" || c.as_os_str() == ".git")
            {
                continue;
            }

            if let Some((id, info)) = processFile(path)? {
                map.insert(id, info);
            }
        }
    }
    Ok(map)
}

/// Traite un fichier individuel : lit le frontmatter, injecte ID si manquant.
fn processFile(pPath: &Path) -> Result<Option<(Uuid, FileInfo)>> {
    // debug!("E>> processFile pPath={:?}", pPath);
    let content = fs::read_to_string(pPath)?;
    let fmOpt = parseFrontmatter(&content);

    let mut id = fmOpt.as_ref().and_then(|f| f.id);
    let title = fmOpt
        .as_ref()
        .and_then(|f| f.title.clone())
        .unwrap_or_else(|| pPath.file_stem().unwrap().to_string_lossy().to_string());
    let type_ = fmOpt
        .as_ref()
        .and_then(|f| f.mType.clone())
        .unwrap_or(FileType::Scene);

    if id.is_none() {
        let newId = Uuid::new_v4();
        injectId(pPath, &content, newId)?;
        id = Some(newId);
    }

    Ok(Some((
        id.unwrap(),
        FileInfo {
            mPath: pPath.to_path_buf(),
            mTitle: title,
            mType: type_,
        },
    )))
}

/// Injecte un ID dans le frontmatter du fichier.
fn injectId(pPath: &Path, pContent: &str, pId: Uuid) -> Result<()> {
    info!("Injecting ID {} into {:?}", pId, pPath);
    let newContent = if pContent.trim_start().starts_with("---") {
        // Insertion simple après le premier ---
        // Attention: c'est une manipulation de chaîne basique
        let mut result = String::with_capacity(pContent.len() + 50);
        let mut lines = pContent.lines();
        if let Some(first) = lines.next() {
            result.push_str(first);
            result.push('\n');
            result.push_str(&format!("id: {}\n", pId));
            for line in lines {
                result.push_str(line);
                result.push('\n');
            }
        }
        result
    } else {
        // Création d'un frontmatter complet
        format!(
            "---\nid: {}\ntitle: {}\ntype: scene\n---\n\n{}",
            pId,
            pPath.file_stem().unwrap().to_string_lossy(),
            pContent
        )
    };

    fs::write(pPath, newContent)?;
    Ok(())
}

/// Construit récursivement un noeud et ses enfants.
fn buildNode(pItem: &BinderItem, pScanned: &mut HashMap<Uuid, FileInfo>) -> TreeNode {
    if let Some(info) = pScanned.remove(&pItem.mId) {
        let mut node = TreeNode::new(pItem.mId, info.mTitle, info.mPath, info.mType);
        for child in &pItem.mChildren {
            node.mChildren.push(buildNode(child, pScanned));
        }
        node
    } else {
        // Fichier manquant (Orphelin dans binder)
        let mut node = TreeNode::newMissing(pItem.mId);
        for child in &pItem.mChildren {
            node.mChildren.push(buildNode(child, pScanned));
        }
        node
    }
}
