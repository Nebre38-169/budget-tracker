use chrono::NaiveDate;

use crate::{amount::Amount, category::BudgetGroup};

#[derive(Debug, PartialEq)]
pub struct Period {
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
}

impl Period {
    pub fn contains(&self, date: NaiveDate) -> bool {
        date >= self.start && self.end.is_none_or(|end| date < end)
    }
}

pub struct PeriodSummary {
    pub period: Period,
    pub salary: i64,
    pub fixed_charge: i64,
    pub saving: i64,
    pub extra: i64,
    pub unclassified: i64,
}

impl PeriodSummary {
    pub fn new(p: Period) -> PeriodSummary {
        PeriodSummary {
            period: p,
            salary: 0,
            fixed_charge: 0,
            saving: 0,
            extra: 0,
            unclassified: 0,
        }
    }

    pub fn remaining(&self) -> i64 {
        self.salary + self.fixed_charge + self.saving + self.extra + self.unclassified
    }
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

pub fn summarize_periods(
    periods: Vec<Period>,
    transactions: &[(NaiveDate, i64, Option<BudgetGroup>)],
) -> Vec<PeriodSummary> {
    let mut summaries: Vec<PeriodSummary> = periods.into_iter().map(PeriodSummary::new).collect();
    for &(date, amount, group) in transactions {
        let Some(period_summary) = summaries.iter_mut().find(|sp| sp.period.contains(date)) else {
            continue;
        };
        match group {
            None => period_summary.unclassified += amount,
            Some(BudgetGroup::Extra) => period_summary.extra += amount,
            Some(BudgetGroup::FixedCharge) => period_summary.fixed_charge += amount,
            Some(BudgetGroup::Salary) => period_summary.salary += amount,
            Some(BudgetGroup::Saving) => period_summary.saving += amount,
        }
    }
    summaries
}

fn column_width(
    summaries: &[PeriodSummary],
    header: &str,
    field: impl Fn(&PeriodSummary) -> i64,
) -> usize {
    summaries
        .iter()
        .map(|s| Amount::from_cents(field(s)).to_string().chars().count())
        .max()
        .unwrap_or(0)
        .max(header.chars().count())
}

pub fn display_summary(summaries: &[PeriodSummary]) {
    let max_extra = column_width(summaries, "Extras", |s| s.extra);
    let max_fixed_charge = column_width(summaries, "Fixed Charges", |s| s.fixed_charge);
    let max_salary = column_width(summaries, "Salary", |s| s.salary);
    let max_saving = column_width(summaries, "Savings", |s| s.saving);
    let max_unclassified = column_width(summaries, "Unclassified", |s| s.unclassified);
    let max_rest = column_width(summaries, "Remaining", |s| s.remaining());
    println!(
        "| {:>10} | {:>10} | {:>max_salary$} | {:>max_fixed_charge$} | {:>max_saving$} | {:>max_extra$} | {:>max_unclassified$} | {:>max_rest$} |",
        "Start", "End", "Salary", "Fixed Charges", "Savings", "Extras", "Unclassified", "Remaining"
    );
    for sp in summaries {
        println!(
            "| {:>10} | {:>10} | {:>max_salary$} | {:>max_fixed_charge$} | {:>max_saving$} | {:>max_extra$} | {:>max_unclassified$} | {:>max_rest$} |",
            sp.period.start.to_string(),
            sp.period
                .end
                .map_or_else(|| "current".to_string(), |f| f.to_string()),
            Amount::from_cents(sp.salary),
            Amount::from_cents(sp.fixed_charge),
            Amount::from_cents(sp.saving),
            Amount::from_cents(sp.extra),
            Amount::from_cents(sp.unclassified),
            Amount::from_cents(sp.remaining())
        );
    }
}

#[cfg(test)]
mod tests;
