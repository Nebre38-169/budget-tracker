use super::*;

#[test]
fn convert_negative_amount() {
    let amount = "-12.5";
    assert_eq!(convert_amount(amount).unwrap().0, -1250);
}

#[test]
fn convert_integer_amount() {
    let amount = "300";
    assert_eq!(convert_amount(amount).unwrap().0, 30000);
}

#[test]
fn convert_negative_pure_float() {
    let amount = "-0.05";
    assert_eq!(convert_amount(amount).unwrap().0, -5);
}

#[test]
fn convert_error() {
    let amount = "12.345";
    assert!(convert_amount(amount).is_err());
    let amount = "1.2.3";
    assert!(convert_amount(amount).is_err());
    let value = "12-50";
    assert!(convert_amount(value).is_err());
    let value = "--5";
    assert!(convert_amount(value).is_err());
    let value = "12.-5";
    assert!(convert_amount(value).is_err());
    let value = "";
    assert!(convert_amount(value).is_err());
}

#[test]
fn display_amount() {
    let amount = Amount(-5);
    assert_eq!(format!("{}", amount), "-0,05€");
    let amount = Amount(105);
    assert_eq!(format!("{}", amount), "1,05€");
    let amount = Amount(0);
    assert_eq!(format!("{}", amount), "0,00€");
}
