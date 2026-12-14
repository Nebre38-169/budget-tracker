```mermaid
erDiagram
    Transactions {
        int id PK
        string fitid UK
        string type
        int amount
        string date
        string? check_num
        string? name
        string? memo
        int? category
        string? classified_by
    }

    Categories {
        int id PK
        string budget_group
        string name UK
        string behavior
    }

    Rules {
        int id PK
        string motif
        string places
        string? type
        int category
    }

    Categories ||--|o Transactions : for
    Categories ||--o{ Rules : for
```