use std::path::Path;

use ofx::{read_ofx, read_transaction, split_transaction};

mod amount;
mod db;
mod ofx;
mod transaction;

fn main() -> Result<(), String> {
    let conn = db::open(Path::new("database.db"))?;
    // let args: Vec<String> = std::env::args().collect();
    // if args.len() <= 1 {
    //     return Err("No argument was given".to_string());
    // }

    // let path = PathBuf::from(&args[1]);
    // let content = read_ofx(&path)?;
    // let raw_transaction: Vec<String> = split_transaction(content);
    // println!("Found {} transaction(s)", raw_transaction.len());
    // for s in raw_transaction {
    //     let t = read_transaction(s)?;
    //     println!("{}", t);
    //     println!("{}", t.amount.cents())
    // }
    Ok(())
}
