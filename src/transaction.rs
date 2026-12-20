use chrono::NaiveDate;
use std::fmt;

use crate::{amount::Amount, category::Category};

#[derive(Debug, PartialEq, Eq)]
pub struct Fitid(String);

impl Fitid {
    pub fn new(id: String) -> Result<Fitid, String> {
        if id.is_empty() {
            return Err("Cannot accept empty string for FITid".to_string());
        }
        Ok(Fitid(id))
    }
}

impl fmt::Display for Fitid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Fitid {
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Debug, PartialEq)]
pub struct Transaction {
    pub transaction_type: TransactionType,
    pub date: NaiveDate,
    pub amount: Amount,
    pub fitid: Fitid,
    pub check_num: Option<String>,
    pub name: Option<String>,
    pub memo: Option<String>,
}

pub struct SortedTransaction {
    pub transaction: Transaction,
    pub category: Option<i64>,
    pub classified_by: Option<ClassifiedBy>,
}

impl fmt::Display for Transaction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.name {
            Some(value) => write!(
                f,
                "Transaction {} from {} for amount {} at {}",
                self.fitid, value, self.amount, self.date
            ),
            None => write!(
                f,
                "Transaction {} for amount {} at {}",
                self.fitid, self.amount, self.date
            ),
        }
    }
}

pub fn display_transaction(transactions: &Vec<SortedTransaction>, categories: &[Category]) {
    let max_t_name_length = transactions
        .iter()
        .map(|data| {
            data.transaction
                .name
                .as_deref()
                .unwrap_or("No name")
                .chars()
                .count()
        })
        .max()
        .unwrap_or(10);
    let max_id_length = transactions
        .iter()
        .map(|data| data.transaction.fitid.as_str().chars().count())
        .max()
        .unwrap_or(10);
    let max_type_length = 10;
    let max_amount_length = transactions
        .iter()
        .map(|data| data.transaction.amount.to_string().chars().count())
        .max()
        .unwrap_or(10);
    let max_date_length = 10;
    let max_cat_length = categories
        .iter()
        .map(|c| c.name.chars().count())
        .max()
        .unwrap_or(10);
    let max_classed_by = "Classed by".chars().count();
    println!(
        "| {:<max_id_length$} | {:<max_type_length$} | {:<max_t_name_length$} | {:<max_amount_length$} | {:<max_date_length$} | {:<max_cat_length$} | {:<max_classed_by$} |",
        "FITID", "Type", "Name", "Amount", "Date", "Category", "Classed by"
    );
    for s in transactions {
        let classed = s.classified_by.map_or("Not", |f| f.as_str());

        let cat = match s.category {
            Some(c) => categories
                .iter()
                .find(|r| r.id == c)
                .map(|c| c.name.as_str())
                .unwrap_or("Unknown"),
            None => "None",
        };
        println!(
            "| {:<max_id_length$} | {:<max_type_length$} | {:<max_t_name_length$} | {:>max_amount_length$} | {:<max_date_length$} | {:<max_cat_length$} | {:<max_classed_by$} |",
            s.transaction.fitid.as_str(),
            s.transaction.transaction_type.as_str(),
            s.transaction.name.as_deref().unwrap_or(""),
            s.transaction.amount.to_string(),
            s.transaction.date.format("%Y-%m-%d").to_string(),
            cat,
            classed
        )
    }
}

pub fn display_unsorted_transaction(t: &[Transaction]) {
    let max_t_name_length = t
        .iter()
        .map(|t| t.name.as_deref().unwrap_or("No name").chars().count())
        .max()
        .unwrap_or(10)
        .max("Name".chars().count());
    let max_id_length = t
        .iter()
        .map(|data| data.fitid.as_str().chars().count())
        .max()
        .unwrap_or(10);
    let max_type_length = 10;
    let max_amount_length = t
        .iter()
        .map(|data| data.amount.to_string().chars().count())
        .max()
        .unwrap_or(10);
    let max_date_length = 10;
    println!(
        "| {:<max_id_length$} | {:<max_type_length$} | {:<max_t_name_length$} | {:<max_amount_length$} | {:<max_date_length$} |",
        "FITID", "Type", "Name", "Amount", "Date"
    );
    for s in t {
        println!(
            "| {:<max_id_length$} | {:<max_type_length$} | {:<max_t_name_length$} | {:>max_amount_length$} | {:<max_date_length$} |",
            s.fitid.as_str(),
            s.transaction_type.as_str(),
            s.name.as_deref().unwrap_or(""),
            s.amount.to_string(),
            s.date.format("%Y-%m-%d").to_string(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum TransactionType {
    Debit,
    Credit,
}

impl std::str::FromStr for TransactionType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "DEBIT" => Ok(TransactionType::Debit),
            "CREDIT" => Ok(TransactionType::Credit),
            other => Err(format!("Unknown transaction type : {}", other)),
        }
    }
}

impl TransactionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TransactionType::Credit => "CREDIT",
            TransactionType::Debit => "DEBIT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassifiedBy {
    Rule,
    Manual,
}

impl ClassifiedBy {
    pub fn as_str(&self) -> &'static str {
        match self {
            ClassifiedBy::Rule => "rule",
            ClassifiedBy::Manual => "manual",
        }
    }
}

impl std::str::FromStr for ClassifiedBy {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "rule" => Ok(ClassifiedBy::Rule),
            "manual" => Ok(ClassifiedBy::Manual),
            other => Err(format!("Unknown classification type : {}", other)),
        }
    }
}
