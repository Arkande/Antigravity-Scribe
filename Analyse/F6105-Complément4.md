# Analyse critique de F6105 (AG Chatgpt) - Ultimes précisions (Complément 4)

Suite à la mise à jour finale de l'analyse, quelques détails d'UX et de comportement méritent une dernière confirmation pour éviter des retours en arrière.

## 1. Portée du Refactoring (Renommage)
*   **Point actuel** : Le document mentionne la mise à jour des références internes lors d'un "Renommage de Dossier".
*   **Question** : Confirmer explicitement que le **renommage d'un fichier .md** (ex: `scene-a.md` -> `scene-b.md`) déclenche également la mise à jour automatique de tous les liens Markdown `[...](scene-a.md)` pointant vers lui dans les autres fichiers.
Réponse : Oui, le renommage d'un fichier .md déclenche également la mise à jour automatique de tous les liens Markdown `[...](scene-a.md)` pointant vers lui dans les autres fichiers.

## 2. Interface de Recherche
*   **Point actuel** : "Présentation des résultats dans une fenêtre séparée".
*   **Question** : S'agit-il techniquement d'une **nouvelle fenêtre OS** (multi-windowing Tauri) ou d'un **panneau/modal** intégré dans la fenêtre principale ?
    *   *Impact* : La gestion multi-fenêtre ajoute de la complexité (communication entre fenêtres). Un panneau latéral ou un overlay est souvent plus simple et fluide pour cette fonction.
Réponse : Un panneau/modal intégré dans la fenêtre principale.

## 3. Gestion des Fichiers d'Export
*   **Point actuel** : "Les fichiers générés sont sauvegardés dans un dossier `export/`".
*   **Question** : Comportement lors de compilations successives :
    *   **Écrasement** : Le fichier `projet.pdf` remplace l'ancien ?
    *   **Versionnage** : Création de `projet-TIMESTAMP.pdf` ?
Réponse : Création de `projet-TIMESTAMP.pdf`.Format du timestamp : `YYYYMMDD_HHMMSS`.

## 4. Métadonnées de Dates (`project.yml`)
*   **Point actuel** : Présence de "Dates création/modif" dans `project.yml`.
*   **Question** : Ces dates concernent-elles le **projet global** ? Sont-elles mises à jour automatiquement par l'application à chaque modification de structure/contenu, ou est-ce purement informatif/manuel ?
Réponse : Ces dates concernent le projet global. La date de création est mise à jour avec la date système format YYYY-MM-DD à la création du projet.La date de modification au même format est mise à jour automatiquement par l'application à chaque modification de structure/contenu.