use super::*;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn closed(start: NaiveDate, end: NaiveDate) -> Period {
    Period {
        start,
        end: Some(end),
    }
}

fn open(start: NaiveDate) -> Period {
    Period { start, end: None }
}

#[test]
fn no_salary_no_period() {
    assert!(compute_periods(&[]).is_empty(), "Created a period without salary");
}

#[test]
fn one_salary_open_period() {
    let periods = compute_periods(&[date(2026, 10, 28)]);
    assert_eq!(periods, vec![open(date(2026, 10, 28))]);
}

#[test]
fn several_salaries() {
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27), date(2026, 12, 29)]);
    assert_eq!(
        periods,
        vec![
            closed(date(2026, 10, 28), date(2026, 11, 27)),
            closed(date(2026, 11, 27), date(2026, 12, 29)),
            open(date(2026, 12, 29)),
        ]
    );
}

#[test]
fn periods_are_contiguous() {
    let periods = compute_periods(&[
        date(2026, 8, 28),
        date(2026, 9, 29),
        date(2026, 10, 28),
        date(2026, 11, 27),
    ]);
    for pair in periods.windows(2) {
        assert_eq!(
            pair[0].end,
            Some(pair[1].start),
            "Gap or overlap between {:?} and {:?}",
            pair[0],
            pair[1]
        );
    }
    assert_eq!(
        periods.iter().filter(|p| p.end.is_none()).count(),
        1,
        "There must be exactly one open period"
    );
    assert!(periods.last().unwrap().end.is_none(), "Last period is not open");
}

#[test]
fn unsorted_salaries() {
    let sorted = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27), date(2026, 12, 29)]);
    let unsorted = compute_periods(&[date(2026, 12, 29), date(2026, 10, 28), date(2026, 11, 27)]);
    assert_eq!(unsorted, sorted, "Order of salaries changed the periods");
}

#[test]
fn same_day_salaries_no_empty_period() {
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27), date(2026, 11, 27)]);
    assert_eq!(
        periods,
        vec![
            closed(date(2026, 10, 28), date(2026, 11, 27)),
            open(date(2026, 11, 27)),
        ]
    );
    assert!(
        periods.iter().all(|p| p.end != Some(p.start)),
        "Created an empty period"
    );
}


#[test]
fn separated_same_day_salaries_no_empty_period() {
    // Duplicates not next to each other: dedup only works after sort
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27), date(2026, 10, 28)]);
    assert_eq!(
        periods,
        vec![
            closed(date(2026, 10, 28), date(2026, 11, 27)),
            open(date(2026, 11, 27)),
        ]
    );
}

#[test]
fn contains_start_date() {
    let p = closed(date(2026, 10, 28), date(2026, 11, 27));
    assert!(p.contains(date(2026, 10, 28)), "Start date is not in period");
}

#[test]
fn contains_date_inside() {
    let p = closed(date(2026, 10, 28), date(2026, 11, 27));
    assert!(p.contains(date(2026, 11, 5)), "Date inside is not in period");
    assert!(
        p.contains(date(2026, 11, 26)),
        "Day before end is not in period"
    );
}

#[test]
fn does_not_contain_end_date() {
    let p = closed(date(2026, 10, 28), date(2026, 11, 27));
    assert!(
        !p.contains(date(2026, 11, 27)),
        "End date belongs to the next period"
    );
}

#[test]
fn does_not_contain_before_start() {
    let p = closed(date(2026, 10, 28), date(2026, 11, 27));
    assert!(
        !p.contains(date(2026, 10, 27)),
        "Day before start is in period"
    );
    let p = open(date(2026, 10, 28));
    assert!(
        !p.contains(date(2026, 10, 27)),
        "Day before start is in open period"
    );
}

#[test]
fn does_not_contain_after_end() {
    let p = closed(date(2026, 10, 28), date(2026, 11, 27));
    assert!(!p.contains(date(2026, 12, 15)), "Date after end is in period");
}

#[test]
fn open_period_contains_future() {
    let p = open(date(2026, 10, 28));
    assert!(p.contains(date(2026, 10, 28)), "Start date is not in open period");
    assert!(
        p.contains(date(2030, 1, 1)),
        "Open period does not contain future date"
    );
}

#[test]
fn each_date_in_exactly_one_period() {
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27), date(2026, 12, 29)]);
    let mut d = date(2026, 10, 28);
    while d < date(2027, 2, 1) {
        let count = periods.iter().filter(|p| p.contains(d)).count();
        assert_eq!(count, 1, "{} is in {} periods", d, count);
        d = d.succ_opt().unwrap();
    }
    assert!(
        periods.iter().all(|p| !p.contains(date(2026, 10, 27))),
        "Date before first salary is in a period"
    );
}

// (salary, fixed_charge, saving, extra, unclassified)
fn totals(s: &PeriodSummary) -> (i64, i64, i64, i64, i64) {
    (s.salary, s.fixed_charge, s.saving, s.extra, s.unclassified)
}

#[test]
fn no_period_no_summary() {
    let transactions = [(date(2026, 10, 28), -1250, None)];
    assert!(
        summarize_periods(vec![], &transactions).is_empty(),
        "Created a summary without period"
    );
}

