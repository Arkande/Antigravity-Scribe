# ANTIGRAVITY.md version 20251226

## General Instructions:

- GEN01 : En générant du code Rust, appliquer les règles spécifiées dans la section Coding Style.
- GEN02 : Vérifier que chaque fonction rust a un commentaire en français.
- GEN03 : Le code doit être compatible Rust 1.91.
- GEN04 : Aucune procédure ou fonction ne doit faire plus de 100 lignes.
- GEN05 : Pour tout projet ajoute l'option "-o" ou "--output" + fichier qui permet d'indiquer le nom du fichier de sortie.

## Coding Style:

- STY01 : Utilise 4 espaces pour l'indentation. 
- STY02 : Le caractère TAB est interdit.
- STY03 : Utilise la notation camelCase et non SnakeCase
- STY04 : Les noms des paramètres des fonctions sont préfixés par p
- STY05 : Les noms des champs des structures sont préfixés par m
- STY06 : Il y a une ligne vide avant les instructions for, if, match
- STY07 : Les noms des variables commencent par une minuscule
- STY08 : Les noms des constantes sont en majuscules
- STY09 : Les noms des méthodes commencent par une minuscule
- STY10 : Les noms des structures et des enums commencent par une majuscule
- STY11 : Il y a un espace avant et après les opérateurs
- STY12 : Il y a un espace après une parenthèse ouvrante et avant une parenthèse fermante sauf s'il n'y a aucune texte entre les deux parenthèses
- STY13 : Ajoute #![allow(non_snake_case)] au début du fichier main.rs pour ne pas avoir de warning sur la nomenclature des objets

## Logging:

- LOG01 : Utilise le logging de Rust avec le crate log.
- LOG02 : Les messages de logging sont en français.
- LOG03 : Ajoute un message de debug au début de chaque méthode avec "E>> " + le nom de la méthode + les valeurs des paramètres en entrée
- LOG04 : Pour tout projet ajoute l'option "-l" ou "--logfile" + fichier qui permet d'indiquer le nom du fichier log.
- LOG05 : Pour tout projet ajoute l'option "-v" ou "--verbose" + niveau de log.

## Dependencies:

- DEP01 : Réduire au maximum les dépendances externes sauf si nécessaire.
- DEP02 : Lorsqu'une dépendance est nécessaire justifier son utilisation.
- DEP03 : Les erreurs sont gérées par la crate anyhow.
- DEP04 : Les options de la ligne de commande sont gérées par la crate clap.    
- DEP05 : Le logging est géré par la crate log ou log4rs si la crate log ne suffit pas.

## Tests:

- TST01 : Chaque fonctionnalité identifiée par un code sur 4 caractères préfixé par FCT fait l'objet d'un répertoire de test spécifique déclaré comme sous-répertoire de Test. Le répertoire de test d'une fonctionnalité donnée est identifié par le code de la fonctionnalité préfixé de TST.
- TST02 : Chaque répertoire de test contient au moins un fichier de test. Ce fichier de test est le fichier shell qui lance les différents cas de test. Il est identifié par le code de la fonctionnalité sur 4 caractères (donc sans le préfixe FCT) suffixé par _main.
- TST03 : Chaque fichier de cas de test est identifié par le code de la fonctionnalité sur 4 caractères (donc sans le préfixe FCT) suffixé par _ suivi d'un libellé descriptif.
- TST04 : Dans le fichier shell, pour chaque lancement d'un cas de test, les sorties STDOUT et STDERR sont redirigées vers un fichier de log nommé comme le cas de test mais avec l'extension .log

## Errors:
- ERR01 : Les erreurs applicatives sont référencées dans une enum dédiée.
- ERR02 : Préférer ? à match() quand l'erreur doit être simplement propagée sans modification.
- ERR03 : Implémenter From() et Display() pour l'enum d'erreur.
- ERR04 : Utiliser la crate anyhow pour les erreurs dynamiques.
- ERR05 : Ajouter du contexte à l'erreur en utilisant anyhow::Context.
- ERR06 : Eviter unwrap() et expect().
- ERR07 : L'utilisation de panic() est interdite.


