use chrono::NaiveDate;
use std::fmt;

use crate::amount::Amount;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
