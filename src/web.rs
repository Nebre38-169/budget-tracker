use askama::Template;
use axum::{Router, http::StatusCode, response::Html, routing::get};
use chrono::NaiveDate;

use crate::{
    amount::Amount,
    db::{DB_PATH, load_period_summaries, open},
    period::PeriodSummary,
};
use std::path::Path;

pub async fn serve() -> Result<(), String> {
    let app = Router::new().route("/", get(current_period));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(|err| format!("Error while binding : {}", err))?;
    axum::serve(listener, app)
        .await
        .map_err(|err| format!("Error while serving : {}", err))?;
    Ok(())
}

async fn current_period() -> Result<Html<String>, (StatusCode, String)> {
    let conn = open(Path::new(DB_PATH)).map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;
    let summaries =
        load_period_summaries(&conn).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    match summaries.last() {
        Some(s) => {
            let render = SinglePeriodTemplate::from_period_summary(s)
                .render()
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
            Ok(Html(render))
        }
        None => {
            let render = NoPeriodTemplate
                .render()
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
            Ok(Html(render))
        }
    }
}

#[derive(Template)]
#[template(path = "single_period.html")]
struct SinglePeriodTemplate {
    start_period: NaiveDate,
    salary: Amount,
    fixed_charge: Amount,
    saving: Amount,
    extra: Amount,
    unclassified: Amount,
    remaining: Amount,
}

impl SinglePeriodTemplate {
    fn from_period_summary(p: &PeriodSummary) -> SinglePeriodTemplate {
        SinglePeriodTemplate {
            start_period: p.period.start,
            salary: Amount::from_cents(p.salary),
            fixed_charge: Amount::from_cents(p.fixed_charge),
            saving: Amount::from_cents(p.saving),
            extra: Amount::from_cents(p.extra),
            unclassified: Amount::from_cents(p.unclassified),
            remaining: Amount::from_cents(p.remaining()),
        }
    }
}

#[derive(Template)]
#[template(path = "no_period.html")]
struct NoPeriodTemplate;
