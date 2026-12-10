use std::path::PathBuf;

use ofx::{read_ofx, read_transaction, split_transaction};

mod amount;
mod ofx;
mod transaction;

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
