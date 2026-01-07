Feature: Traitement de fichiers Excel avec opérations et contrôles

  Scenario: Lecture d'un fichier Excel valide
    Given un fichier Excel contenant les colonnes obligatoires
    And un fichier de configuration TOML valide
    When le fichier est traité
    Then le fichier est chargé en mémoire avec succès

  Scenario: Fichier Excel inexistant
    Given un nom de fichier Excel qui n'existe pas
    When l'application est lancée
    Then un message d'erreur est affiché avec le nom du fichier
    And l'application se termine

  Scenario: Fichier de configuration manquant
    Given aucun fichier de configuration n'est spécifié
    When l'application est lancée
    Then un message d'erreur est affiché
    And l'application se termine

  Scenario: Suppression d'une colonne valide
    Given un fichier Excel avec une colonne "COMMENTAIRE"
    And une opération delete_column = "COMMENTAIRE"
    When le fichier est traité
    Then la colonne "COMMENTAIRE" est supprimée du résultat

  Scenario: Suppression d'une colonne inexistante
    Given un fichier Excel sans colonne "INEXISTANTE"
    And une opération delete_column = "INEXISTANTE"
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Suppression d'une colonne indispensable
    Given un fichier Excel avec la colonne "CODEPROJET"
    And une opération delete_column = "CODEPROJET"
    When le fichier est traité
    Then un message d'erreur est affiché car la colonne est indispensable

  Scenario: Suppression de plusieurs colonnes valides
    Given un fichier Excel avec les colonnes "COMMENTAIRE", "DESCRIPTION", "NOTE"
    And une opération delete_column = "COMMENTAIRE, DESCRIPTION, NOTE"
    When le fichier est traité
    Then les colonnes "COMMENTAIRE", "DESCRIPTION" et "NOTE" sont supprimées du résultat

  Scenario: Suppression de plusieurs colonnes avec doublons
    Given un fichier Excel avec les colonnes "COMMENTAIRE" et "DESCRIPTION"
    And une opération delete_column = "COMMENTAIRE, DESCRIPTION, COMMENTAIRE"
    When le fichier est traité
    Then un message d'erreur est affiché car la liste contient des doublons

  Scenario: Suppression de plusieurs colonnes dont une inexistante
    Given un fichier Excel avec la colonne "COMMENTAIRE"
    And une opération delete_column = "COMMENTAIRE, INEXISTANTE"
    When le fichier est traité
    Then un message d'erreur est affiché car "INEXISTANTE" n'existe pas

  Scenario: Suppression de plusieurs colonnes dont une indispensable
    Given un fichier Excel avec les colonnes "COMMENTAIRE" et "CODEPROJET"
    And une opération delete_column = "COMMENTAIRE, CODEPROJET"
    When le fichier est traité
    Then un message d'erreur est affiché car "CODEPROJET" est indispensable

  Scenario: Suppression d'un projet
    Given un fichier Excel avec des lignes du projet "PROJ001"
    And une opération delete_project = "PROJ001"
    When le fichier est traité
    Then toutes les lignes du projet "PROJ001" sont supprimées

  Scenario: Création d'un tableau croisé simple
    Given un fichier Excel avec des données de pointage
    And une opération add_pivot_table avec colonnes et lignes définies
    When le fichier est traité
    Then une nouvelle feuille est créée avec le tableau croisé

  Scenario: Tableau croisé avec agrégation sum_of
    Given un fichier Excel avec une colonne numérique "POINTAGE"
    And une opération add_pivot_table avec values = "sum_of:POINTAGE"
    When le fichier est traité
    Then les valeurs du tableau croisé sont les sommes des pointages

  Scenario: Tableau croisé avec agrégation count
    Given un fichier Excel avec des données
    And une opération add_pivot_table avec values = "count:POINTAGE"
    When le fichier est traité
    Then les valeurs du tableau croisé sont les comptages

  Scenario: Tableau croisé avec colonne non numérique
    Given un fichier Excel avec une colonne texte "COMMENTAIRE"
    And une opération add_pivot_table avec values = "sum_of:COMMENTAIRE"
    When le fichier est traité
    Then un message d'erreur est affiché car la colonne n'est pas numérique

  Scenario: Contrôle des personnes autorisées - succès
    Given un fichier Excel avec des pointages sur "PROJ001"
    And seules les personnes "PERS001,PERS002" ont pointé
    And un contrôle allowed_people = "PERS001,PERS002,PERS003"
    When le fichier est traité
    Then aucun message d'erreur n'est affiché

  Scenario: Contrôle des personnes autorisées - échec
    Given un fichier Excel avec un pointage de "PERS999" sur "PROJ001"
    And un contrôle allowed_people = "PERS001,PERS002"
    When le fichier est traité
    Then un message d'erreur est affiché avec le numéro de ligne, le projet, la date et le code personne

  Scenario: Contrôle des jours interdits - succès
    Given un fichier Excel avec des pointages du lundi au vendredi
    And un contrôle forbiden_weekday = "6,7"
    When le fichier est traité
    Then aucun message d'erreur n'est affiché

  Scenario: Contrôle des jours interdits - échec
    Given un fichier Excel avec un pointage le samedi
    And un contrôle forbiden_weekday = "6,7"
    When le fichier est traité
    Then un message d'erreur est affiché avec les détails du pointage

  Scenario: Contrôle de la charge maximale - succès
    Given un fichier Excel où chaque personne pointe maximum 8h par jour
    And un contrôle max_workload_by_day = 8
    When le fichier est traité
    Then aucun message d'erreur n'est affiché

  Scenario: Contrôle de la charge maximale - échec
    Given un fichier Excel où une personne a pointé 10h le même jour
    And un contrôle max_workload_by_day = 8
    When le fichier est traité
    Then un message d'erreur est affiché avec les détails

  Scenario: Opérations multiples dans l'ordre
    Given un fichier de configuration avec plusieurs opérations
    When le fichier est traité
    Then les opérations sont appliquées dans l'ordre du fichier TOML

  Scenario: Génération du fichier de sortie par défaut
    Given un fichier d'entrée "pointages.xlsx"
    And aucune option -o n'est spécifiée
    When le fichier est traité
    Then le fichier de sortie est "pointages-out.xlsx"
    And il est créé dans le même répertoire que le fichier d'entrée

  Scenario: Génération du fichier de sortie personnalisé
    Given un fichier d'entrée "pointages.xlsx"
    And l'option -o "resultat.xlsx"
    When le fichier est traité
    Then le fichier de sortie est "resultat.xlsx"

  Scenario: Tableau croisé avec count sur colonne non numérique
    Given un fichier Excel avec une colonne texte "COMMENTAIRE"
    And une opération add_pivot_table avec values = "count:COMMENTAIRE"
    When le fichier est traité
    Then les valeurs du tableau croisé sont les comptages

  Scenario: Opérations multiples et contrôles multiples
    Given un fichier Excel avec des données de pointage
    And plusieurs opérations [Operation_DeleteColumn], [Operation_DeleteProject]
    And plusieurs contrôles [Check_AllowedPeople], [Check_ForbiddenWeekday]
    When le fichier est traité
    Then les opérations sont appliquées dans l'ordre
    And les contrôles sont exécutés dans l'ordre
    And toutes les erreurs sont collectées

  Scenario: Fichier Excel vide
    Given un fichier Excel sans données (seulement les en-têtes)
    When le fichier est traité
    Then le fichier de sortie est créé avec les en-têtes uniquement

  Scenario: Fichier Excel avec une seule ligne
    Given un fichier Excel avec seulement une ligne de données
    When le fichier est traité
    Then le fichier est traité correctement

  Scenario: Fichier Excel avec une seule colonne
    Given un fichier Excel avec seulement la colonne "CODEPROJET"
    When le fichier est traité
    Then un message d'erreur est affiché car les colonnes obligatoires sont manquantes

  Scenario: Format de date invalide
    Given un fichier Excel avec une date au format "2025-12-26" (ISO)
    And la configuration attend le format "JJ/MM/AAAA"
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Valeur de pointage négative
    Given un fichier Excel avec un pointage de -2.5 heures
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Valeur de pointage supérieure à 24
    Given un fichier Excel avec un pointage de 25 heures
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Cellule vide dans colonne obligatoire
    Given un fichier Excel avec une cellule vide dans "CODEPROJET"
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Fichier de sortie existant
    Given un fichier d'entrée "pointages.xlsx"
    And le fichier de sortie "pointages-out.xlsx" existe déjà
    When le fichier est traité
    Then le fichier de sortie est créé avec le nom "pointages-out_2.xlsx"

  Scenario: Nom de feuille pivot trop long
    Given une opération add_pivot_table avec un nom de 35 caractères
    When le fichier est traité
    Then le nom est tronqué à 31 caractères

  Scenario: Nom de feuille pivot avec caractères interdits
    Given une opération add_pivot_table avec le nom "Synthese:2025"
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Liste allowed_people avec doublons
    Given un contrôle allowed_people = "PERS001,PERS002,PERS001"
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Liste forbiden_weekday avec valeur hors plage
    Given un contrôle forbiden_weekday = "0,8"
    When le fichier est traité
    Then un message d'erreur est affiché

  Scenario: Fichier TOML avec section inconnue
    Given un fichier TOML avec une section [UnknownSection]
    When l'application est lancée
    Then un message d'erreur est affiché

  Scenario: Fichier TOML avec paramètre inconnu
    Given un fichier TOML avec un paramètre inconnu dans [Description]
    When l'application est lancée
    Then un message d'erreur est affiché

  Scenario: Option --log-file
    Given un fichier Excel avec des erreurs de contrôle
    And l'option --log-file "errors.log"
    When le fichier est traité
    Then les erreurs sont écrites dans "errors.log"
    And le format des dates est "JJ/MM/AAAA"
