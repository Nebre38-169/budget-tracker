use crate::{
    amount::Amount,
    category::{NewRule, Rule, SearchIn},
    transaction::{Fitid, Transaction as BankTransaction, TransactionType},
};
use chrono::NaiveDate;
use rusqlite::{Connection, named_params};
use std::{path::Path, str::FromStr};

const MIGRATIONS: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS transactions(
        id INTEGER PRIMARY KEY,
        fitid TEXT NOT NULL UNIQUE,
        type TEXT NOT NULL,
        amount INTEGER NOT NULL, 
        date TEXT NOT NULL, 
        check_num TEXT, 
        name TEXT, 
        memo TEXT) STRICT",
    "CREATE TABLE categories(
        id INTEGER PRIMARY KEY,
        budget_group TEXT NOT NULL,
        name TEXT NOT NULL UNIQUE,
        behavior TEXT NOT NULL) STRICT;
        CREATE TABLE rules(
        id INTEGER PRIMARY KEY,
        motif TEXT NOT NULL,
        places TEXT NOT NULL CHECK (places IN ('Name','Memo','Both')),
        direction TEXT CHECK (direction IN ('DEBIT','CREDIT')),
        category INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
        UNIQUE(motif,places,direction)) STRICT;
        ALTER TABLE transactions ADD COLUMN category INTEGER REFERENCES categories(id);
        ALTER TABLE transactions ADD COLUMN classified_by TEXT CHECK (classified_by IN ('rule','manual'));",
    "INSERT INTO categories (budget_group, name, behavior) VALUES
        ('FixedCharge', 'Loyer', 'Punctual'),
        ('FixedCharge', 'Électricité', 'Punctual'),
        ('FixedCharge', 'Frais bancaires', 'Punctual'),
        ('FixedCharge', 'Assurance', 'Punctual'),
        ('FixedCharge', 'Internet', 'Punctual'),
        ('FixedCharge', 'Courses', 'Spread'),
        ('FixedCharge', 'Essence', 'Spread'),
        ('Salary', 'Salaire', 'Punctual'),
        ('Saving', 'Épargne', 'Punctual'),
        ('Extra', 'Extra', 'Spread')",
];

pub fn open(path: &Path) -> Result<Connection, String> {
    let mut db = Connection::open(path)
        .map_err(|err| format!("Error while opening database {} : {}", path.display(), err))?;
    db.execute("PRAGMA foreign_keys = ON", [])
        .map_err(|err| format!("Error while setting foreign_keys on : {}", err))?;
    migrate(&mut db)?;
    Ok(db)
}

fn migrate(conn: &mut Connection) -> Result<(), String> {
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|err| format!("Unable to request user_version : {}", err))?;

    for (index, m) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let tx = conn
            .transaction()
            .map_err(|err| format!("Unable to create transaction : {}", err))?;
        tx.execute_batch(&format!("{}; PRAGMA user_version = {}", m, index + 1))
            .map_err(|err| format!("Unable to execute migration {} : {} ", index + 1, err))?;
        tx.commit()
            .map_err(|err| format!("Failed during commit : {}", err))?;
    }
    Ok(())
}

pub fn insert_transaction(conn: &Connection, t: &BankTransaction) -> Result<bool, String> {
    let result = conn.execute(
        "INSERT OR IGNORE INTO transactions (fitid,type,amount,date,check_num,name,memo) 
    VALUES(:fitid,:type,:amount,:date,:check_num,:name,:memo)",
        named_params! {":fitid": t.fitid.as_str(), ":type": t.transaction_type.as_str(), ":amount": t.amount.cents(), ":date": t.date,":check_num": t.check_num, ":name": t.name,":memo": t.memo })
        .map_err(|err| format!("Error while inserting transaction {} : {}", t, err))?;
    Ok(result > 0)
}

pub fn import_transactions(
    conn: &mut Connection,
    transactions: &[BankTransaction],
) -> Result<(usize, usize), String> {
    let tx = conn
        .transaction()
        .map_err(|err| format!("Failed to create transaction : {}", err))?;
    let mut inserted = 0;
    let mut duplicate = 0;
    for t in transactions {
        let result = insert_transaction(&tx, t)?;
        if result {
            inserted += 1;
        } else {
            duplicate += 1;
        }
    }
    tx.commit()
        .map_err(|err| format!("Failed during commit : {}", err))?;

    Ok((inserted, duplicate))
}

