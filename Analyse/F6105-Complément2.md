# Analyse critique de F6105 (AG Chatgpt) - Points à éclaircir (Complément 2)

Suite à la mise à jour de `F6105 - AG Chatgpt.md` et l'intégration des précisions précédentes, de nouvelles ambiguïtés ou précisions techniques apparaissent nécessaires pour la phase d'implémentation.

## 1. Structure interne et références dans `project.yml`
*   **Point ambigu** : On sait que `project.yml` contient l'ordre, mais comment les fichiers sont-ils référencés ?
*   **Questions** : 
    *   Le fichier référence-t-il les éléments par **chemin relatif** ou par **ID** ? 
        *   *Si Chemin* : Si on renomme un fichier hors de l'app, perd-on son ordre/métadonnées ?
        *   *Si ID* : Cela impose de parser tous les fichiers au chargement pour reconstruire l'arbre, ce qui peut être lourd.
    *   Quelle est la structure YAML exacte pour l'ordre ? (Une liste plate d'IDs/chemins ou une structure arborescente imbriquée ?)
Réponse : le YAML contient une liste imbriquée d'ID. L'imbrication se fait à l'aide d'un caractère TAB. Le niveau le plus élevé, qui correspond donc à une partie n'a pas de TAB. Le niveau 1 qui correspond à un chapitre a un TAB. Le niveau 2 qui correspond à une scène a 2 TAB.

## 2. Synchronisation Bidirectionnelle (Fichiers externes)
*   **Point ambigu** : "Le filesystem est la source de vérité".
*   **Questions** :
    *   **Ajout externe** : Si l'utilisateur ajoute un fichier `nouveau.md` manuellement dans un dossier, où apparaît-il dans l'arbre (début, fin ?) et quand est-il ajouté au `project.yml` ?
    *   **Renommage externe** : Comment l'application réconcilie-t-elle un fichier renommé externement avec son entrée dans `project.yml` (surtout si référencé par chemin) ?
    *   **Suppression externe** : Le fichier est-il automatiquement purgé de `project.yml` ?
Réponse : Si l'utilisateur ajoute un fichier manuellement dans l'arbre il apparait au début de la liste des fichiers du niveau correspondant au répertoire dans lequel il a été ajouté. Par exemple si l'utilisateur ajoute un fichier dans le dossier `chapitre-1` il apparait au début de la liste des fichiers du chapitre 1. Un indice visuel (couleur différente ou icone) permet de distinguer les fichiers ajoutés manuellement. Lorsque l'utilisateur ouvre le fichier et le sauvegarde, l'application calcule les données du frontmatter, y compris l'ID et ajoute l'ID au `project.yml`. 
En cas de renommage externe, rien n'est modifié car l'ordre est fourni par les ID dans le fichier `project.yml`.
En cas de suppression externe, le fichier (son ID) est supprimé du `project.yml`.

## 3. Comportement du Drag & Drop (Déplacement vs Réorganisation)
*   **Point ambigu** : Distinction entre changer l'ordre et changer de dossier.
*   **Questions** :
    *   Confirmer que déplacer un fichier d'un dossier A vers un dossier B dans le Binder déplace **physiquement** le fichier sur le disque.
    *   Le simple changement d'ordre au sein d'un même dossier ne touche, lui, qu'au `project.yml`.
Réponse : Oui, le déplacemnt physique d'un fichier dans le Binder déplace physiquement le fichier sur le disque en plus de mettre à jour le `project.yml`. Le simple changement d'ordre au sein d'un même dossier ne touche, lui, qu'au `project.yml`.

## 4. Gestion automatique des "Fichiers de structure"
*   **Point ambigu** : Les fichiers structurels (ex: `chapitre-1.md` dans `chapitre-1/`) sont liés au nom du dossier.
*   **Question** : Si l'utilisateur renomme le dossier `chapitre-1` en `chapitre-un` via l'application :
    *   L'application renomme-t-elle aussi automatiquement `chapitre-1.md` en `chapitre-un.md` ?
    *   Même question pour les références internes s'il y en a.
Réponse : Oui, l'application renomme aussi automatiquement `chapitre-1.md` en `chapitre-un.md` et met à jour les références internes.

## 5. Choix technique de l'éditeur ("WYSIWYG ou approchant")
*   **Point ambigu** : La formulation laisse trop de choix.
*   **Question** : Pour Svelte, quel est le composant/librairie visé ? (Ex: CodeMirror avec highlighting markdown, ou Milkdown/TipTap pour un vrai rendu WYSIWYG caché) ? Ce choix est structurant pour les dépendances.
Réponse : Prendre Milkdown.

## 6. Output de compilation
*   **Point ambigu** : "Compilation simple" et "Export".
*   **Question** : Où les fichiers générés (fichiers concaténés, PDF...) sont-ils sauvegardés par défaut ? (Directement à la racine, dans un dossier `dist/` ou `export/` ?)
Réponse : les fichiers générés sont sauvegardés dans un dossier `export/`.