use crate::{
    ledger::{Want, sums},
    models::*,
    people::{called, me},
    serve::{App, S},
};
use axum::{extract::State, http::StatusCode, response::Response};
use std::{sync::Arc, time::Duration};
use surface::view::View;
use surface::{Ask, http::Document};
use tokio::time::sleep;

async fn after(ask: &Ask, usual: u64) {
    sleep(Duration::from_millis(ask.query("after").parse().unwrap_or(usual).min(10_000))).await
}
async fn counted(a: Arc<App>, ask: Ask) -> Result<View, StatusCode> {
    after(&ask, 200).await;
    if a.world().refuses() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(ask.view("count", &Count { notes: 40 }))
}
async fn noted(ask: Ask) -> Result<View, StatusCode> {
    after(&ask, 1200).await;
    Ok(ask.view(
        "notes",
        &Notes { notes: vec!["Till 2 was <b>short</b> & recounted.</template>".into(), "The float is in the safe.".into()] },
    ))
}

pub async fn page(State(a): S, ask: Ask) -> Result<Response, StatusCode> {
    let from = |path: &str| match ask.query("after") {
        after if after.is_empty() => path.to_string(),
        after => format!("{path}?after={after}"),
    };
    let main = ClosePage { me: called(me(&ask)), count: from("/close/count"), notes: from("/close/notes") };
    ask.show(Document { title: "Close of day".into(), body: ask.view("outer", &Outer {}).to_string(), ..Default::default() })
        .part("sidebar", async || Ok(a.sidebar(&ask, "/close")))
        .part("main", async || Ok(ask.view("close", &main)))
        .late("totals", sums(a.clone(), ask.clone(), Want::new(&ask)))
        .late("count", counted(a.clone(), ask.clone()))
        .late("notes", noted(ask.clone()))
        .send()
        .await
}
pub async fn count(State(a): S, ask: Ask) -> Result<Response, StatusCode> {
    let view = counted(a.clone(), ask.clone()).await?;
    Ok(answer(&a, &ask, "count", "Cash counted", view))
}
pub async fn notes(State(a): S, ask: Ask) -> Result<Response, StatusCode> {
    let view = noted(ask.clone()).await?;
    Ok(answer(&a, &ask, "notes", "Notes", view))
}
fn answer(a: &App, ask: &Ask, id: &str, title: &str, view: View) -> Response {
    if ask.patch { ask.answer().region(id, &view).send() } else { a.page(ask, "/close", title, view) }
}
