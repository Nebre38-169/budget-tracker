use crate::{
    amount::Amount,
    category::{Behavior, BudgetGroup, Category, NewRule, Rule, SearchIn, find_rule},
    period::{PeriodSummary, compute_periods, summarize_periods},
    transaction::{
        ClassifiedBy, Fitid, SortedTransaction, Transaction as BankTransaction, TransactionType,
    },
};
use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, named_params};
use std::{path::Path, str::FromStr};

pub const DB_PATH: &str = "database.db";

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
        ('FixedCharge', 'Electricite', 'Punctual'),
        ('FixedCharge', 'Frais bancaires', 'Punctual'),
        ('FixedCharge', 'Assurance', 'Punctual'),
        ('FixedCharge', 'Internet', 'Punctual'),
        ('FixedCharge', 'Courses', 'Spread'),
        ('FixedCharge', 'Essence', 'Spread'),
        ('Salary', 'Salaire', 'Punctual'),
        ('Saving', 'Épargne', 'Punctual'),
        ('Extra', 'Extra', 'Spread')",
    "CREATE UNIQUE INDEX rules_unique ON rules(motif,places,IFNULL(direction,''))"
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

pub fn list_full_transactions(conn: &Connection) -> Result<Vec<SortedTransaction>, String> {
    let mut stmt = conn.prepare(
        "SELECT fitid,type,amount,date,check_num,name,memo,category,classified_by FROM transactions ORDER BY date,id"
    ).map_err(|err| format!("Error while preparing transaction: {}", err))?;
    let rows: Vec<(RawTransaction, Option<i64>, Option<String>)> = stmt
        .query_map([], |row| {
            Ok((
                RawTransaction {
                    fitid: row.get(0)?,
                    t_type: row.get(1)?,
                    amount: row.get(2)?,
                    date: row.get(3)?,
                    check_num: row.get(4)?,
                    name: row.get(5)?,
                    memo: row.get(6)?,
                },
                row.get(7)?,
                row.get(8)?,
            ))
        })
        .map_err(|err| format!("Error while querying transactions: {}", err))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("Error while reading transaction row: {}", err))?;
    rows.into_iter()
        .map(|data| {
            let classified_by = data.2.map(|s| ClassifiedBy::from_str(&s)).transpose()?;
            Ok(SortedTransaction {
                transaction: data.0.into_bank_transaction()?,
                category: data.1,
                classified_by,
            })
        })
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

pub fn get_transaction_by_fitid(conn: &Connection, fitid: &str) -> Result<BankTransaction, String> {
    let raw = conn
        .query_row(
            "SELECT fitid,type,amount,date,check_num,name,memo FROM transactions WHERE fitid=:fitid", 
            named_params! {":fitid": fitid}, 
            |row| Ok(RawTransaction{
                fitid: row.get(0)?,
                t_type: row.get(1)?,
                    amount: row.get(2)?,
                    date: row.get(3)?,
                    check_num: row.get(4)?,
                    name: row.get(5)?,
                    memo: row.get(6)?,
            }))
        .optional()
        .map_err(|err| format!("Error while requesting transaction {} : {}",fitid,err))?;
    raw.map(RawTransaction::into_bank_transaction)
        .transpose()?
        .ok_or_else(|| format!("Transaction {} not found", fitid))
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
    rows.into_iter().map(|r| r.into_rule()).collect()
}

pub fn get_rule_by_id(conn: &Connection, rule_id: i64) -> Result<Rule, String> {
    let rows: Option<RawRule> = conn
        .query_one(
            "SELECT id,motif,places,direction,category FROM rules WHERE id=:id",
            named_params! {":id": rule_id},
            |row| {
                Ok(RawRule {
                    id: row.get(0)?,
                    motif: row.get(1)?,
                    places: row.get(2)?,
                    direction: row.get(3)?,
                    category: row.get(4)?,
                })
            },
        )
        .optional()
        .map_err(|err| format!("Error while requesting single rule {} : {}", rule_id, err))?;
    let r = rows.ok_or_else(|| format!("Rule {} not found", rule_id))?;
    r.into_rule()
}

fn classify_unclassified(conn: &Connection) -> Result<usize, String> {
    let rules = list_rules(conn)?;
    let unclassified = list_unclassified_transactions(conn)?;
    let mut classed = 0;
    for (id, t) in unclassified {
        if let Some(r) = find_rule(&t, &rules) {
            let result = classify_by_rule(conn, id, r.category_id)?;
            if result {
                classed += 1;
            }
        }
    }
    Ok(classed)
}

