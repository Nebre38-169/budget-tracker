use std::str::FromStr;

use crate::{amount::Amount, transaction::Fitid};

use super::*;

fn tx(name: &str, memo: &str, t_type: TransactionType) -> Transaction {
    Transaction {
        transaction_type: t_type,
        date: chrono::Utc::now().date_naive(),
        amount: Amount::from_cents(0),
        fitid: Fitid::new("TEST001".to_string()).unwrap(),
        check_num: None,
        name: Some(name.to_string()),
        memo: Some(memo.to_string()),
    }
}

fn tx_nameless(t_type: TransactionType) -> Transaction {
    Transaction {
        transaction_type: t_type,
        date: chrono::Utc::now().date_naive(),
        amount: Amount::from_cents(0),
        fitid: Fitid::new("TEST001".to_string()).unwrap(),
        check_num: None,
        name: None,
        memo: None,
    }
}

/// Builds a Rule the same way the application does: NewRule::new (validation
/// and normalization), then the id given at insertion.
fn rule(id: i64, motif: &str, search_in: SearchIn, direction: Option<TransactionType>) -> Rule {
    Rule::from_new_rule(NewRule::new(motif, search_in, 1, direction).unwrap(), id)
}

#[test]
fn no_rules_match() {
    let rules = [rule(0, "salary", SearchIn::Name, None)];
    let t_1 = tx("Name", "Memo", TransactionType::Credit);
    let result = find_rule(&t_1, &rules);
    assert!(result.is_none(), "Rules found even when none match");
}

#[test]
fn name_rule_match() {
    let rules = [
        rule(0, "salary", SearchIn::Name, None),
        rule(1, "salary", SearchIn::Memo, None),
    ];
    let t_1 = tx("salary", "", TransactionType::Credit);
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 0, "Unable to find the rule by name");
}

#[test]
fn memo_rule_match() {
    let rules = [
        rule(0, "salary", SearchIn::Name, None),
        rule(1, "salary", SearchIn::Memo, None),
    ];
    let t_1 = tx("", "salary", TransactionType::Credit);
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 1, "Unable to find the rule by memo");
}

#[test]
fn both_rule_match() {
    let rules = [
        rule(0, "salary", SearchIn::Name, None),
        rule(1, "salary", SearchIn::Both, None),
    ];
    let t_1 = tx("", "salary", TransactionType::Credit);
    let result = find_rule(&t_1, &rules);
    assert_eq!(
        result.unwrap().id,
        1,
        "Unable to find the rule with both search"
    );
}

#[test]
fn uppercase_rule_match() {
    let rules = [
        rule(0, "CarreFour", SearchIn::Name, None),
        rule(1, "salary", SearchIn::Memo, None),
    ];
    let t_1 = tx("CARREFOUR", "", TransactionType::Credit);
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 0, "Unable to find rule with uppercase");
}

#[test]
fn longer_rule_win() {
    let mut rules = [
        rule(0, "CARREFOUR", SearchIn::Both, None),
        rule(1, "CARREFOUR ENERGIE", SearchIn::Both, None),
    ];
    let t_1 = tx("CARREFOUR ENERGIE", "", TransactionType::Credit);
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 1, "Unable to return the longest rule");
    rules.reverse();
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 1, "Unable to return the longest rule");
}

#[test]
fn smallest_id_rule_win() {
    let rules = [
        rule(1, "carre", SearchIn::Both, None),
        rule(0, "efour", SearchIn::Both, None),
    ];
    let t_1 = tx("CARREFOUR", "", TransactionType::Credit);
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 0, "Unable to return the smallest id");
}

#[test]
fn transaction_type_rule() {
    let t_1 = tx("CARREFOUR", "", TransactionType::Credit);
    let t_2 = tx("CARREFOUR", "", TransactionType::Debit);

    let rules = [rule(
        0,
        "carrefour",
        SearchIn::Both,
        Some(TransactionType::Debit),
    )];
    let result = find_rule(&t_1, &rules);
    assert!(
        result.is_none(),
        "Rule found even with no matching TransactionType"
    );
    let result = find_rule(&t_2, &rules);
    assert!(
        result.is_some(),
        "Unable to find rule with matching direction"
    );

    let rules = [rule(0, "carrefour", SearchIn::Both, None)];
    let result = find_rule(&t_1, &rules);
    assert!(result.is_some(), "Unable to find rule with no direction");
    let result = find_rule(&t_2, &rules);
    assert!(result.is_some(), "Unable to find rule with no direction");
}

#[test]
fn name_less_transaction_rule() {
    let rules = [rule(1, "carrefour", SearchIn::Both, None)];
    let t_1 = tx_nameless(TransactionType::Debit);
    let result = find_rule(&t_1, &rules);
    assert!(result.is_none(), "Rule found even with no name/memo");
}

#[test]
fn new_rule_rejects_empty_motif() {
    assert!(
        NewRule::new("", SearchIn::Both, 1, None).is_err(),
        "New rule created with empty motif"
    );
    assert!(
        NewRule::new("   ", SearchIn::Both, 1, None).is_err(),
        "New rule created with blank motif"
    );
}

#[test]
fn new_rule_normalizes_motif() {
    let nr = NewRule::new("  CarreFour ", SearchIn::Both, 1, None).unwrap();
    assert_eq!(nr.motif(), "carrefour", "Motif not trimmed and lowercased");
}

#[test]
fn rule_enum_str_conversion() {
    let b = BudgetGroup::from_str("Salary").unwrap();
    assert_eq!(
        b.as_str(),
        "Salary",
        "Unable to convert back to Salary for budget group"
    );
    let b = Behavior::from_str("Punctual").unwrap();
    assert_eq!(
        b.as_str(),
        "Punctual",
        "Unable to convert back to punctual for behavior"
    );
    let s = SearchIn::from_str("Both").unwrap();
    assert_eq!(
        s.as_str(),
        "Both",
        "Unable to convert back to both for search in"
    );
}
