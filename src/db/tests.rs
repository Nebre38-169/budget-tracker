use super::*;
use crate::{category::SearchIn, ofx::read_transaction};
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

const TRANSACTION_4: &str = r#"
<TRNTYPE>DEBIT
<DTPOSTED>20261204
<TRNAMT>-12.50
<FITID>TEST0002
<CHECKNUM>0
<NAME>TEST
"#;

fn test_db() -> Connection {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute("PRAGMA foreign_keys = ON", []).unwrap();
    migrate(&mut conn).unwrap();
    conn
}

#[test]
fn migration_new_base() {
    let conn = test_db();

    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 4);

    let nb_categories: i64 = conn
        .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
        .unwrap();
    assert_eq!(nb_categories, 10);
}

#[test]
fn foreign_keys_are_enforced() {
    let conn = test_db();

    let result = conn.execute(
        "INSERT INTO rules (motif, places, direction, category) VALUES ('test', 'Name', NULL, 999)",
        [],
    );
    assert!(result.is_err(), "Rule with unknown category was accepted");
}

#[test]
fn migration_keeps_data() {
    let mut conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE transactions(
        id INTEGER PRIMARY KEY,
        fitid TEXT NOT NULL UNIQUE,
        type TEXT NOT NULL,
        amount INTEGER NOT NULL, 
        date TEXT NOT NULL, 
        check_num TEXT, 
        name TEXT, 
        memo TEXT) STRICT;
        INSERT INTO transactions (fitid,type,amount,date,check_num,name,memo) 
    VALUES('TEST001','CREDIT',1250,'2026-06-08','TEST001','TEST NAME','TEST MEMO')",
    )
    .unwrap();

    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 0);

    migrate(&mut conn).unwrap();

    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 4, "Migration was not done");

    let (fitid, category, classified_by): (String, Option<i64>, Option<String>) = conn
        .query_row(
            "SELECT fitid,category,classified_by FROM transactions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(fitid, "TEST001");
    assert_eq!(category, None);
    assert_eq!(classified_by, None);

    let nb_categories: i64 = conn
        .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
        .unwrap();
    assert_eq!(nb_categories, 10);

    migrate(&mut conn).unwrap();
    let nb_categories: i64 = conn
        .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
        .unwrap();
    assert_eq!(nb_categories, 10);
}

#[test]
fn insert_transaction_test() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM transactions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 1, "Unable to insert")
}

#[test]
fn insert_same_transaction() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    let result = insert_transaction(&conn, &t).unwrap();
    assert!(result, "Failed to insert transaction");
    let result = insert_transaction(&conn, &t).unwrap();
    assert!(!result, "Inserted same transaction twice");
}

#[test]
fn insert_valid_data_type() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_3).unwrap();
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
    let t_1 = read_transaction(TRANSACTION_1).unwrap();
    let t_2 = read_transaction(TRANSACTION_2).unwrap();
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
    let t_1 = read_transaction(TRANSACTION_1).unwrap();
    let t_2 = read_transaction(TRANSACTION_3).unwrap();
    let result = insert_transaction(&conn, &t_1).unwrap();
    assert!(result, "Failed to insert first transaction");
    let result = insert_transaction(&conn, &t_2).unwrap();
    assert!(!result, "Failed to detect same fitid");
}

#[test]
fn insert_multiple_transaction() {
    let mut conn = test_db();
    let transactions = [
        read_transaction(TRANSACTION_1).unwrap(),
        read_transaction(TRANSACTION_2).unwrap(),
    ];
    let (success, failed) = import_transactions(&mut conn, &transactions).unwrap();
    assert_eq!(success, 2, "Failed to realize two inserts");
    assert_eq!(failed, 0, "Failed to realize two inserts");
    let (success, failed) = import_transactions(&mut conn, &transactions).unwrap();
    assert_eq!(failed, 2, "Failed to detect transactions already in base");
    assert_eq!(success, 0, "Failed to detect transaction already in base");
}

