use super::*;
use chrono::NaiveDate;

const BLOCK_CLOSED: &str = r#"
<TRNTYPE>DEBIT</TRNTYPE>
<DTPOSTED>20261203</DTPOSTED>
<TRNAMT>-12.50</TRNAMT>
<FITID>TEST0001</FITID>
<CHECKNUM>0</CHECKNUM>
<NAME>BOULANGERIE TEST</NAME>
<MEMO>BOULANGERIE TEST VILLE</MEMO>
</STMTTRN>
"#;

const BLOCK_OPEN: &str = r#"
<TRNTYPE>DEBIT
<DTPOSTED>20261203
<TRNAMT>-12.50
<FITID>TEST0001
<CHECKNUM>0
<NAME>BOULANGERIE TEST
<MEMO>BOULANGERIE TEST VILLE
"#;

const FILE: &str = r#"OFXHEADER:100
DATA:OFXSGML
VERSION:102
CHARSET:1252

<OFX>
<BANKMSGSRSV1>
<STMTTRNRS>
<STMTRS>
<BANKTRANLIST>
<DTSTART>20261201</DTSTART>
<DTEND>20261205</DTEND>
<STMTTRN>
<TRNTYPE>DEBIT</TRNTYPE>
<DTPOSTED>20261202</DTPOSTED>
<TRNAMT>-45.30</TRNAMT>
<FITID>TEST0002</FITID>
<NAME>SUPERMARCHE TEST</NAME>
</STMTTRN>
<STMTTRN>
<TRNTYPE>CREDIT</TRNTYPE>
<DTPOSTED>20261204</DTPOSTED>
<TRNAMT>1500.00</TRNAMT>
<FITID>TEST0003</FITID>
<NAME>VIREMENT SALAIRE TEST</NAME>
</STMTTRN>
</BANKTRANLIST>
<LEDGERBAL>
<BALAMT>1454.70</BALAMT>
<DTASOF>20261205</DTASOF>
</LEDGERBAL>
</STMTRS>
</STMTTRNRS>
</BANKMSGSRSV1>
</OFX>
"#;

fn assert_reference_transaction(t: &Transaction) {
    assert!(matches!(t.transaction_type, TransactionType::Debit));
    assert_eq!(t.date, NaiveDate::from_ymd_opt(2026, 12, 3).unwrap());
    assert_eq!(t.amount.to_string(), "-12,50€");
    assert_eq!(t.fitid.to_string(), "TEST0001");
    assert_eq!(t.check_num.as_deref(), Some("0"));
    assert_eq!(t.name.as_deref(), Some("BOULANGERIE TEST"));
    assert_eq!(t.memo.as_deref(), Some("BOULANGERIE TEST VILLE"));
}

#[test]
fn read_block_with_closing_tags() {
    let t = read_transaction(BLOCK_CLOSED).expect("block should parse");
    assert_reference_transaction(&t);
}

#[test]
fn read_block_without_closing_tags() {
    let t = read_transaction(BLOCK_OPEN).expect("block should parse");
    assert_reference_transaction(&t);
}

#[test]
fn optional_fields_can_be_missing() {
    let block = BLOCK_CLOSED
        .lines()
        .filter(|l| !l.contains("<CHECKNUM>") && !l.contains("<MEMO>"))
        .collect::<Vec<_>>()
        .join("\n");
    let t = read_transaction(block.as_str()).expect("block should parse");
    assert_eq!(t.check_num, None);
    assert_eq!(t.memo, None);
    assert_eq!(t.name.as_deref(), Some("BOULANGERIE TEST"));
}

#[test]
fn missing_fitid_is_an_error() {
    let block = BLOCK_CLOSED.replace("<FITID>TEST0001</FITID>", "");
    assert!(read_transaction(block.as_str()).is_err());
}

#[test]
fn empty_fitid_is_an_error() {
    let block = BLOCK_CLOSED.replace("<FITID>TEST0001</FITID>", "<FITID></FITID>");
    assert!(read_transaction(block.as_str()).is_err());
}

#[test]
fn unknown_transaction_type_is_an_error() {
    let block = BLOCK_CLOSED.replace("DEBIT", "BITCOIN");
    assert!(read_transaction(block.as_str()).is_err());
}

#[test]
fn invalid_date_is_an_error() {
    let block = BLOCK_CLOSED.replace("20261203", "20261340");
    assert!(read_transaction(block.as_str()).is_err());
}

#[test]
fn invalid_amount_is_an_error() {
    let block = BLOCK_CLOSED.replace("-12.50", "-12,50");
    assert!(read_transaction(block.as_str()).is_err());
}

#[test]
fn split_finds_every_transaction() {
    let blocks = split_transaction(FILE.to_string());
    assert_eq!(blocks.len(), 2);
}

#[test]
fn parse_whole_file() {
    let transactions: Vec<Transaction> = split_transaction(FILE.to_string())
        .into_iter()
        .map(|b| read_transaction(b.as_str()).expect("block should parse"))
        .collect();

    assert_eq!(transactions[0].fitid.to_string(), "TEST0002");
    assert_eq!(transactions[0].amount.to_string(), "-45,30€");

    assert!(matches!(
        transactions[1].transaction_type,
        TransactionType::Credit
    ));
    assert_eq!(transactions[1].amount.to_string(), "1500,00€");
    assert_eq!(
        transactions[1].date,
        NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
    );
}
