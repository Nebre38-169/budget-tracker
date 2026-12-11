```mermaid
erDiagram
    Transaction {
        int-UNIQUE id PK
        string fitid UK
        int-NOT_NULL amount
        string-NOT_NULL date
        string check_num
        string name
        string memo
    }
```