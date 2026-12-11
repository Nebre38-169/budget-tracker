use std::result;

use super::*;
use crate::ofx::read_transaction;
use chrono::NaiveDate;

const TRANSACTION_1: &str = r#"
<TRNTYPE>DEBIT
<DTPOSTED>20261203
<TRNAMT>-12.50
<FITID>TEST0001
<CHECKNUM>0
<NAME>BOULANGERIE TEST
<MEMO>BOULANGERIE TEST VILLE
"#;

const TRANSACTION_2: &str = r#"
<TRNTYPE>DEBIT
<DTPOSTED>20261203
<TRNAMT>-12.50
<FITID>TEST0002
<CHECKNUM>0
<NAME>BOULANGERIE TEST
<MEMO>BOULANGERIE TEST VILLE
"#;

const TRANSACTION_3: &str = r#"
<TRNTYPE>DEBIT
<DTPOSTED>20261204
<TRNAMT>-12.50
<FITID>TEST0001
<CHECKNUM>0
<NAME>TEST
"#;

fn test_db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    init_schema(&conn).unwrap();
    conn
}

#[test]
fn insert_transaction_test() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1.to_string()).unwrap();
    insert_transaction(&conn, &t).unwrap();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM transactions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 1, "Unable to insert")
}

#[test]
fn insert_same_transaction() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1.to_string()).unwrap();
    let result = insert_transaction(&conn, &t).unwrap();
    assert!(result, "Failed to insert transaction");
    let result = insert_transaction(&conn, &t).unwrap();
    assert!(!result, "Inserted same transaction twice");
}

#[test]
fn insert_valid_data_type() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_3.to_string()).unwrap();
    let result = insert_transaction(&conn, &t).unwrap();
    assert!(result, "Failed to insert transaction");
    let (t_type, amount, date, check_num, name, memo): (
        String,
        i64,
        NaiveDate,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = conn
        .query_row(
            "SELECT type,amount,date,check_num,name,memo FROM transactions WHERE fitid=?1",
            [t.fitid.as_str()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(t_type, "DEBIT");
    assert_eq!(amount, -1250);
    assert_eq!(date, NaiveDate::from_ymd_opt(2026, 12, 4).unwrap());
    assert_eq!(check_num.as_deref(), Some("0"));
    assert_eq!(name.as_deref(), Some("TEST"));
    assert_eq!(memo.as_deref(), None);
}

#[test]
fn insert_same_content_different_fitid() {
    let conn = test_db();
    let t_1 = read_transaction(TRANSACTION_1.to_string()).unwrap();
    let t_2 = read_transaction(TRANSACTION_2.to_string()).unwrap();
    let result = insert_transaction(&conn, &t_1).unwrap();
    assert!(result, "Failed to insert first transaction");
    let result = insert_transaction(&conn, &t_2).unwrap();
    assert!(
        result,
        "Failed to insert second transaction with different fitid"
    );
}

#[test]
fn insert_same_fitid_different_content() {
    let conn = test_db();
    let t_1 = read_transaction(TRANSACTION_1.to_string()).unwrap();
    let t_2 = read_transaction(TRANSACTION_3.to_string()).unwrap();
    let result = insert_transaction(&conn, &t_1).unwrap();
    assert!(result, "Failed to insert first transaction");
    let result = insert_transaction(&conn, &t_2).unwrap();
    assert!(!result, "Failed to detect same fitid");
}