pub fn apply_rules(conn: &mut Connection) -> Result<usize, String> {
    let tx = conn
        .transaction()
        .map_err(|err| format!("Failed to create transaction : {}", err))?;
    let classed = classify_unclassified(&tx)?;
    tx.commit()
        .map_err(|err| format!("Failed during commit: {}", err))?;
    Ok(classed)
}

pub fn remove_rule(conn: &mut Connection, rule_id: i64) -> Result<(usize, usize), String> {
    let r = get_rule_by_id(conn, rule_id)?;
    let t = conn
        .transaction()
        .map_err(|err| format!("Error while creating transaction : {}", err))?;
    t.execute("DELETE FROM rules WHERE id=:id", named_params! {":id":r.id})
        .map_err(|err| format!("Error while deleting rule {} : {}", r.id, err))?;
    let declassify = t.execute("UPDATE transactions SET category=NULL, classified_by=NULL WHERE category=:category AND classified_by=:classified_by",
named_params! {":category":r.category_id, ":classified_by": ClassifiedBy::Rule.as_str()}).map_err(|err| format!("Error while updating transactions : {}", err))?;
    let classify = classify_unclassified(&t)?;
    t.commit()
        .map_err(|err| format!("Error while committing remove rule : {}", err))?;
    Ok((declassify, classify))
}

fn classify_by_rule(conn: &Connection, id: i64, category: i64) -> Result<bool, String> {
    let result = conn.execute(
        "UPDATE  transactions SET category = :category_id, classified_by = :classified_by WHERE id=:id AND classified_by is NULL",
        named_params! {":category_id": category, ":classified_by": ClassifiedBy::Rule.as_str(), ":id":id})
        .map_err(|err| format!("Error during update of transaction {} : {}", id, err))?;
    Ok(result > 0)
}

pub fn classify_by_hand(conn: &Connection, fitid: &str, category: i64) -> Result<bool, String> {
    let result = conn.execute(
        "UPDATE transactions SET category = :category_id, classified_by = :classified_by WHERE fitid = :fitid", 
        named_params! { ":category_id": category, ":classified_by": ClassifiedBy::Manual.as_str(), ":fitid": fitid})
        .map_err(|err| format!("Error during update of transaction {} : {}", fitid, err))?;
    Ok(result > 0)
}

pub fn get_category_id(conn: &Connection, category_name: &str) -> Result<i64, String> {
    let cat_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM categories WHERE name=:name ",
            named_params! {":name": category_name},
            |row| row.get(0),
        )
        .optional()
        .map_err(|err| {
            format!(
                "Error while requesting category name {} : {}",
                category_name, err
            )
        })?;
    cat_id.ok_or_else(|| format!("No category with name {}", category_name))
}

pub fn get_category(conn: &Connection, category_name: &str) -> Result<Category, String> {
    let raw_cat: Option<(i64, String, String, String)> = conn
        .query_row(
            "SELECT id,budget_group,name,behavior FROM categories WHERE name=:name ",
            named_params! {":name": category_name},
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()
        .map_err(|err| {
            format!(
                "Error while requesting category name {} : {}",
                category_name, err
            )
        })?;
    raw_cat
        .map(|c| -> Result<Category, String> {
            Ok(Category {
                id: c.0,
                budget_group: BudgetGroup::from_str(&c.1)?,
                name: c.2,
                behavior: Behavior::from_str(&c.3)?,
            })
        })
        .transpose()?
        .ok_or_else(|| format!("No category with name {}", category_name))
}

pub fn count_transaction_by_category(
    conn: &Connection,
    category_name: &str,
) -> Result<usize, String> {
    let cat_id = get_category_id(conn, category_name)?;
    let count: i64 = conn
        .query_one(
            "SELECT COUNT(id) FROM transactions WHERE category=:id",
            named_params! {":id": cat_id},
            |row| row.get(0),
        )
        .map_err(|err| {
            format!(
                "Error while counting transactions of category {} : {}",
                category_name, err
            )
        })?;
    usize::try_from(count).map_err(|err| {
        format!(
            "Error while converting transaction count for category {} : {}",
            category_name, err
        )
    })
}

pub fn list_categories(conn: &Connection) -> Result<Vec<Category>, String> {
    let mut stmt = conn
        .prepare("SELECT id,budget_group,name,behavior FROM categories ORDER BY id")
        .map_err(|err| format!("Error while preparing request for categories : {}", err))?;
    let rows: Vec<(i64, String, String, String)> = stmt
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .map_err(|err| format!("Error while requesting categories {}", err))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("Error while reading categories : {}", err))?;
    rows.into_iter()
        .map(|r| {
            Ok(Category {
                id: r.0,
                budget_group: BudgetGroup::from_str(&r.1)?,
                name: r.2,
                behavior: Behavior::from_str(&r.3)?,
            })
        })
        .collect::<Result<Vec<_>, String>>()
}

