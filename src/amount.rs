use std::{fmt, str::FromStr};

#[derive(Debug, PartialEq, Eq)]
pub struct Amount(i64);

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cents = self.0.abs() % 100;
        let integer = self.0.abs() / 100;
        if self.0 >= 0 {
            f.pad(format!("{},{:02}€", integer, cents).as_str())
        } else {
            f.pad(format!("-{},{:02}€", integer, cents).as_str())
        }
    }
}

impl Amount {
    pub fn cents(&self) -> i64 {
        self.0
    }

    pub fn from_cents(value: i64) -> Amount {
        Amount(value)
    }
}

pub fn convert_amount(value: &str) -> Result<Amount, String> {
    let value: &str = value.strip_prefix("+").unwrap_or(value);
    let (sign, value) = match value.strip_prefix("-") {
        Some(x) => (true, x),
        None => (false, value),
    };
    let (euros_txt, cents_txt) = match value.split_once(".") {
        Some(x) => (x.0, x.1),
        None => (value, ""),
    };
    let euros = parse_digits(euros_txt)?;
    let cents = match cents_txt.len() {
        0 => 0,
        1 => parse_digits(cents_txt)? * 10,
        2 => parse_digits(cents_txt)?,
        _ => return Err(format!("Too much decimal in {}", value)),
    };
    let amount = euros * 100 + cents;
    if sign {
        Ok(Amount(-amount))
    } else {
        Ok(Amount(amount))
    }
}

fn parse_digits(txt: &str) -> Result<i64, String> {
    if txt.chars().all(|c| c.is_ascii_digit()) {
        i64::from_str(txt).map_err(|err| format!("Unable to convert {} : {}", txt, err))
    } else {
        Err(format!(
            "Unable to convert {} : does not contain only numerical",
            txt
        ))
    }
}

#[cfg(test)]
mod tests;
