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
