## Principe de l'application Scribe
L'application est un “Scrivener-like” minimal, basé sur Markdown, avec une structure arborescente explicite sur le disque, est à la fois réaliste techniquement et très différenciant.


## Définir un périmètre MVP réaliste (Scrivener réduit)

Scrivener couvre énormément de choses. Pour un MVP crédible, il faut se concentrer sur ce qui fait sa valeur cœur.

### Fonctionnalités essentielles (V1)

- Binder / Arbre du projet
Il s'agit d'une représentation explicite de l'arborescence du projet sur le disque sur le modèle de Scrivener
- Dossiers = parties / chapitres
- Fichiers .md = scènes / notes
- Drag & drop
Il doit être possible de déplacer des fichiers ou des dossiers dans l'arbre.
- Ordre explicite
L'ordre des fichiers et dossiers est géré et persisté dans le fichier `project.yml`, et non par des préfixes dans les noms de fichiers.
- Éditeur Markdown
Point important : il doit être possible de modifier les fichiers .md le plus simplement possible dans l'application, en utilisant la librairie **Milkdown** pour un rendu WYSIWYG.
La gestion des images (assets) est manuelle (chemins relatifs). Le refactoring automatique ne s'applique pas aux assets non-md.
- Écriture fluide (focus writer) : Mode plein écran avec masquage de l'interface (Binder, barres d'outils). Une touche simple (ex: ESC) permet de quitter ce mode.
- Frontmatter YAML optionnel
Le frontmatter est optionnel. S'il est absent, malformé ou incomplet, le fichier est par défaut considéré comme une "scène".

### Autres fonctionnalités
Navigation & contexte
 - Vue “document courant”
 - Vue “chapitre entier” : concaténation des différents fichiers .md d'un dossier. Cette vue est en **lecture seule**.
 - Raccourcis clavier : redéfinissables par l'utilisateur et persistés dans le fichier `project.yml`.

Recherche
 - Plein texte
 - Par tags / métadonnées
 - Recherche dans tous les fichiers en dessous d'un dossier sélectionné dans le binder, présentation des résultats dans un panneau ou modal intégré à la fenêtre principale.

Output :
 - Compilation texte c'est à dire production d'un fichier unique à partir des textes concaténés des fichiers .md sans les marqueurs de markdown
 - Export Markdown concaténé
 - Optionnel : PDF / DOCX basique