#[test]
fn read_multiple_transaction() {
    let mut conn = test_db();
    let t = [
        read_transaction(TRANSACTION_4).unwrap(),
        read_transaction(TRANSACTION_1).unwrap(),
    ];
    let (inserted, _duplicates) = import_transactions(&mut conn, &t).unwrap();
    assert_eq!(inserted, 2, "Failed to realize two inserts");
    let reads = list_full_transactions(&conn).unwrap();
    assert_eq!(reads.len(), 2, "Sorted list is empty");
    assert!(reads.is_sorted_by(|a, b| a.transaction.date < b.transaction.date));
    assert_eq!(
        reads[0].transaction.fitid.as_str(),
        "TEST0001",
        "Failed to convert fitid back"
    );
    assert_eq!(
        reads[0].transaction.amount.cents(),
        -1250,
        "Failed to convert amount back"
    );
    assert_eq!(
        reads[0].transaction.memo,
        Some("BOULANGERIE TEST VILLE".to_string()),
        "Failed to convert memo back"
    );
}

#[test]
fn read_unclassified_transaction() {
    let mut conn = test_db();
    let t = [
        read_transaction(TRANSACTION_4).unwrap(),
        read_transaction(TRANSACTION_1).unwrap(),
    ];
    let (inserted, _duplicates) = import_transactions(&mut conn, &t).unwrap();
    assert_eq!(inserted, t.len(), "Failed to realize two inserts");
    let reads = list_unclassified_transactions(&conn).unwrap();
    assert_eq!(
        reads[0].1, t[1],
        "Transaction 1 is not the same after insert"
    );
    assert_eq!(
        reads[1].1, t[0],
        "Transaction 2 is not the same after insert"
    );
    assert_ne!(
        reads[0].0, reads[1].0,
        "Id is the same on the two transactions"
    );
}

#[test]
fn do_not_read_classified_transaction() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    let result = conn
        .execute(
            "UPDATE transactions SET category = 1, classified_by = 'manual' WHERE fitid = :fitid",
            named_params! {":fitid": t.fitid.as_str()},
        )
        .unwrap();
    assert!(result > 0, "Unable to update transaction");

    let reads = list_unclassified_transactions(&conn).unwrap();
    assert!(reads.is_empty(), "Classified transaction where read")
}

#[test]
fn rule_inserted_correct_id() {
    let conn = test_db();
    let nr = NewRule::new("TestMotif001", SearchIn::Both, 1, None).unwrap();
    let r = insert_rule(&conn, nr).unwrap();

    let id: i64 = conn
        .query_row("SELECT id FROM rules", [], |row| row.get(0))
        .unwrap();
    assert_eq!(id, r.id, "New rule id does not match the id in base");
}

#[test]
fn same_rule_rejected() {
    let conn = test_db();
    let nr = NewRule::new(
        "TestMotif001",
        SearchIn::Both,
        1,
        Some(TransactionType::Credit),
    )
    .unwrap();
    let nr_1 = NewRule::new(
        "TestMotif001",
        SearchIn::Both,
        1,
        Some(TransactionType::Credit),
    )
    .unwrap();
    insert_rule(&conn, nr).unwrap();
    assert!(
        insert_rule(&conn, nr_1).is_err(),
        "Unable to reject insertion of same rule"
    );
    let nr_1 = NewRule::new("boulangerie", SearchIn::Name, 6, None).unwrap();
    insert_rule(&conn, nr_1).unwrap();
    let nr_1 = NewRule::new("boulangerie", SearchIn::Name, 6, None).unwrap();
    assert!(
        insert_rule(&conn, nr_1).is_err(),
        "Unable to reject insertion of same rule with null direction"
    );
}

#[test]
fn nonexisting_category_rule_rejected() {
    let conn = test_db();
    let max_id: i64 = conn
        .query_row("SELECT MAX(id) FROM categories", [], |row| row.get(0))
        .unwrap();
    let nr = NewRule::new("TestMotif001", SearchIn::Both, max_id + 10, None).unwrap();
    let r = insert_rule(&conn, nr);
    assert!(
        r.is_err(),
        "Unable to reject rule with nonexisting category"
    )
}

