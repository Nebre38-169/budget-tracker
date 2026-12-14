use clap::{Args, Parser, Subcommand};
use std::path::{Path, PathBuf};

use crate::db::{import_transactions, list_transactions, open};
use crate::ofx::{read_ofx, read_transaction, split_transaction};

mod amount;
mod category;
mod db;
mod ofx;
mod transaction;

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Command::Import(args) => {
            let mut conn = open(Path::new("database.db"))?;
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
            Ok(())
        }
        Command::List => {
            let conn = open(Path::new("database.db"))?;
            let reads = list_transactions(&conn)?;
            println!("Transaction in database :");
            if reads.is_empty() {
                println!("No transaction was in database");
                return Ok(());
            }
            for t in reads {
                let name = match t.name {
                    Some(name) => name,
                    None => "(sans libellé)".to_string(),
                };
                println!(
                    "- {} {:<25} {:>10}",
                    t.date.format("%d/%m/%Y"),
                    name,
                    t.amount
                );
            }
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
    ///List all transaction in base
    List,
}

#[derive(Args)]
struct ImportArgs {
    ///Path to ofx file to import
    file: PathBuf,
}
