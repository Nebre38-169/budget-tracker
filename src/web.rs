use axum::{Router, http::StatusCode, response::Html, routing::get};

use crate::{
    amount::Amount,
    db::{DB_PATH, load_period_summaries, open},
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
            let title = format!("<h1>Current period since {}</h1>", s.period.start);
            let data = format!(
                "
            <table>
                <thead>
                    <tr>
                        <th>Poste</th>
                        <th>Amount</th>
                    </tr>
                </thead>
                <tbody>
                    <tr>
                        <td>Salary</td>
                        <td>{}</td>
                    </tr>
                    <tr>
                        <td>Fixed Charge</td>
                        <td>{}</td>
                    </tr>
                    <tr>
                        <td>Savings</td>
                        <td>{}</td>
                    </tr>
                    <tr>
                        <td>Extra</td>
                        <td>{}</td>
                    </tr>
                    <tr>
                        <td>Unclassified</td>
                        <td>{}</td>
                    </tr>
                    <tr>
                        <td>Remaining</td>
                        <td>{}</td>
                    </tr>
                </tbody>
            </table>
                        ",
                Amount::from_cents(s.salary),
                Amount::from_cents(s.fixed_charge),
                Amount::from_cents(s.saving),
                Amount::from_cents(s.extra),
                Amount::from_cents(s.unclassified),
                Amount::from_cents(s.remaining())
            );
            Ok(Html(format!("{}{}", title, data)))
        }
        None => Ok(Html("<h1>Current period</h1><p>No period detected for now. Define rules to class transactions as salaries</p>".to_string())),
    }
}