#[test]
fn one_summary_per_period() {
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27), date(2026, 12, 29)]);
    let summaries = summarize_periods(periods, &[]);
    assert_eq!(summaries.len(), 3, "Wrong number of summaries");
    assert_eq!(
        summaries[0].period,
        closed(date(2026, 10, 28), date(2026, 11, 27))
    );
    assert_eq!(
        summaries[1].period,
        closed(date(2026, 11, 27), date(2026, 12, 29))
    );
    assert_eq!(summaries[2].period, open(date(2026, 12, 29)));
    for s in &summaries {
        assert_eq!(totals(s), (0, 0, 0, 0, 0), "Totals do not start at 0");
    }
}

#[test]
fn amounts_by_budget_group() {
    let periods = vec![open(date(2026, 10, 28))];
    let transactions = [
        (date(2026, 10, 28), 200000, Some(BudgetGroup::Salary)),
        (date(2026, 10, 30), -65000, Some(BudgetGroup::FixedCharge)),
        (date(2026, 11, 2), -8000, Some(BudgetGroup::FixedCharge)),
        (date(2026, 11, 3), -40000, Some(BudgetGroup::Saving)),
        (date(2026, 11, 5), -2500, Some(BudgetGroup::Extra)),
        (date(2026, 11, 6), -1250, None),
    ];
    let summaries = summarize_periods(periods, &transactions);
    assert_eq!(
        totals(&summaries[0]),
        (200000, -73000, -40000, -2500, -1250),
        "Wrong totals by group"
    );
}

#[test]
fn signed_amounts_refund() {
    let periods = vec![open(date(2026, 10, 28))];
    let transactions = [
        (date(2026, 11, 2), -5000, Some(BudgetGroup::FixedCharge)),
        (date(2026, 11, 4), 1200, Some(BudgetGroup::FixedCharge)), // refund
    ];
    let summaries = summarize_periods(periods, &transactions);
    assert_eq!(
        summaries[0].fixed_charge, -3800,
        "Refund did not reduce spending"
    );
}

#[test]
fn transactions_split_between_periods() {
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27)]);
    let transactions = [
        (date(2026, 11, 26), -1000, Some(BudgetGroup::Extra)), // day before salary
        (date(2026, 11, 27), -2000, Some(BudgetGroup::Extra)), // salary day
        (date(2026, 12, 15), -4000, Some(BudgetGroup::Extra)),
    ];
    let summaries = summarize_periods(periods, &transactions);
    assert_eq!(summaries[0].extra, -1000, "Wrong total in first period");
    assert_eq!(
        summaries[1].extra, -6000,
        "Wrong total in second period (salary day belongs to the new period)"
    );
}

#[test]
fn transaction_before_first_salary_ignored() {
    let periods = compute_periods(&[date(2026, 10, 28)]);
    let transactions = [
        (date(2026, 10, 27), -9999, Some(BudgetGroup::Extra)),
        (date(2026, 10, 1), -9999, None),
        (date(2026, 10, 29), -1000, Some(BudgetGroup::Extra)),
    ];
    let summaries = summarize_periods(periods, &transactions);
    assert_eq!(
        totals(&summaries[0]),
        (0, 0, 0, -1000, 0),
        "Transactions before first salary were counted"
    );
}

#[test]
fn unsorted_transactions() {
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27)]);
    let transactions = [
        (date(2026, 12, 15), -4000, None),
        (date(2026, 10, 30), -1000, None),
        (date(2026, 11, 28), -2000, None),
        (date(2026, 11, 1), -500, None),
    ];
    let summaries = summarize_periods(periods, &transactions);
    assert_eq!(summaries[0].unclassified, -1500);
    assert_eq!(summaries[1].unclassified, -6000);
}

#[test]
fn every_counted_amount_is_kept() {
    let periods = compute_periods(&[date(2026, 10, 28), date(2026, 11, 27), date(2026, 12, 29)]);
    let transactions = [
        (date(2026, 10, 28), 200000, Some(BudgetGroup::Salary)),
        (date(2026, 11, 3), -40000, Some(BudgetGroup::Saving)),
        (date(2026, 11, 27), 205000, Some(BudgetGroup::Salary)),
        (date(2026, 12, 2), -65000, Some(BudgetGroup::FixedCharge)),
        (date(2026, 12, 29), 198000, Some(BudgetGroup::Salary)),
        (date(2027, 1, 4), -3000, Some(BudgetGroup::Extra)),
        (date(2027, 1, 5), -700, None),
    ];
    let summaries = summarize_periods(periods, &transactions);
    let counted: i64 = summaries
        .iter()
        .map(|s| {
            let (a, b, c, d, e) = totals(s);
            a + b + c + d + e
        })
        .sum();
    let expected: i64 = transactions.iter().map(|t| t.1).sum();
    assert_eq!(counted, expected, "An amount was lost or counted twice");
}

#[test]
fn remaining_is_sum_of_signed_totals() {
    let summary = PeriodSummary {
        period: open(date(2026, 10, 28)),
        salary: 200000,
        fixed_charge: -70000,
        saving: -40000,
        extra: -10000,
        unclassified: -5000,
    };
    assert_eq!(summary.remaining(), 75000, "2000 - 700 - 400 - 100 - 50 = 750");
}

#[test]
fn remaining_with_refund_and_no_salary() {
    let periods = vec![open(date(2026, 10, 28))];
    let transactions = [
        (date(2026, 10, 30), -5000, Some(BudgetGroup::FixedCharge)),
        (date(2026, 11, 2), 1200, Some(BudgetGroup::FixedCharge)), // refund
        (date(2026, 11, 3), -300, None),
    ];
    let summaries = summarize_periods(periods, &transactions);
    assert_eq!(summaries[0].remaining(), -4100, "Remaining is wrong");
}
