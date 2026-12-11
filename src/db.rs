use crate::transaction::Transaction as BankTransaction;
use rusqlite::{Connection, named_params};
use std::path::Path;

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

#[cfg(test)]
mod tests;
