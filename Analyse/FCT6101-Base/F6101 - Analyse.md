# Traitement de fichiers Excel avec opérations et contrôles

## Objectif
Permettre le traitement de fichiers Excel contenant des données de pointage
en appliquant des opérations et des contrôles définis dans un fichier de configuration TOML.

Le fichier Excel en entrée reste inchangé, et un nouveau fichier est généré avec les modifications.

---

## Principe général

- L'application lit un fichier Excel en entrée
- Un fichier de configuration TOML définit les opérations et contrôles à appliquer
- Les transformations sont effectuées en mémoire
- Le résultat est écrit dans un nouveau fichier Excel

---

## Structure du fichier Excel

Le fichier Excel doit contenir au minimum les colonnes suivantes :

- **CODEPROJET** : code du projet
- **CODETACHE** : code de la tâche dans le projet
- **CODEPERSONNE** : code identifiant la personne
- **DATEPOINTAGE** : date du pointage (format français JJ/MM/AAAA, sans heure)
- **POINTAGE** : nombre d'heures pointées (décimal, de 0.0 à 24.0)

**Note** : Les noms de colonnes ci-dessus sont des exemples. Les noms réels sont mappés via la section [Description] du fichier TOML.

**Feuilles multiples** : Si le fichier Excel contient plusieurs feuilles, spécifier le nom de la feuille à traiter dans la section [Description] avec le paramètre `sheet_name`.

---

## Configuration TOML

**Encodage** : Le fichier TOML doit être encodé en UTF-8.

**Validation** : Les sections et paramètres inconnus génèrent une erreur.

**Syntaxe des sections répétables** : Utiliser des noms uniques pour les sections [Operation] et [Check] :
- `[Operation_DeleteColumn]`, `[Operation_DeleteProject]`, `[Operation_AddPivot]`, etc.
- `[Check_AllowedPeople]`, `[Check_ForbiddenWeekday]`, `[Check_MaxWorkload]`, etc.

**Ordre d'exécution** : Les opérations et contrôles s'exécutent dans l'ordre du fichier TOML. Les opérations sont chaînées (chaque opération voit les modifications précédentes).

### Section [Description]

Définit le mapping entre les noms de colonnes logiques et les noms réels dans le fichier Excel :

- `project_code` : nom de la colonne contenant le code projet
- `task_code` : nom de la colonne contenant le code tâche
- `people_code` : nom de la colonne contenant le code personne
- `score_date` : nom de la colonne contenant la date de pointage (format JJ/MM/AAAA)
- `score_value` : nom de la colonne contenant la valeur du pointage (décimal, 0.0-24.0)
- `sheet_name` : (optionnel) nom de la feuille Excel à traiter

---

## Opérations disponibles

### Suppression de colonne (`delete_column`)

Supprime une ou plusieurs colonnes du fichier Excel.

**Paramètre** :
- Liste de noms de colonnes séparés par virgule
- Espaces après virgules autorisés
- Doublons interdits (erreur)

**Contraintes** (appliquées à chaque colonne) :
- La colonne doit exister
- La colonne ne doit pas être une colonne indispensable

**Exemples** :
```toml
# Suppression d'une seule colonne
[Operation_DeleteColumn1]
delete_column = "COMMENTAIRE"

# Suppression de plusieurs colonnes
[Operation_DeleteColumn2]
delete_column = "COMMENTAIRE, DESCRIPTION, NOTE"
```

---

### Suppression de projet (`delete_project`)

Supprime toutes les lignes d'un projet donné.

**Exemple** :
```toml
[Operation_DeleteProject]
delete_project = "PROJ001"
```

---

### Ajout de tableau croisé (`add_pivot_table`)

Crée une nouvelle feuille avec un tableau croisé dynamique.

