# Analyse critique de F6105 (AG Chatgpt) - Points techniques finaux (Complément 3)

Suite à la mise à jour de `F6105 - AG Chatgpt.md` avec les précisions de `F6105-Complément2.md`, deux points techniques spécifiques nécessitent une décision finale avant implémentation.

## 1. Conflit Technique : YAML et Tabulations
*   **Problème** : La spécification demande que l'imbrication dans `project.yml` se fasse via un "caractère TAB".
*   **Contrainte** : La spécification YAML officielle **interdit** les tabulations pour l'indentation. Les parsers standards (comme `serde_yaml` en Rust) retourneront une erreur.
*   **Question** :
    *   Option A (Recommandée) : Utiliser l'indentation standard par espaces (2 ou 4) pour rester compatible avec les standards YAML et les librairies Rust.
    *   Option B (Force) : Maintenir l'exigence des TABs, ce qui obligera à écrire un pré-processeur ou un parser personnalisé (plus complexe et risqué).
Réponse : Option A.

## 2. Refactoring des Références Internes
*   **Problème** : Lors du renommage d'un dossier/fichier, l'application doit "mettre à jour les références internes".
*   **Question** : Quelle est la syntaxe supportée pour ces références ?
    *   Liens Markdown standards : `[Lien](chemin/vers/fichier.md)` ?
    *   Wikilinks : `[[Titre du fichier]]` ou `[[nom-fichier]]` ?
    *   Ceci est crucial pour savoir quelles chaînes de caractères le moteur de refactoring doit rechercher et remplacer dans le contenu des scènes.
Réponse : Liens Markdown standards.

## 3. Stratégie de chargement "Scan-All"
*   **Observation** : `project.yml` ne contenant que des IDs, l'application doit obligatoirement ouvrir et parser le frontmatter de **tous** les fichiers .md au démarrage pour construire l'arbre visuel (titres).
*   **Confirmation** : Cette stratégie est acceptée (performance linéaire selon la taille du projet).
Réponse : oui je confirme

## 4. Gestion des "Ghost Files"
*   **Observation** : Les fichiers ajoutés externement apparaissent en tête de liste avec un indice visuel.
*   **Question** : Si un "Ghost File" est supprimé externement avant d'avoir été intégré (ouvert/sauvegardé) par l'utilisateur, l'application doit simplement le faire disparaître de l'interface sans erreur. (Confirmation implicite, mais à noter).
Réponse : Oui, c'est le comportement attendu.