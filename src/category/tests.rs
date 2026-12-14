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

#[test]
fn no_rules_match() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(0, "salary".to_string(), SearchIn::Name, &c_1, None).unwrap();
    let t_1 = tx("Name", "Memo", TransactionType::Credit);
    let rules = [r_1];
    let result = find_rule(&t_1, &rules);
    assert!(result.is_none(), "Rules found even when none match");
}

#[test]
fn name_rule_match() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(0, "salary".to_string(), SearchIn::Name, &c_1, None).unwrap();
    let r_2 = Rule::new(1, "salary".to_string(), SearchIn::Memo, &c_1, None).unwrap();
    let t_1 = tx("salary", "", TransactionType::Credit);
    let rules = [r_1, r_2];
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 0, "Unable to find the rule by name");
}

#[test]
fn memo_rule_match() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(0, "salary".to_string(), SearchIn::Name, &c_1, None).unwrap();
    let r_2 = Rule::new(1, "salary".to_string(), SearchIn::Memo, &c_1, None).unwrap();
    let t_1 = tx("", "salary", TransactionType::Credit);
    let rules = [r_1, r_2];
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 1, "Unable to find the rule by memo");
}

#[test]
fn both_rule_match() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(0, "salary".to_string(), SearchIn::Name, &c_1, None).unwrap();
    let r_2 = Rule::new(1, "salary".to_string(), SearchIn::Both, &c_1, None).unwrap();
    let t_1 = tx("", "salary", TransactionType::Credit);
    let rules = [r_1, r_2];
    let result = find_rule(&t_1, &rules);
    assert_eq!(
        result.unwrap().id,
        1,
        "Unable to find the rule with both search"
    );
}

#[test]
fn uppercase_rule_match() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(0, "CarreFour".to_string(), SearchIn::Name, &c_1, None).unwrap();
    let r_2 = Rule::new(1, "salary".to_string(), SearchIn::Memo, &c_1, None).unwrap();
    let t_1 = tx("CARREFOUR", "", TransactionType::Credit);
    let rules = [r_1, r_2];
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 0, "Unable to find rule with uppercase");
}

#[test]
fn longer_rule_win() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(0, "CARREFOUR".to_string(), SearchIn::Both, &c_1, None).unwrap();
    let r_2 = Rule::new(
        1,
        "CARREFOUR ENERGIE".to_string(),
        SearchIn::Both,
        &c_1,
        None,
    )
    .unwrap();
    let t_1 = tx("CARREFOUR ENERGIE", "", TransactionType::Credit);
    let mut rules = [r_1, r_2];
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 1, "Unable to return the longest rule");
    rules.reverse();
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 1, "Unable to return the longest rule");
}

#[test]
fn smallest_id_rule_win() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(1, "carre".to_string(), SearchIn::Both, &c_1, None).unwrap();
    let r_2 = Rule::new(0, "efour".to_string(), SearchIn::Both, &c_1, None).unwrap();
    let t_1 = tx("CARREFOUR", "", TransactionType::Credit);
    let rules = [r_1, r_2];
    let result = find_rule(&t_1, &rules);
    assert_eq!(result.unwrap().id, 0, "Unable to return the smallest id");
}

#[test]
fn transaction_type_rule() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(
        0,
        "carrefour".to_string(),
        SearchIn::Both,
        &c_1,
        Some(TransactionType::Debit),
    )
    .unwrap();
    let r_2 = Rule::new(0, "carrefour".to_string(), SearchIn::Both, &c_1, None).unwrap();
    let t_1 = tx("CARREFOUR", "", TransactionType::Credit);
    let t_2 = tx("CARREFOUR", "", TransactionType::Debit);
    let rules = [r_1];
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
    let rules = [r_2];
    let result = find_rule(&t_1, &rules);
    assert!(result.is_some(), "Unable to find rule with no direction");
    let result = find_rule(&t_2, &rules);
    assert!(result.is_some(), "Unable to find rule wit no direction");
}

#[test]
fn name_less_transaction_rule() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(1, "carrefour".to_string(), SearchIn::Both, &c_1, None).unwrap();
    let t_1 = tx_nameless(TransactionType::Debit);
    let rules = [r_1];
    let result = find_rule(&t_1, &rules);
    assert!(result.is_none(), "Rule found even with no name/memo");
}

#[test]
fn rule_does_not_allow_empty_motif() {
    let c_1 = Category {
        id: 0,
        budget_group: BudgetGroup::Salary,
        name: "Salary".to_string(),
        behavior: Behavior::Punctual,
    };
    let r_1 = Rule::new(1, " ".to_string(), SearchIn::Both, &c_1, None);
    assert!(r_1.is_err(), "Rule created even with no motif");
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
