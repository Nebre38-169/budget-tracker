use chrono::NaiveDate;
use std::path::{Path};
use std::str::FromStr;

use crate::amount::{Amount, convert_amount};
use crate::transaction::{Fitid, Transaction, TransactionType};

pub fn read_ofx(path: &Path) -> Result<String, String> {
    let raw_content = std::fs::read(path)
        .map_err(|err| format!("Error while reading {} : {}", path.display(), err))?;
    let (cow, _encoding, _has_error) = encoding_rs::WINDOWS_1252.decode(&raw_content);
    Ok(cow.into_owned())
}

pub fn split_transaction(content: String) -> Vec<String> {
    content
        .split("<STMTTRN>")
        .filter(|s| s.contains("<TRNTYPE>"))
        .map(|s| s.to_string())
        .collect()
}

pub fn read_transaction(content: String) -> Result<Transaction, String> {
    let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    Ok(Transaction {
        transaction_type: read_transaction_type(&lines)?,
        date: read_transaction_date(&lines)?,
        amount: read_transaction_amount(&lines)?,
        fitid: read_transaction_id(&lines)?,
        check_num: read_tag(&lines, "<CHECKNUM>"),
        name: read_tag(&lines, "<NAME>"),
        memo: read_tag(&lines, "<MEMO>"),
    })
}

fn read_tag(content: &[String], tag: &str) -> Option<String> {
    content.iter().find(|s| s.contains(tag)).and_then(|s| {
        s.split_once('>')
            .map(|(_, rest)| rest.split('<').next().unwrap_or("").trim().to_string())
    })
}

fn read_transaction_type(content: &[String]) -> Result<TransactionType, String> {
    match read_tag(content, "<TRNTYPE>") {
        Some(value) => TransactionType::from_str(&value),
        None => Err("Unable to find transaction type".to_string()),
    }
}

fn read_transaction_date(content: &[String]) -> Result<NaiveDate, String> {
    match read_tag(content, "<DTPOSTED>") {
        Some(value) => NaiveDate::parse_from_str(&value, "%Y%m%d")
            .map_err(|err| format!("Unable to convert date {} : {}", value, err)),
        None => Err("Unable to read transaction date".to_string()),
    }
}

fn read_transaction_amount(content: &[String]) -> Result<Amount, String> {
    match read_tag(content, "<TRNAMT>") {
        Some(value) => convert_amount(&value),
        None => Err("Unable to read amount".to_string()),
    }
}

fn read_transaction_id(content: &[String]) -> Result<Fitid, String> {
    match read_tag(content, "<FITID>") {
        Some(value) => Fitid::new(value),
        None => Err("Unable to read FITID".to_string()),
    }
}

#[cfg(test)]
mod tests;