**Paramètres** :
- `columns` : liste de colonnes pour les colonnes du pivot (chaîne vide = non défini), les éléments doivent correspondre à des titres de colonnes valides et ne doivent pas être dupliqués.
- `lines` : liste de colonnes pour les lignes du pivot, les éléments doivent correspondre à des titres de colonnes valides et ne doivent pas être dupliqués.
- `values` : type d'agrégation et colonne de valeurs (format: `type:colonne`)

**Types d'agrégation** :
- `sum_of` : somme des valeurs (NULL/vides traités comme 0)
- `count` : comptage des valeurs

**Parsing** :
- Espaces autorisés autour du `:` (ex: `sum_of : POINTAGE`)
- Casse insensible (ex: `SUM_OF`, `Sum_Of`)
- Séparateur `:` obligatoire (erreur si absent)

**Contraintes** :
- La colonne de valeurs doit être numérique pour `sum_of`
- Au moins `columns` ou `lines` doit être défini
- Nom de feuille : max 31 caractères, caractères interdits : `: \ / ? * [ ]`
- Si feuille existe : ajout suffixe numérique (ex: `Synthese_2`)

**Exemple** :
```toml
[Operation_AddPivot]
add_pivot_table = "Synthese"
columns = "CODEPROJET"
lines = "CODEPERSONNE"
values = "sum_of:POINTAGE"
```

---

## Contrôles disponibles

**Gestion des erreurs** :
- Toutes les erreurs sont collectées et affichées en fin de traitement
- Sortie par défaut : console (stderr)
- Option `--log-file` pour rediriger vers un fichier
- Format des dates dans les messages : JJ/MM/AAAA

### Personnes autorisées (`allowed_people`)

Vérifie que seules les personnes autorisées ont pointé sur un projet.

**Paramètres** :
- `filter_on_project` : code du projet à contrôler
- `allowed_people` : liste des codes personnes autorisées (séparés par virgule)
  - Espaces après virgules autorisés
  - Doublons interdits (erreur)
  - Liste vide interdite (erreur)

**Exemple** :
```toml
[Check_AllowedPeople]
filter_on_project = "PROJ001"
allowed_people = "PERS001, PERS002, PERS003"
```

---

### Jours interdits (`forbiden_weekday`)

Vérifie qu'aucun pointage n'a été effectué sur les jours interdits.

**Paramètre** :
- Liste de numéros de jours (1=lundi, 7=dimanche)
- Valeurs hors plage (0, 8, etc.) : erreur
- Doublons interdits (erreur)

**Exemple** :
```toml
[Check_ForbiddenWeekday]
forbiden_weekday = "6,7"  # Samedi et dimanche interdits
```

---

### Charge maximale par jour (`max_workload_by_day`)

Vérifie que la somme des pointages par personne et par jour ne dépasse pas un maximum.

**Paramètre** :
- Nombre d'heures maximum (entre 1 et 24)
- Agrégation par même jour calendaire (pas d'heure)

**Exemple** :
```toml
[Check_MaxWorkload]
max_workload_by_day = 8
```

---

## Ligne de commande

```bash
admintools -c <fichier_config.toml> <fichier_excel.xlsx> [-o <fichier_sortie.xlsx>] [--log-file <log.txt>]
```

**Options** :
- `-c` : fichier de configuration TOML (obligatoire, encodage UTF-8)
- `-o` : fichier de sortie (optionnel, par défaut : `<nom_entree>-out.xlsx`)
  - Accepte chemin absolu, relatif, ou nom de fichier
  - Si fichier existe : création avec suffixe numérique (_2, _3, etc.)
- `--log-file` : fichier de log pour les erreurs (optionnel, par défaut : console)

**Comportement** :
- Si le fichier d'entrée n'existe pas : message d'erreur
- Si aucun fichier de configuration : message d'erreur
- Le fichier de sortie est créé dans le même répertoire que le fichier d'entrée
- Si répertoire en lecture seule : erreur explicite
- Formatage Excel préservé (couleurs, bordures, formules)
- Colonnes non mentionnées dans [Description] conservées
- Cellules vides dans colonnes obligatoires : erreur
