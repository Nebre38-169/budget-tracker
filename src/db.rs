use crate::{
    amount::Amount,
    transaction::{Fitid, Transaction as BankTransaction, TransactionType},
};
use chrono::NaiveDate;
use rusqlite::{Connection, named_params};
use std::{path::Path, str::FromStr};

pub fn open(path: &Path) -> Result<Connection, String> {
    let db = Connection::open(path)
        .map_err(|err| format!("Error while opening database {} : {}", path.display(), err))?;
    init_schema(&db)?;
    Ok(db)
}

pub fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS transactions(
        id INTEGER PRIMARY KEY,
        fitid TEXT NOT NULL UNIQUE,
        type TEXT NOT NULL,
        amount INTEGER NOT NULL, 
        date TEXT NOT NULL, 
        check_num TEXT, 
        name TEXT, 
        memo TEXT) STRICT;",
    )
    .map_err(|err| format!("Error while creating transaction table {}", err))?;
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
        .map(|r| {
            Ok(BankTransaction {
                transaction_type: TransactionType::from_str(r.t_type.as_str())?,
                amount: Amount::from_cents(r.amount),
                fitid: Fitid::new(r.fitid)?,
                date: r.date,
                check_num: r.check_num,
                name: r.name,
                memo: r.memo,
            })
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

#[cfg(test)]
mod tests;
