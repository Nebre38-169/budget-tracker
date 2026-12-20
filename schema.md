```mermaid
erDiagram
    transactions {
        int id PK
        string fitid UK
        string type "DEBIT | CREDIT"
        int amount "centimes"
        string date "YYYY-MM-DD"
        string? check_num
        string? name
        string? memo
        int? category FK
        string? classified_by "rule | manual"
    }

    categories {
        int id PK
        string budget_group "Salary | FixedCharge | Saving | Extra"
        string name UK
        string behavior "Punctual | Spread"
    }

    rules {
        int id PK
        string motif "en minuscules"
        string places "Name | Memo | Both"
        string? direction "DEBIT | CREDIT, NULL = les deux"
        int category FK
    }

    categories |o--o{ transactions : classe
    categories ||--o{ rules : cible
```

## Contraintes

Toutes les tables sont en `STRICT`. Les clés étrangères sont activées à chaque ouverture (`PRAGMA foreign_keys = ON`).

### transactions

- `fitid` est `UNIQUE` : sert au dédoublonnage à l'import (`INSERT OR IGNORE`).
- `classified_by` : `CHECK (classified_by IN ('rule', 'manual'))`.
- `category` → `categories(id)`, sans `ON DELETE` : la suppression d'une catégorie encore utilisée est refusée. Le code doit d'abord remettre `category` et `classified_by` à `NULL`.
- `category` et `classified_by` sont `NULL` ensemble ou renseignés ensemble. Ce n'est pas une contrainte SQL (impossible à ajouter par `ALTER TABLE`), c'est garanti par le code.
- Une règle ne doit jamais écraser une classification `manual`.

### categories

- `name` est `UNIQUE`.
- `budget_group` et `behavior` n'ont pas de `CHECK`, pour pouvoir ajouter des valeurs sans reconstruire la table. Les enums Rust (`FromStr`) font la validation.

### rules

- `places` : `CHECK (places IN ('Name', 'Memo', 'Both'))`.
- `direction` : `CHECK (direction IN ('DEBIT', 'CREDIT'))`, `NULL` autorisé.
- `category` est `NOT NULL` → `categories(id)` avec `ON DELETE CASCADE` : supprimer une catégorie supprime ses règles.
- Unicité d'une règle : index unique `rules_unique` sur `(motif, places, IFNULL(direction, ''))` (migration 4). L'`IFNULL` est nécessaire car SQLite considère deux `NULL` comme différents : avec seulement la contrainte `UNIQUE (motif, places, direction)` de la migration 2, deux règles identiques avec `direction` à `NULL` étaient acceptées.
- Correspondance : insensible à la casse ; la règle au motif le plus long gagne, puis le plus petit `id` en cas d'égalité.

## Versions (`PRAGMA user_version`)

| Version | Contenu |
| --- | --- |
| 1 | table `transactions` |
| 2 | tables `categories` et `rules`, colonnes `category` et `classified_by` sur `transactions` |
| 3 | 10 catégories de départ |
| 4 | index unique `rules_unique` sur `rules (motif, places, IFNULL(direction, ''))` |