L'output, quelquesoit son type est basé sur les fichiers .md dont le champ output est à true.
Les fichiers générés sont sauvegardés dans un dossier `export/` avec un nom versionné (ex: `titre-YYYYMMDD_HHMMSS.pdf`).
Les fichiers sont concaténés dans le même ordre que défini dans `project.yml` (et non l'ordre alphabétique du système de fichiers).
Lors de la concaténation le frontmatter est supprimé.
La hiérarchie des dossiers détermine les niveaux de titres Markdown :
- Niveau le plus haut (ex: Partie) = H1
- Niveau suivant (ex: Chapitre) = H2
- Niveau suivant (ex: Scène/Section) = H3
Le titre affiché provient du champ `title` du frontmatter (optionnel).

## Choix technologique 

Pour ce projet précis, les outils utilisés sont : Tauri + Rust backend + UI Web (**Svelte**)

Pourquoi ce choix est quasi optimal pour un “Scrivener-like MD” :

Exigence	Tauri
Éditeur texte long	Excellent
Arbre complexe	Excellent
UX auteur	Excellent
Accès disque	Natif
Format ouvert	Naturel
Évolutivité	Très forte

Un framework GUI Rust pur rendrait l’éditeur Markdown le problème principal, alors qu’avec Tauri, c’est très simple (Svelte s'intègre très bien).

## Format de projet Markdown (clé de différenciation)

### Structure de projet recommandée (exemple)
my_novel/
├── project.yml
├── manuscript/
│   ├── partie-1/
│   │   ├── partie-1.md
│   │   ├── chapitre-1/
│   │   │   ├── chapitre-1.md
│   │   │   ├── scene-a.md
│   │   │   └── scene-b.md
│   │   └── chapitre-2/
│   └── partie-2/
├── characters/
│   ├── alice.md
│   └── bob.md
├── places/
├── notes/
└── research/

Les fichiers de structure (ex: `partie-1.md` dans le dossier `partie-1`...) sont facultatifs. Ils portent le même nom que le répertoire parent + `.md`. Ils peuvent contenir des résumés ou métadonnées de niveau supérieur.

Le filesystem est la source de vérité pour le contenu, mais l'ordre et les métadonnées globales sont dans `project.yml`.

### Rôle du fichier `project.yml`
Ce fichier contient :
- Les métadonnées globales (Auteur, Titre de l'œuvre, Résumé).
- Les dates du projet (Création, Modification) au format `YYYY-MM-DD`. La date de modification est mise à jour automatiquement à chaque changement de structure ou de contenu.
- La configuration de l'ordre d'affichage des fichiers (Binder) : Liste imbriquée d'IDs.
  - Niveau racine (pas d'indentation) = Partie
  - Niveau 1 (indentation standard espaces) = Chapitre
  - Niveau 2 (indentation standard espaces) = Scène
- La configuration des raccourcis clavier.

### Initialisation automatique
Si à l'ouverture d'un répertoire dossier comme projet, le fichier `project.yml` n'existe pas, l'application doit le créer automatiquement.
Elle scannera le répertoire pour construire une structure initiale basée sur le système de fichiers, en générant les IDs nécessaires pour les fichiers existants qui n'en ont pas et en initialisant le fichier `project.yml` avec ces informations.

**Gestion des modifications externes (Hors application) :**
- **Ajout** : Un fichier ajouté manuellement apparaît au début de la liste du niveau correspondant (dossier parent). Il est marqué d'un indice visuel (icône/couleur) tant qu'il n'est pas intégré. Son ID est généré et ajouté au `project.yml` lors de sa première ouverture/sauvegarde dans l'application. Si ce fichier est supprimé externement avant intégration, il disparaît simplement de l'interface sans erreur.
- **Renommage** : Aucun impact sur l'ordre, car le lien est maintenu par l'ID (persistant dans le frontmatter).
- **Suppression** : L'ID est automatiquement retiré du `project.yml`.

**Gestion des modifications internes (Dans l'application) :**
- **Drag & Drop (Dossier à Dossier)** : Déplace physiquement le fichier sur le disque et met à jour `project.yml`.
- **Réorganisation (Même dossier)** : Met à jour uniquement l'ordre dans `project.yml`.
- **Renommage de Dossier** : Renomme physiquement le dossier ET son fichier de structure associé (ex: `chapitre-1/` et `chapitre-1.md` -> `chapitre-un/` et `chapitre-un.md`), et met à jour les références internes (Liens Markdown standards).
- **Renommage de Fichier .md** : Renomme le fichier physique et met à jour automatiquement tous les liens Markdown pointant vers ce fichier dans tout le projet.

### Contenu d’un fichier .md

Le contenu idéal d'un fichier .md inclut :
- un identifiant unique (`id`): Généré par l'application (UUID). Si l'utilisateur ajoute un fichier manuellement sans ID, l'application l'injecte automatiquement.
- un titre (`title`): Utilisé pour l'affichage en mode compilation/chapitre.
- un type de fichier, parmi : scene, chapter, part, note, research, character, place. (Défaut: `scene` si inconnu/absent)
- un statut, parmi : draft, review, final
- un point de vue, parmi : omniscient, first person, second person, third person
- une liste éventuellement vide de tags
- un indicateur indiquant si le fichier doit être inclus lors de la compilation (`output`)

Exemple :
---
id: 8b4c3e-uuid-genere
title: La Rencontre
type: scene  
status: draft
pov: omniscient
tags: [conflit, révélation]
output: true
---

Le vent soufflait sur la plaine…

## Architecture technique concrète
Backend Rust (Tauri)

Responsabilités strictement non-UI :
- Scan / indexation du projet :
  - **Stratégie "Scan-All"** : Au démarrage, l'application doit parser le frontmatter de **tous** les fichiers .md pour associer les IDs (du `project.yml`) aux Titres (dans le fichier), car `project.yml` ne contient que l'ordre des IDs.
  - **Gestion des IDs orphelins** : Si un ID présent dans `project.yml` ne correspond à aucun fichier trouvé (suppression hors app), l'application affiche un nœud "Manquant" (avec l'ID) dans l'arbre pour alerter l'utilisateur. L'interface propose des options pour supprimer définitivement ces nœuds manquants (un par un ou tous d'un coup).
- Watch filesystem : Doit inclure un mécanisme de verrouillage pour éviter les boucles de feedback (app file modification -> watch event -> app logic -> loop).
- Parsing Markdown + frontmatter
- Modèle du binder
- Recherche
- Compilation

Structure du projet Rust :

src/
├── project/
│   ├── loader.rs
│   ├── tree.rs
│   └── metadata.rs
├── markdown/
│   ├── parse.rs
│   └── compile.rs
├── search/
│   └── index.rs
├── fs/
│   └── watcher.rs
└── commands.rs


Crates clés :
tauri
serde, serde_yaml
pulldown-cmark ou comrak
notify