use chrono::NaiveDate;

#[derive(Debug, PartialEq)]
pub struct Period {
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
}

pub fn compute_periods(salary_dates: &[NaiveDate]) -> Vec<Period> {
    let mut dates: Vec<NaiveDate> = salary_dates.to_vec();
    dates.sort();
    dates.dedup();
    let mut result = Vec::new();
    for pair in dates.windows(2) {
        result.push(Period {
            start: pair[0],
            end: Some(pair[1]),
        });
    }
    if let Some(&d) = dates.last() {
        result.push(Period {
            start: d,
            end: None,
        });
    }
    result
}

#[cfg(test)]
mod tests;
