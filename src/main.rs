use chrono::NaiveDate;
use clap::{Args, Parser, Subcommand, ValueEnum};
use dialoguer::{Confirm, Input, Select};
use std::path::{Path, PathBuf};

use crate::category::{
    Behavior, BudgetGroup, NewRule, SearchIn, display_categories, display_rules,
};
use crate::db::{
    apply_rules, classify_by_hand, count_transaction_by_category, get_category, get_category_id,
    get_rule_by_id, get_transaction_by_fitid, import_transactions, insert_category, insert_rule,
    list_categories, list_full_transactions, list_rules, list_salary_dates,
    list_unclassified_transactions, open, remove_category, remove_rule,
};
use crate::ofx::{read_ofx, read_transaction, split_transaction};
use crate::period::{compute_periods, display_summary, summarize_periods};
use crate::transaction::{TransactionType, display_transaction, display_unsorted_transaction};

mod amount;
mod category;
mod db;
mod ofx;
mod period;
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
            ListAction::Transactions(args) => {
                let conn = open(Path::new(DB_PATH))?;
                if args.unclassified {
                    let reads = list_unclassified_transactions(&conn)?;
                    let reads: Vec<_> = reads.into_iter().map(|t| t.1).collect();
                    display_unsorted_transaction(&reads);
                    return Ok(());
                }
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
            ListAction::Periods => {
                let conn = open(Path::new(DB_PATH))?;
                let salary_dates = list_salary_dates(&conn)?;
                if salary_dates.is_empty() {
                    println!("No salary dates found. Declare a rule to sort salary.");
                    return Ok(());
                }
                let periods = compute_periods(&salary_dates);
                let transactions = list_full_transactions(&conn)?;
                let categories = list_categories(&conn)?;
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
                let summary = summarize_periods(periods, &short_transactions);
                display_summary(&summary);
                Ok(())
            }
        },
        Command::Categories { action } => match action {
            CategoryAction::Add {
                name,
                group,
                behavior,
            } => {
                let conn = open(Path::new(DB_PATH))?;
                let cat = insert_category(&conn, &name, group, behavior)?;
                println!("Added category : {}.", cat.name);
                Ok(())
            }
            CategoryAction::Remove { name } => {
                let mut conn = open(Path::new(DB_PATH))?;
                let cat = get_category(&conn, &name)?;
                let affected_transaction = count_transaction_by_category(&conn, &name)?;
                if !Confirm::new()
                    .with_prompt(format!(
                        "Are you sure you want to delete category {} ? It will affect {} transactions",
                        cat.name,
                        affected_transaction
                    ))
                    .default(false)
                    .interact()
                    .map_err(|err| err.to_string())?
                {
                    println!("Category was not deleted");
                    return Ok(());
                }
                let (declassified, reclassified) = remove_category(&mut conn, &cat.name)?;
                println!(
                    "Category was deleted. {} transactions were declassified, {} transactions were reclassified, leaving {} unclassified",
                    declassified,
                    reclassified,
                    declassified.saturating_sub(reclassified)
                );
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
            RuleAction::Remove { id } => {
                let mut conn = open(Path::new(DB_PATH))?;
                let rule = get_rule_by_id(&conn, id)?;
                let categories = list_categories(&conn)?;
                let cat_names = categories
                    .iter()
                    .find(|c| c.id == rule.category_id)
                    .map(|c| c.name.as_str())
                    .unwrap_or("Unknown");
                if !Confirm::new()
                    .with_prompt(format!(
                        "Are you sure you want to delete rule {} for category {}",
                        rule, cat_names
                    ))
                    .default(false)
                    .interact()
                    .map_err(|err| err.to_string())?
                {
                    println!("No rule was deleted.");
                    return Ok(());
                }
                let (declassified, reclassified) = remove_rule(&mut conn, id)?;
                println!(
                    "Rule was deleted. {} transactions were declassified, {} transactions were reclassified, leaving {} unclassified",
                    declassified,
                    reclassified,
                    declassified.saturating_sub(reclassified)
                );
                Ok(())
            }
        },
        Command::Classify(args) => {
            let mut conn = open(Path::new(DB_PATH))?;
            let cat_id = get_category_id(&conn, args.category.trim())?;
            if !classify_by_hand(&conn, &args.fitid, cat_id)? {
                println!("Was not able to find transaction {}", args.fitid);
                return Ok(());
            }
            if !Confirm::new()
                .with_prompt("Do you want to add new rule based on this ?")
                .default(true)
                .interact()
                .map_err(|err| err.to_string())?
            {
                println!("No rule was created. Done.");
                return Ok(());
            }
            let t = get_transaction_by_fitid(&conn, &args.fitid)?;
            let motif_proposal: String = t.name.or(t.memo).unwrap_or_default();
            let motif: String = Input::new()
                .with_prompt("Motif to find :")
                .with_initial_text(motif_proposal)
                .interact_text()
                .map_err(|err| err.to_string())?;
            let searches = SearchIn::value_variants();
            let libelees: Vec<&str> = searches.iter().map(|g| g.as_str()).collect();
            let i = Select::new()
                .with_prompt("Look for motif in ")
                .items(&libelees)
                .default(2)
                .interact()
                .map_err(|err| err.to_string())?;
            let types_options = [
                Some(TransactionType::Credit),
                Some(TransactionType::Debit),
                None,
            ];
            let libelees = ["CREDIT", "DEBIT", "Both"];
            let j = Select::new()
                .with_prompt("Transaction type ?")
                .items(&libelees)
                .default(2)
                .interact()
                .map_err(|err| err.to_string())?;
            let nr = NewRule::new(&motif, searches[i], cat_id, types_options[j])?;
            if !Confirm::new()
                .with_prompt(format!("Are you sure you want to add new rule : {}", nr))
                .default(true)
                .interact()
                .map_err(|err| err.to_string())?
            {
                println!("Rule not inserted. Done");
                return Ok(());
            }
            insert_rule(&conn, nr)?;
            let sorted = apply_rules(&mut conn)?;
            println!("New rule created. {} transactions sorted", sorted);
            Ok(())
        }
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
    ///Add and remove rules
    Rules {
        #[command(subcommand)]
        action: RuleAction,
    },
    ///Add and remove categories
    Categories {
        #[command(subcommand)]
        action: CategoryAction,
    },
    ///Class transaction manually
    Classify(ClassifyArgs),
}

#[derive(Args)]
struct ImportArgs {
    ///Path to ofx file to import
    file: PathBuf,
}

#[derive(Subcommand)]
enum CategoryAction {
    ///Add category
    Add {
        ///Name of the category
        name: String,
        ///Budget group for the category
        group: BudgetGroup,
        ///Behavior for the category
        behavior: Behavior,
    },
    ///Remove category
    Remove {
        ///Name of category
        name: String,
    },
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
    ///Remove rules
    Remove {
        ///Id of the rules
        id: i64,
    },
}

#[derive(Subcommand)]
enum ListAction {
    ///List transactions
    Transactions(TransactionListArgs),
    ///List categories
    Categories,
    ///List rules
    Rules,
    ///List spend amount by salary period
    Periods,
}

#[derive(Args)]
struct TransactionListArgs {
    ///Print only unsorted transactions
    #[arg(long)]
    unclassified: bool,
}

#[derive(Args)]
struct ClassifyArgs {
    ///FITID of the transaction
    fitid: String,
    ///Name of category to class transaction in
    category: String,
}
