# Analyse critique de F6105 - Points de détail et cas limites (Complément 5)

L'analyse est désormais très solide. Il reste trois points mineurs concernant des cas limites ou des définitions UI pour clôturer la phase de spécification.

## 1. Définition du "Focus Mode"
*   **Point actuel** : "Écriture fluide (focus writer)" est listé dans les fonctionnalités MVP.
*   **Ambiguïté** : Que recouvre exactement ce terme pour la V1 ?
    *   Simple plein écran sans distractions ?
    *   "Typewriter scrolling" (La ligne active reste toujours au centre) ?
    *   "Fade out" des paragraphes inactifs ?
    *   *Proposition* : Se limiter au plein écran + masquage de l'interface (Binder/Barres) pour la V1.
Réponse : Se limiter au plein écran + masquage de l'interface (Binder/Barres) pour la V1. Il faudra une touche simple comme ESC pour quitter le mode focus.

## 2. Gestion des Assets (Images)
*   **Point actuel** : Le renommage des fichiers `.md` entraîne la refactorisation des liens.
*   **Ambiguïté** : Quid des images insérées dans le Markdown (`![img](assets/image.png)`) ?
    *   L'application gère-t-elle un dossier `assets/` ?
    *   Le renommage d'une image dans l'explorateur (si supporté) met-il à jour les liens ?
    *   *Hypothèse V1* : Gestion manuelle des images par l'utilisateur (chemins relatifs), pas de refactoring automatique pour les assets non-md.
Réponse : Gestion manuelle des images par l'utilisateur (chemins relatifs), pas de refactoring automatique pour les assets non-md.

## 3. Corruption / Désynchronisation Critique
*   **Point actuel** : Stratégie "Scan-All" au démarrage.
*   **Ambiguïté** : Comportement si un ID présent dans `project.yml` est introuvable dans aucun fichier `.md` (fichier supprimé hors app pendant que l'app était éteinte, ou frontmatter corrompu) ?
    *   L'entrée reste-t-elle dans l'arbre en "Rouge / Introuvable" ?
    *   Est-elle silencieusement supprimée du `project.yml` ? (Risque de perte de données structurelles si c'était juste un fichier temporairement déplacé).
    *   *Proposition* : Afficher un nœud "Missing File" inactif pour alerter l'utilisateur plutôt que supprimer.
Réponse : Afficher un noeud "Manquant" + ID trouvé dans le project.yml pour alerter l'utilisateur plutôt que supprimer. L'utilisateur dispose d'une option de menu pour supprimer définitivement un nœud manquant sélectionné dans le binder + une autre option pour supprimer en une fois tous les noeuds manquants.
