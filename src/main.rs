use clap::{Args, Parser, Subcommand};
use std::path::{Path, PathBuf};

use crate::category::{NewRule, SearchIn, display_categories, display_rules};
use crate::db::{
    apply_rules, get_category_id, import_transactions, insert_rule, list_categories,
    list_full_transactions, list_rules, open,
};
use crate::ofx::{read_ofx, read_transaction, split_transaction};
use crate::transaction::{TransactionType, display_transaction};

mod amount;
mod category;
mod db;
mod ofx;
mod transaction;

const DB_PATH: &str = "database.db";

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Command::Import(args) => {
            let mut conn = open(Path::new(DB_PATH))?;
            let content = read_ofx(&args.file)?;
            let transactions: Vec<transaction::Transaction> = split_transaction(content)
                .iter()
                .map(|t| read_transaction(t))
                .collect::<Result<Vec<transaction::Transaction>, String>>()?;
            let (success, failed) = import_transactions(&mut conn, &transactions)?;
            println!(
                "Imported transaction from {} : {} inserted, {} duplicates",
                args.file.display(),
                success,
                failed
            );
            let sorted = apply_rules(&mut conn)?;
            println!("Sorted transactions, {} were sorted", sorted);
            Ok(())
        }
        Command::List { action } => match action {
            ListAction::Transactions => {
                let conn = open(Path::new(DB_PATH))?;
                let reads = list_full_transactions(&conn)?;
                let categories = list_categories(&conn)?;
                println!("Transaction in database :");
                if reads.is_empty() {
                    println!("No transaction was in database");
                    return Ok(());
                }
                display_transaction(&reads, &categories);
                Ok(())
            }
            ListAction::Categories => {
                let conn = open(Path::new(DB_PATH))?;
                let categories = list_categories(&conn)?;
                if categories.is_empty() {
                    println!("No categories defined in base");
                    return Ok(());
                }
                display_categories(&categories);
                Ok(())
            }
            ListAction::Rules => {
                let conn = open(Path::new(DB_PATH))?;
                let rules = list_rules(&conn)?;
                let categories = list_categories(&conn)?;
                if rules.is_empty() {
                    println!("No rules defined in base");
                    return Ok(());
                }
                display_rules(&rules, &categories);
                Ok(())
            }
        },
        Command::Rules { action } => match action {
            RuleAction::Add {
                motif,
                search_in,
                category,
                direction,
            } => {
                let mut conn = open(Path::new(DB_PATH))?;
                let cat_id = get_category_id(&conn, category.trim())?;
                insert_rule(&conn, NewRule::new(&motif, search_in, cat_id, direction)?)?;
                let sorted = apply_rules(&mut conn)?;
                println!(
                    "Added rule '{}' and applied it. {} transaction(s) were sorted",
                    motif, sorted
                );
                Ok(())
            }
        },
    }
}

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    ///Import transaction from file
    Import(ImportArgs),
    ///List data in base
    List {
        #[command(subcommand)]
        action: ListAction,
    },
    ///List, Add and remove rules
    Rules {
        #[command(subcommand)]
        action: RuleAction,
    },
}

#[derive(Args)]
struct ImportArgs {
    ///Path to ofx file to import
    file: PathBuf,
}

#[derive(Subcommand)]
enum RuleAction {
    ///Add rules
    Add {
        ///Keyword to look for in transaction
        motif: String,
        ///Search keyword in transaction's name, memo or both
        search_in: SearchIn,
        ///Category to sort transaction in if rule match
        category: String,
        ///Transaction type (credit or debit)
        #[arg(long)]
        direction: Option<TransactionType>,
    },
}

#[derive(Subcommand)]
enum ListAction {
    ///List transactions
    Transactions,
    ///List categories
    Categories,
    ///List rules
    Rules,
}