#[test]
fn check_rule_conversion() {
    let conn = test_db();
    let nr_0 = NewRule::new(
        " TestMotif001 ",
        SearchIn::Both,
        1,
        Some(TransactionType::Credit),
    )
    .unwrap();
    let nr_1 = NewRule::new(
        " TestMotif002 ",
        SearchIn::Memo,
        1,
        Some(TransactionType::Debit),
    )
    .unwrap();
    let nr_2 = NewRule::new(" TestMotif003 ", SearchIn::Name, 1, None).unwrap();
    let r_0 = insert_rule(&conn, nr_0).unwrap();
    let (motif, search_in, direction): (String, String, Option<String>) = conn
        .query_row(
            "SELECT motif, places, direction FROM rules WHERE id=:id",
            named_params! { ":id": r_0.id},
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(motif, "testmotif001", "Unable to trim & lower motif");
    assert_eq!(search_in, "Both", "Unable to convert search in name");
    assert_eq!(
        direction,
        Some("CREDIT".to_string()),
        "Unable to convert TransactionType"
    );

    let r_1 = insert_rule(&conn, nr_1).unwrap();
    let (search_in, direction): (String, Option<String>) = conn
        .query_row(
            "SELECT places, direction FROM rules WHERE id=:id",
            named_params! { ":id": r_1.id},
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(search_in, "Memo", "Unable to convert search in name");
    assert_eq!(
        direction,
        Some("DEBIT".to_string()),
        "Unable to convert TransactionType"
    );
    let r_2 = insert_rule(&conn, nr_2).unwrap();
    let (search_in, direction): (String, Option<String>) = conn
        .query_row(
            "SELECT places, direction FROM rules WHERE id=:id",
            named_params! { ":id": r_2.id},
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(search_in, "Name", "Unable to convert search in name");
    assert_eq!(direction, None, "Unable to convert TransactionType");
}

#[test]
fn empty_rules_base() {
    let conn = test_db();
    let rules = list_rules(&conn).unwrap();
    assert!(rules.is_empty(), "Found rules even if none where added");
}

#[test]
fn rule_read() {
    let conn = test_db();
    let nr_0 = NewRule::new(
        "TestMotif001",
        SearchIn::Both,
        1,
        Some(TransactionType::Credit),
    )
    .unwrap();
    let nr_1 = NewRule::new("TestMotif002", SearchIn::Memo, 2, None).unwrap();

    let r_0 = insert_rule(&conn, nr_0).unwrap();
    let r_1 = insert_rule(&conn, nr_1).unwrap();

    let rules = list_rules(&conn).unwrap();

    assert_eq!(rules.len(), 2, "Did not insert or find two inserted rules");
    assert_eq!(rules[0], r_0, "Unable to read first rule");
    assert_eq!(rules[1], r_1, "Unable to convert second rule");
}

#[test]
fn sort_transaction_matching_rule() {
    let mut conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    assert!(
        insert_transaction(&conn, &t).unwrap(),
        "Unable to insert transaction"
    );
    let r = insert_rule(
        &conn,
        NewRule::new("Boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();

    let classified = apply_rules(&mut conn).unwrap();
    assert_eq!(classified, 1, "Unable to sort transaction");

    let (category, classified_by): (i64, String) = conn
        .query_row(
            "SELECT category,classified_by FROM transactions WHERE fitid=:fitid",
            named_params! {":fitid": t.fitid.as_str()},
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(category, r.category_id, "Unable to replicate rule category");
    assert_eq!(
        ClassifiedBy::from_str(&classified_by).unwrap(),
        ClassifiedBy::Rule,
        "Unable to update correct classified_by"
    );
}

#[test]
fn do_not_sort_transaction_not_matching_rule() {
    let mut conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    assert!(
        insert_transaction(&conn, &t).unwrap(),
        "Unable to insert transaction"
    );
    insert_rule(
        &conn,
        NewRule::new(
            "Boulangerie",
            SearchIn::Both,
            1,
            Some(TransactionType::Credit),
        )
        .unwrap(),
    )
    .unwrap();
    let classified = apply_rules(&mut conn).unwrap();
    assert_eq!(classified, 0, "Sort transaction even if not matching");

    let (category, classified_by): (Option<i64>, Option<String>) = conn
        .query_row(
            "SELECT category,classified_by FROM transactions WHERE fitid=:fitid",
            named_params! {":fitid":t.fitid.as_str()},
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(category.is_none(), "Applied category even if not sorted");
    assert!(
        classified_by.is_none(),
        "Applied classified_by even if not sorted"
    );
}

#[test]
fn do_not_sort_manual_transaction() {
    let mut conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    assert!(
        insert_transaction(&conn, &t).unwrap(),
        "Unable to insert transaction"
    );
    assert!(
        conn.execute(
        "UPDATE  transactions SET category = :category_id, classified_by = :classified_by WHERE fitid=:id AND classified_by is NULL",
        named_params! {":category_id": 2, ":classified_by": ClassifiedBy::Manual.as_str(), ":id":t.fitid.as_str()})
        .unwrap() > 0,
        "Unable to sort manually"
    );
    insert_rule(
        &conn,
        NewRule::new("Boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    assert_eq!(
        apply_rules(&mut conn).unwrap(),
        0,
        "Sorted rule even if manual"
    );
    let (category, classified_by): (i64, String) = conn
        .query_row(
            "SELECT category,classified_by FROM transactions WHERE fitid=:fitid",
            named_params! {":fitid":t.fitid.as_str()},
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(category, 2, "Changed category even if manual");
    assert_eq!(
        ClassifiedBy::from_str(&classified_by).unwrap(),
        ClassifiedBy::Manual,
        "Changed classification even if manual"
    );
}

#[test]
fn double_sort() {
    let mut conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    assert!(
        insert_transaction(&conn, &t).unwrap(),
        "Unable to insert transaction"
    );
    insert_rule(
        &conn,
        NewRule::new("Boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    assert_eq!(
        apply_rules(&mut conn).unwrap(),
        1,
        "Did not sort transaction"
    );
    assert_eq!(
        apply_rules(&mut conn).unwrap(),
        0,
        "Did sort transaction after first sort"
    );
}

#[test]
fn get_category() {
    let conn = test_db();
    let cat_id = get_category_id(&conn, "Internet");
    assert!(
        cat_id.is_ok(),
        "Unable to retrieve Id for existing category"
    );
    let cat_id = get_category_id(&conn, "Test");
    assert!(
        cat_id.is_err(),
        "Unable to raise Error for non existing category"
    );
}

fn read_classification(conn: &Connection, fitid: &str) -> (Option<i64>, Option<String>) {
    conn.query_row(
        "SELECT category,classified_by FROM transactions WHERE fitid=:fitid",
        named_params! {":fitid": fitid},
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

#[test]
fn get_existing_transaction_by_fitid() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();

    let read = get_transaction_by_fitid(&conn, t.fitid.as_str()).unwrap();
    assert_eq!(read, t, "Transaction read is not the same as inserted");
}

#[test]
fn get_unknown_transaction_by_fitid() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();

    assert!(
        get_transaction_by_fitid(&conn, "UNKNOWN").is_err(),
        "Found a transaction with unknown fitid"
    );
}

#[test]
fn classify_by_hand_unknown_fitid() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();

    assert!(
        !classify_by_hand(&conn, "UNKNOWN", 1).unwrap(),
        "Reported a classification for unknown fitid"
    );
    let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
    assert_eq!(category, None, "Classified another transaction");
    assert_eq!(classified_by, None, "Classified another transaction");
}

#[test]
fn classify_by_hand_unclassified_transaction() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();

    assert!(
        classify_by_hand(&conn, t.fitid.as_str(), 2).unwrap(),
        "Unable to classify transaction"
    );
    let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
    assert_eq!(category, Some(2), "Wrong category");
    assert_eq!(
        classified_by.as_deref(),
        Some(ClassifiedBy::Manual.as_str()),
        "Wrong classified_by"
    );
}

#[test]
fn classify_by_hand_overrides_rule() {
    let mut conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    insert_rule(
        &conn,
        NewRule::new("Boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 1, "Rule was not applied");

    assert!(
        classify_by_hand(&conn, t.fitid.as_str(), 2).unwrap(),
        "Unable to reclassify transaction sorted by rule"
    );
    let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
    assert_eq!(category, Some(2), "Rule category was not overridden");
    assert_eq!(
        classified_by.as_deref(),
        Some(ClassifiedBy::Manual.as_str()),
        "classified_by is still 'rule'"
    );

    assert_eq!(
        apply_rules(&mut conn).unwrap(),
        0,
        "Rule overwrote manual classification"
    );
}

#[test]
fn classify_by_hand_unknown_category() {
    let conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();

    assert!(
        classify_by_hand(&conn, t.fitid.as_str(), 999).is_err(),
        "Accepted classification with unknown category"
    );
}

// remove_rule(conn: &mut Connection, rule_id: i64) -> Result<(usize, usize), String>
// returns (unclassified, reclassified)

#[test]
fn remove_unknown_rule() {
    let mut conn = test_db();
    assert!(
        remove_rule(&mut conn, 999).is_err(),
        "Removed a rule that does not exist"
    );
}

#[test]
fn removed_rule_not_listed() {
    let mut conn = test_db();
    let r_0 = insert_rule(
        &conn,
        NewRule::new("boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    let r_1 = insert_rule(
        &conn,
        NewRule::new("carrefour", SearchIn::Both, 2, None).unwrap(),
    )
    .unwrap();

    remove_rule(&mut conn, r_0.id).unwrap();

    let rules = list_rules(&conn).unwrap();
    assert_eq!(rules, vec![r_1], "Wrong rules left after removal");
}

#[test]
fn remove_rule_unclassifies_its_transactions() {
    let mut conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    let r = insert_rule(
        &conn,
        NewRule::new("boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 1, "Rule was not applied");

    let (unclassified, reclassified) = remove_rule(&mut conn, r.id).unwrap();
    assert_eq!(unclassified, 1, "Wrong number of unclassified transactions");
    assert_eq!(reclassified, 0, "Wrong number of reclassified transactions");

    let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
    assert_eq!(category, None, "Category was not removed");
    assert_eq!(classified_by, None, "classified_by was not removed");
}

#[test]
fn remove_rule_keeps_manual_classification() {
    let mut conn = test_db();
    let t_manual = read_transaction(TRANSACTION_1).unwrap();
    let t_rule = read_transaction(TRANSACTION_2).unwrap();
    insert_transaction(&conn, &t_manual).unwrap();
    insert_transaction(&conn, &t_rule).unwrap();
    classify_by_hand(&conn, t_manual.fitid.as_str(), 1).unwrap();
    let r = insert_rule(
        &conn,
        NewRule::new("boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 1, "Rule was not applied");

    let (unclassified, reclassified) = remove_rule(&mut conn, r.id).unwrap();
    assert_eq!(unclassified, 1, "Manual transaction was counted");
    assert_eq!(reclassified, 0);

    let (category, classified_by) = read_classification(&conn, t_manual.fitid.as_str());
    assert_eq!(category, Some(1), "Manual category was removed");
    assert_eq!(
        classified_by.as_deref(),
        Some(ClassifiedBy::Manual.as_str()),
        "Manual classification was removed"
    );

    let (category, classified_by) = read_classification(&conn, t_rule.fitid.as_str());
    assert_eq!(category, None, "Rule transaction was not unclassified");
    assert_eq!(classified_by, None, "Rule transaction was not unclassified");
}

#[test]
fn remove_rule_reclassified_by_other_rule() {
    let mut conn = test_db();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    // The longest motif wins: "boulangerie test" classifies the transaction
    let r_long = insert_rule(
        &conn,
        NewRule::new("boulangerie test", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    insert_rule(
        &conn,
        NewRule::new("boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 1, "Rule was not applied");

    let (unclassified, reclassified) = remove_rule(&mut conn, r_long.id).unwrap();
    assert_eq!(unclassified, 1, "Wrong number of unclassified transactions");
    assert_eq!(reclassified, 1, "Transaction was not reclassified");

    let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
    assert_eq!(category, Some(1), "Transaction lost its category");
    assert_eq!(
        classified_by.as_deref(),
        Some(ClassifiedBy::Rule.as_str()),
        "Transaction is not classified by rule"
    );
}

#[test]
fn remove_rule_other_category_untouched() {
    let mut conn = test_db();
    let t_boulangerie = read_transaction(TRANSACTION_1).unwrap(); // NAME: BOULANGERIE TEST
    let t_test = read_transaction(TRANSACTION_4).unwrap(); // NAME: TEST
    insert_transaction(&conn, &t_boulangerie).unwrap();
    insert_transaction(&conn, &t_test).unwrap();
    insert_rule(
        &conn,
        NewRule::new("boulangerie", SearchIn::Both, 1, None).unwrap(),
    )
    .unwrap();
    let r_test = insert_rule(
        &conn,
        NewRule::new("test", SearchIn::Both, 2, None).unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 2, "Rules were not applied");

    let (unclassified, reclassified) = remove_rule(&mut conn, r_test.id).unwrap();
    assert_eq!(unclassified, 1, "Transaction of other category was unclassified");
    assert_eq!(reclassified, 0);

    let (category, _) = read_classification(&conn, t_boulangerie.fitid.as_str());
    assert_eq!(category, Some(1), "Other category transaction was modified");
    let (category, _) = read_classification(&conn, t_test.fitid.as_str());
    assert_eq!(category, None, "Transaction was not unclassified");
}

// remove_category(conn: &mut Connection, category_name: &str) -> Result<(usize, usize), String>
// returns (unclassified, reclassified)

#[test]
fn remove_unknown_category() {
    let mut conn = test_db();
    assert!(
        remove_category(&mut conn, "Unknown").is_err(),
        "Removed a category that does not exist"
    );
    assert_eq!(
        list_categories(&conn).unwrap().len(),
        10,
        "A category was removed"
    );
}

#[test]
fn removed_category_not_listed() {
    let mut conn = test_db();
    remove_category(&mut conn, "Extra").unwrap();

    let categories = list_categories(&conn).unwrap();
    assert_eq!(categories.len(), 9, "Category was not removed");
    assert!(
        categories.iter().all(|c| c.name != "Extra"),
        "Removed category is still listed"
    );
}

#[test]
fn remove_category_removes_its_rules() {
    let mut conn = test_db();
    let courses = get_category_id(&conn, "Courses").unwrap();
    let extra = get_category_id(&conn, "Extra").unwrap();
    insert_rule(
        &conn,
        NewRule::new("carrefour", SearchIn::Both, courses, None).unwrap(),
    )
    .unwrap();
    let r_extra = insert_rule(
        &conn,
        NewRule::new("cinema", SearchIn::Both, extra, None).unwrap(),
    )
    .unwrap();

    remove_category(&mut conn, "Courses").unwrap();

    let rules = list_rules(&conn).unwrap();
    assert_eq!(rules, vec![r_extra], "Rules of removed category are left");
}

#[test]
fn remove_category_unclassifies_manual_and_rule() {
    let mut conn = test_db();
    let courses = get_category_id(&conn, "Courses").unwrap();
    let t_manual = read_transaction(TRANSACTION_1).unwrap();
    let t_rule = read_transaction(TRANSACTION_2).unwrap();
    insert_transaction(&conn, &t_manual).unwrap();
    insert_transaction(&conn, &t_rule).unwrap();
    classify_by_hand(&conn, t_manual.fitid.as_str(), courses).unwrap();
    insert_rule(
        &conn,
        NewRule::new("boulangerie", SearchIn::Both, courses, None).unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 1, "Rule was not applied");

    let (unclassified, reclassified) = remove_category(&mut conn, "Courses").unwrap();
    assert_eq!(unclassified, 2, "Wrong number of unclassified transactions");
    assert_eq!(reclassified, 0, "Reclassified with a removed rule");

    for t in [&t_manual, &t_rule] {
        let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
        assert_eq!(category, None, "Category of {} was not removed", t.fitid);
        assert_eq!(
            classified_by, None,
            "classified_by of {} was not removed",
            t.fitid
        );
    }
}

#[test]
fn remove_category_reclassified_by_other_category_rule() {
    let mut conn = test_db();
    let courses = get_category_id(&conn, "Courses").unwrap();
    let extra = get_category_id(&conn, "Extra").unwrap();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    // The longest motif wins: "boulangerie test" classifies in Courses
    insert_rule(
        &conn,
        NewRule::new("boulangerie test", SearchIn::Both, courses, None).unwrap(),
    )
    .unwrap();
    insert_rule(
        &conn,
        NewRule::new("boulangerie", SearchIn::Both, extra, None).unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 1, "Rule was not applied");
    assert_eq!(read_classification(&conn, t.fitid.as_str()).0, Some(courses));

    let (unclassified, reclassified) = remove_category(&mut conn, "Courses").unwrap();
    assert_eq!(unclassified, 1, "Wrong number of unclassified transactions");
    assert_eq!(reclassified, 1, "Transaction was not reclassified");

    let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
    assert_eq!(category, Some(extra), "Not reclassified in other category");
    assert_eq!(
        classified_by.as_deref(),
        Some(ClassifiedBy::Rule.as_str()),
        "Transaction is not classified by rule"
    );
}

#[test]
fn remove_category_other_category_untouched() {
    let mut conn = test_db();
    let extra = get_category_id(&conn, "Extra").unwrap();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    classify_by_hand(&conn, t.fitid.as_str(), extra).unwrap();

    let (unclassified, reclassified) = remove_category(&mut conn, "Courses").unwrap();
    assert_eq!(unclassified, 0, "Transaction of other category was unclassified");
    assert_eq!(reclassified, 0);

    let (category, classified_by) = read_classification(&conn, t.fitid.as_str());
    assert_eq!(category, Some(extra), "Other category transaction was modified");
    assert_eq!(
        classified_by.as_deref(),
        Some(ClassifiedBy::Manual.as_str()),
        "Manual classification was modified"
    );
}

// insert_category(conn: &Connection, name: &str, budget_group: BudgetGroup, behavior: Behavior)
//     -> Result<Category, String>

#[test]
fn inserted_category_listed() {
    let conn = test_db();
    let c = insert_category(&conn, "Cinema", BudgetGroup::Extra, Behavior::Spread).unwrap();

    let categories = list_categories(&conn).unwrap();
    assert_eq!(categories.len(), 11, "Category was not inserted");
    let read = categories
        .iter()
        .find(|cat| cat.id == c.id)
        .expect("No category with returned id");
    assert_eq!(read.name, "Cinema", "Wrong name");
    assert_eq!(read.budget_group, BudgetGroup::Extra, "Wrong budget group");
    assert_eq!(read.behavior, Behavior::Spread, "Wrong behavior");
}

#[test]
fn inserted_category_trimmed() {
    let conn = test_db();
    let c = insert_category(&conn, "  Cinema  ", BudgetGroup::Extra, Behavior::Spread).unwrap();
    assert_eq!(c.name, "Cinema", "Returned name was not trimmed");
    assert_eq!(
        get_category_id(&conn, "Cinema").unwrap(),
        c.id,
        "Name was not trimmed in base"
    );
}

#[test]
fn duplicate_category_rejected() {
    let conn = test_db();
    assert!(
        insert_category(&conn, "Courses", BudgetGroup::FixedCharge, Behavior::Spread).is_err(),
        "Inserted a category with an existing name"
    );
    assert!(
        insert_category(&conn, " Courses ", BudgetGroup::FixedCharge, Behavior::Spread).is_err(),
        "Inserted an existing name surrounded by spaces"
    );
    assert_eq!(list_categories(&conn).unwrap().len(), 10);
}

#[test]
fn empty_category_rejected() {
    let conn = test_db();
    for name in ["", "   "] {
        assert!(
            insert_category(&conn, name, BudgetGroup::Extra, Behavior::Spread).is_err(),
            "Inserted category with empty name {:?}",
            name
        );
    }
    assert_eq!(list_categories(&conn).unwrap().len(), 10);
}

// list_salary_dates(conn: &Connection) -> Result<Vec<NaiveDate>, String>

const SALARY_1: &str = r#"
<TRNTYPE>CREDIT
<DTPOSTED>20261028
<TRNAMT>2000.00
<FITID>TEST0101
<NAME>VIR EMPLOYEUR TEST
<MEMO>SALAIRE OCTOBRE
"#;

const SALARY_2: &str = r#"
<TRNTYPE>CREDIT
<DTPOSTED>20261127
<TRNAMT>2050.00
<FITID>TEST0102
<NAME>VIR EMPLOYEUR TEST
<MEMO>SALAIRE NOVEMBRE
"#;

fn sorted(mut dates: Vec<NaiveDate>) -> Vec<NaiveDate> {
    dates.sort();
    dates
}

#[test]
fn salary_dates_empty_base() {
    let conn = test_db();
    assert!(
        list_salary_dates(&conn).unwrap().is_empty(),
        "Found salary dates in an empty base"
    );
}

#[test]
fn unclassified_transaction_not_salary() {
    let conn = test_db();
    let t = read_transaction(SALARY_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    assert!(
        list_salary_dates(&conn).unwrap().is_empty(),
        "Unclassified transaction returned as salary"
    );
}

#[test]
fn salary_dates_returned() {
    let conn = test_db();
    let salaire = get_category_id(&conn, "Salaire").unwrap();
    for raw in [SALARY_1, SALARY_2] {
        let t = read_transaction(raw).unwrap();
        insert_transaction(&conn, &t).unwrap();
        classify_by_hand(&conn, t.fitid.as_str(), salaire).unwrap();
    }

    let dates = sorted(list_salary_dates(&conn).unwrap());
    assert_eq!(
        dates,
        vec![
            NaiveDate::from_ymd_opt(2026, 10, 28).unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 27).unwrap(),
        ]
    );
}

#[test]
fn other_category_not_salary() {
    let conn = test_db();
    let courses = get_category_id(&conn, "Courses").unwrap();
    let t = read_transaction(TRANSACTION_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    classify_by_hand(&conn, t.fitid.as_str(), courses).unwrap();

    assert!(
        list_salary_dates(&conn).unwrap().is_empty(),
        "Transaction of another budget group returned as salary"
    );
}

#[test]
fn salary_classified_by_rule() {
    let mut conn = test_db();
    let salaire = get_category_id(&conn, "Salaire").unwrap();
    let t = read_transaction(SALARY_1).unwrap();
    insert_transaction(&conn, &t).unwrap();
    insert_rule(
        &conn,
        NewRule::new(
            "employeur",
            SearchIn::Name,
            salaire,
            Some(TransactionType::Credit),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(apply_rules(&mut conn).unwrap(), 1, "Rule was not applied");

    assert_eq!(
        list_salary_dates(&conn).unwrap(),
        vec![NaiveDate::from_ymd_opt(2026, 10, 28).unwrap()]
    );
}

#[test]
fn any_category_of_salary_group_is_salary() {
    let conn = test_db();
    let salaire = get_category_id(&conn, "Salaire").unwrap();
    let other = insert_category(&conn, "Salaire 2", BudgetGroup::Salary, Behavior::Punctual)
        .unwrap()
        .id;
    let t_1 = read_transaction(SALARY_1).unwrap();
    let t_2 = read_transaction(SALARY_2).unwrap();
    insert_transaction(&conn, &t_1).unwrap();
    insert_transaction(&conn, &t_2).unwrap();
    classify_by_hand(&conn, t_1.fitid.as_str(), salaire).unwrap();
    classify_by_hand(&conn, t_2.fitid.as_str(), other).unwrap();

    let dates = sorted(list_salary_dates(&conn).unwrap());
    assert_eq!(
        dates,
        vec![
            NaiveDate::from_ymd_opt(2026, 10, 28).unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 27).unwrap(),
        ],
        "A category of the Salary group was ignored"
    );
}
