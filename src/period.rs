use chrono::NaiveDate;

use crate::category::BudgetGroup;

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
    period: Period,
    salary: i64,
    fixed_charge: i64,
    saving: i64,
    extra: i64,
    unclassified: i64,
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

#[cfg(test)]
mod tests;
