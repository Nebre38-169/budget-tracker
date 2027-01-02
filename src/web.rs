use askama::Template;
use axum::{
    Form, Router,
    extract::Request,
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{Html, Redirect, Response},
    routing::{get, post},
};
use chrono::NaiveDate;

use crate::{
    amount::Amount,
    category::Category,
    db::{
        DB_PATH, classify_by_hand, list_categories, list_unclassified_transactions,
        load_period_summaries, open,
    },
    period::PeriodSummary,
    transaction::Transaction as BankTransaction,
};
use std::path::Path;

const ADDRESS: &str = "127.0.0.1:3000";
const ORIGIN: &str = "http://127.0.0.1:3000";

pub async fn serve() -> Result<(), String> {
    let app = Router::new()
        .route("/", get(current_period))
        .route("/unclassified", get(display_unclassified))
        .route("/class", post(class_transaction))
        .layer(middleware::from_fn(check));

    let listener = tokio::net::TcpListener::bind(ADDRESS)
        .await
        .map_err(|err| format!("Error while binding : {}", err))?;
    axum::serve(listener, app)
        .await
        .map_err(|err| format!("Error while serving : {}", err))?;
    Ok(())
}

async fn check(req: Request, next: Next) -> Result<Response, StatusCode> {
    let host: Option<&str> = req
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok());
    if host != Some(ADDRESS) {
        return Err(StatusCode::FORBIDDEN);
    }
    if req.method() == Method::POST {
        let origin = req
            .headers()
            .get(header::ORIGIN)
            .and_then(|h| h.to_str().ok());
        if origin != Some(ORIGIN) {
            return Err(StatusCode::FORBIDDEN);
        }
    }
    Ok(next.run(req).await)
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

async fn display_unclassified() -> Result<Html<String>, (StatusCode, String)> {
    let conn = open(Path::new(DB_PATH)).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let transactions = list_unclassified_transactions(&conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let categories = list_categories(&conn).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let render = UnclassifiedTemplate {
        unclassified: transactions.into_iter().map(|(_, t)| t).collect(),
        categories,
    }
    .render()
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Html(render))
}

async fn class_transaction(Form(f): Form<ClassForm>) -> Result<Redirect, (StatusCode, String)> {
    let conn = open(Path::new(DB_PATH)).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let result = classify_by_hand(&conn, &f.fitid, f.category)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    if !result {
        return Err((
            StatusCode::NOT_FOUND,
            format!("No transactions found for fitid {} ", f.fitid),
        ));
    }
    Ok(Redirect::to("/unclassified"))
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

#[derive(Template)]
#[template(path = "unclassified.html")]
struct UnclassifiedTemplate {
    unclassified: Vec<BankTransaction>,
    categories: Vec<Category>,
}

#[derive(serde::Deserialize)]
struct ClassForm {
    fitid: String,
    category: i64,
}
