use chrono::NaiveDate;
use core::fmt;
use std::{path::PathBuf, str::FromStr};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() <= 1 {
        return Err("No argument was given".to_string());
    }

    let path = PathBuf::from(&args[1]);
    let content = read_ofx(&path)?;
    let raw_transaction: Vec<String> = split_transaction(content);
    println!("Found {} transaction(s)", raw_transaction.len());
    for s in raw_transaction {
        println!("{}", read_transaction(s)?);
    }
    Ok(())
}

fn read_ofx(path: &PathBuf) -> Result<String, String> {
    let raw_content = std::fs::read(path)
        .map_err(|err| format!("Error while reading {} : {}", path.display(), err))?;
    let (cow, _encoding, _has_error) = encoding_rs::WINDOWS_1252.decode(&raw_content);
    Ok(cow.into_owned())
}

fn split_transaction(content: String) -> Vec<String> {
    content
        .split("<STMTTRN>")
        .filter(|s| s.contains("<TRNTYPE>"))
        .map(|s| s.to_string())
        .collect()
}

fn read_transaction(content: String) -> Result<Transaction, String> {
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
        Some(value) => Ok(Fitid(value)),
        None => Err("Unable to read FITID".to_string()),
    }
}

fn convert_amount(value: &str) -> Result<Amount, String> {
    let value = value.strip_prefix("+").unwrap_or(value);
    let (sign, value) = match value.strip_prefix("-") {
        Some(x) => (true, x),
        None => (false, value),
    };
    let (euros_txt, cents_txt) = match value.split_once(".") {
        Some(x) => (x.0, x.1),
        None => (value, ""),
    };
    let euros = parse_digits(euros_txt)?;
    let cents = match cents_txt.len() {
        0 => 0,
        1 => parse_digits(cents_txt)? * 10,
        2 => parse_digits(cents_txt)?,
        _ => return Err(format!("Too much decimal in {}", value)),
    };
    let amount = euros * 100 + cents;
    if sign {
        Ok(Amount(-amount))
    } else {
        Ok(Amount(amount))
    }
}

fn parse_digits(txt: &str) -> Result<i64, String> {
    match txt.chars().all(|c| c.is_ascii_digit()) {
        true => i64::from_str(txt).map_err(|err| format!("Unable to convert {} : {}", txt, err)),
        false => {
            return Err(format!(
                "Unable to convert {} : does not contain only numerical",
                txt
            ));
        }
    }
}

#[derive(Debug)]
struct Fitid(String);

impl fmt::Display for Fitid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug)]
struct Amount(i64);

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cents = self.0.abs() % 100;
        let integer = self.0.abs() / 100;
        if self.0 > 0 {
            write!(f, "{},{:02}€", integer, cents)
        } else {
            write!(f, "-{},{:02}€", integer, cents)
        }
    }
}

struct Transaction {
    transaction_type: TransactionType,
    date: NaiveDate,
    amount: Amount,
    fitid: Fitid,
    check_num: Option<String>,
    name: Option<String>,
    memo: Option<String>,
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

enum TransactionType {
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

#[cfg(test)]
mod tests;