pub fn remove_category(
    conn: &mut Connection,
    category_name: &str,
) -> Result<(usize, usize), String> {
    let tx = conn
        .transaction()
        .map_err(|err| format!("Error while creating transaction {}", err))?;
    let cat_id = get_category_id(&tx, category_name)?;
    let declassified = tx
        .execute(
            "UPDATE transactions SET category=NULL, classified_by=NULL WHERE category=:id",
            named_params! {":id":cat_id},
        )
        .map_err(|err| format!("Error while updating transactions : {}", err))?;
    tx.execute(
        "DELETE FROM categories WHERE id=:id",
        named_params! {":id": cat_id},
    )
    .map_err(|err| format!("Error while deleting category : {}", err))?;
    let classified = classify_unclassified(&tx)?;
    tx.commit()
        .map_err(|err| format!("Error while committing category remove : {}", err))?;
    Ok((declassified, classified))
}

pub fn insert_category(
    conn: &Connection,
    name: &str,
    budget_group: BudgetGroup,
    behavior: Behavior,
) -> Result<Category, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(format!("A category can not have an empty name"));
    }
    conn.execute("INSERT INTO categories (budget_group,name,behavior) VALUES (:budget_group,:name,:behavior)",
    named_params! {":budget_group": budget_group.as_str(), ":name":name,":behavior": behavior.as_str()})
    .map_err(|err| format!("Error while inserting new category : {}", err))?;
    let id = conn.last_insert_rowid();
    Ok(Category {
        id,
        budget_group,
        name: name.to_string(),
        behavior,
    })
}

pub fn list_salary_dates(conn: &Connection) -> Result<Vec<NaiveDate>, String> {
    let mut stmt = conn.prepare("SELECT transactions.date FROM transactions JOIN categories ON transactions.category = categories.id WHERE categories.budget_group = :budget_group").map_err(|err| format!("Error while preparing statement : {}",err))?;
    let rows: Vec<NaiveDate> = stmt
        .query_map(
            named_params! { ":budget_group": BudgetGroup::Salary.as_str()},
            |rows| rows.get(0),
        )
        .map_err(|err| format!("Error while requesting salary dates {}", err))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("Error while reading salary dates : {}", err))?;
    Ok(rows)
}

pub fn load_period_summaries(conn: &Connection) -> Result<Vec<PeriodSummary>, String> {
    let salary_dates = list_salary_dates(conn)?;
    if salary_dates.is_empty() {
        println!("No salary dates found. Declare a rule to sort salary.");
        return Ok(Vec::new());
    }
    let periods = compute_periods(&salary_dates);
    let transactions = list_full_transactions(conn)?;
    let categories = list_categories(conn)?;
    let short_transactions: Vec<(NaiveDate, i64, Option<BudgetGroup>)> = transactions
        .iter()
        .map(|t| {
            (
                t.transaction.date,
                t.transaction.amount.cents(),
                t.category
                    .and_then(|id| categories.iter().find(|a| a.id == id))
                    .map(|a| a.budget_group),
            )
        })
        .collect();
    Ok(summarize_periods(periods, &short_transactions))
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
            transaction_type: TransactionType::from_str(self.t_type.as_str())?,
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

impl RawRule {
    fn into_rule(self) -> Result<Rule, String> {
        Ok(Rule::new(
            self.id,
            self.motif,
            SearchIn::from_str(self.places.as_str())?,
            self.direction
                .map(|d| TransactionType::from_str(d.as_str()))
                .transpose()?,
            self.category,
        ))
    }
}

#[cfg(test)]
mod tests;