pub fn list_transactions(conn: &Connection) -> Result<Vec<BankTransaction>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT fitid,type,amount,date,check_num,name,memo FROM transactions ORDER BY date,id",
        )
        .map_err(|err| format!("Error while preparing transactions: {}", err))?;
    let rows: Vec<RawTransaction> = stmt
        .query_map([], |row| {
            Ok(RawTransaction {
                fitid: row.get(0)?,
                t_type: row.get(1)?,
                amount: row.get(2)?,
                date: row.get(3)?,
                check_num: row.get(4)?,
                name: row.get(5)?,
                memo: row.get(6)?,
            })
        })
        .map_err(|err| format!("Error while querying transactions: {}", err))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("Error while reading transaction row: {}", err))?;
    rows.into_iter()
        .map(RawTransaction::into_bank_transaction)
        .collect()
}

pub fn list_unclassified_transactions(
    conn: &Connection,
) -> Result<Vec<(i64, BankTransaction)>, String> {
    let mut stmt = conn
        .prepare("SELECT id,fitid,type,amount,date,check_num,name,memo FROM transactions WHERE classified_by is NULL ORDER BY date,id ")
        .map_err(|err| {
            format!(
                "Error while preparing request for unclassified transactions : {}",
                err
            )
        })?;
    let rows: Vec<(i64, RawTransaction)> = stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                RawTransaction {
                    fitid: row.get(1)?,
                    t_type: row.get(2)?,
                    amount: row.get(3)?,
                    date: row.get(4)?,
                    check_num: row.get(5)?,
                    name: row.get(6)?,
                    memo: row.get(7)?,
                },
            ))
        })
        .map_err(|err| format!("Error while querying transaction: {}", err))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("Error while reading transaction row: {}", err))?;

    rows.into_iter()
        .map(|(id, raw)| Ok((id, raw.into_bank_transaction()?)))
        .collect()
}

pub fn insert_rule(conn: &Connection, r: NewRule) -> Result<Rule, String> {
    conn.execute("INSERT INTO rules (motif,places,direction,category) 
    VALUES(:motif,:places,:direction,:category)", named_params! {":motif" : r.motif(), ":places": r.search_in().as_str(), ":direction": r.direction().map(|s| s.as_str()), ":category": r.category() })
    .map_err(|err| format!("Error while inserting new rule : {}", err))?;
    let id = conn.last_insert_rowid();
    Ok(Rule::from_new_rule(r, id))
}

pub fn list_rules(conn: &Connection) -> Result<Vec<Rule>, String> {
    let mut stmt = conn
        .prepare("SELECT id,motif,places,direction,category FROM rules ORDER BY id")
        .map_err(|err| format!("Error while preparing rules: {}", err))?;
    let rows: Vec<RawRule> = stmt
        .query_map([], |row| {
            Ok(RawRule {
                id: row.get(0)?,
                motif: row.get(1)?,
                places: row.get(2)?,
                direction: row.get(3)?,
                category: row.get(4)?,
            })
        })
        .map_err(|err| format!("Error while query rules: {}", err))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("Error while reading rule : {}", err))?;
    rows.into_iter()
        .map(|r| {
            Ok(Rule::from_new_rule(
                NewRule::new(
                    r.motif.as_str(),
                    SearchIn::from_str(&r.places)?,
                    r.category,
                    r.direction
                        .map(|s| TransactionType::from_str(&s))
                        .transpose()?,
                )?,
                r.id,
            ))
        })
        .collect()
}

struct RawTransaction {
    fitid: String,
    t_type: String,
    amount: i64,
    date: NaiveDate,
    check_num: Option<String>,
    name: Option<String>,
    memo: Option<String>,
}

impl RawTransaction {
    fn into_bank_transaction(self) -> Result<BankTransaction, String> {
        Ok(BankTransaction {
            transaction_type: TransactionType::from_str(&self.t_type.as_str())?,
            date: self.date,
            amount: Amount::from_cents(self.amount),
            fitid: Fitid::new(self.fitid)?,
            check_num: self.check_num,
            name: self.name,
            memo: self.memo,
        })
    }
}

struct RawRule {
    id: i64,
    motif: String,
    places: String,
    direction: Option<String>,
    category: i64,
}

#[cfg(test)]
mod tests;
