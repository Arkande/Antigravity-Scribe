# Analyse critique de F6105 (Scribe MVP) - Points à éclaircir

Ce document liste les ambiguïtés et points techniques non spécifiés identifiés dans l'analyse `F6105 - AG Chatgpt.md`.

## 1. Technologies Frontend
*   **Point ambigu** : Le document mentionne "UI Web" sans préciser le framework (React, Svelte, Vue, ou Vanilla JS).
*   **Impact** : Le choix impacte l'architecture du code frontend et la gestion de l'état (binding avec Rust/Tauri).
Réponse : utiliser Svelte car il fonctionne bien avec Tauri

## 2. Gestion de l'ordre (Binder vs Filesystem)
*   **Point ambigu** : Le document mentionne un "Ordre explicite" et le "Drag & drop", tout en affirmant que le "Filesystem est la source de vérité". L'exemple montre des préfixes (`01-partie-1`).
*   **Question** : Le glisser-déposer dans l'application entraîne-t-il un renommage physique des fichiers/dossiers sur le disque pour mettre à jour les préfixes ? Si oui, comment gérer les conflits ou fichiers ouverts ? Si non, où l'ordre est-il stocké (`project.yml` ?) ?
Réponse : L'ordre est stocké dans le fichier `project.yml`.

## 3. Rôle du fichier `project.yml`
*   **Point ambigu** : Présent dans l'arborescence exemple mais jamais décrit dans le texte.
*   **Question** : Que contient-il ? (Métadonnées globales, auteur, configuration de compilation, état de l'interface, ordre des fichiers si non basé sur les noms ?)
Réponse : oui il est prévu pour contenir des méta données globales comme l'auteur, le titre du livre, la date de création, la date de modification, le résumé, etc.

## 4. Identifiants Uniques (IDs)
*   **Point ambigu** : "Identifiant unique non modifiable" dans le frontmatter.
*   **Question** : 
    *   Qui génère cet ID (UUID ?) ? L'application à la création ? 
    *   Comment gérer un fichier ajouté manuellement par l'utilisateur via l'explorateur de fichiers sans cet ID ? L'application doit-elle l'injecter automatiquement ?
Réponse : l'ID est généré par l'application et n'est pas censé être modifié manuellement. Si l'utilisateur ajoute un fichier manuellement, l'application devrait l'injecter automatiquement.

## 5. Vue "Chapitre entier" (Mode Scrivenings)
*   **Point ambigu** : "Concaténation des différents fichiers .md...".
*   **Question** : Cette vue est-elle en **lecture seule** ou **éditable** ? Si elle est éditable, la logique de répartition des modifications vers les fichiers sources respectifs est complexe et non spécifiée.
Réponse : la vue est en lecture seule.

## 6. Fichiers de structure (`part.md`, `chapter.md`)
*   **Point ambigu** : "Fichiers facultatifs... part.md et chapter.md".
*   **Question** : S'agit-il de **noms réservés** stricts ? Sont-ils obligatoires pour qu'un dossier soit reconnu comme chapitre/partie, ou un dossier vide suffit-il ?
Réponse : non, les fichiers sont facultatifs. Ces fichiers ont le même nom que le répertoire dans lequel ils se trouvent mais avec le suffixe .md.

## 7. Raccourcis clavier
*   **Point ambigu** : "Redéfinissables par l'utilisateur".
*   **Question** : Où cette configuration est-elle persistée ? (Fichier de config global de l'app ou spécifique au projet dans `project.yml` ?)
Réponse : la configuration des raccourcis clavier est persistée dans le fichier `project.yml`.

## 8. Compilation et Hiérarchie
*   **Point ambigu** : "Concaténés dans le même ordre que dans l'arbre".
*   **Question** : Comment la hiérarchie des dossiers est-elle rendue dans le Markdown output ? Les noms de dossiers (`01-partie-1`) deviennent-il des titres (H1, H2) ? Utilise-t-on le contenu de `part.md`/`chapter.md` pour générer ces titres ?
Réponse : Il faut ajouter un champ `title` dans le frontmatter pour que le titre soit affiché dans la vue "Chapitre entier". Le frontmatter doit inclure le 'title' à tous le niveaux mais cette donnée reste optionnelle. Le niveau des dossiers est utilisé pour trouver les niveaux de markdown. Niveau le plus haut = partie = H1, niveau suivant = chapitre = H2, niveau suivant = section = H3, etc.

## 9. Robustesse du Parsing Frontmatter
*   **Point ambigu** : Champs obligatoires (type, status...).
*   **Question** : Comportement si le frontmatter est absent, malformé, ou s'il manque des champs obligatoires (ex: fichier créé hors app). Valeurs par défaut ?
Réponse : le frontmatter est optionnel. Si il est absent, le fichier est considéré comme une scène. Si il est malformé, le fichier est considéré comme une scène. Si il manque des champs obligatoires, le fichier est considéré comme une scène.

## 10. Watcher et Boucles
*   **Question** : Comment éviter les boucles de feedback si l'application modifie le système de fichiers (ex: renommage pour l'ordre) et que le `watcher.rs` détecte cet événement ?
Réponse : le watcher est conçu pour éviter les boucles de feedback. Il utilise un mécanisme de verrouillage pour empêcher les modifications de fichier qui pourraient déclencher un événement de modification qui déclencherait à son tour une modification de fichier, etc.
