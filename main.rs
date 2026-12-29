use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    routing::{get, post},
    Json, Router,
};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    env,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tower_http::{cors::CorsLayer, set_header::SetResponseHeaderLayer};

struct App {
    http: Client,
    firebase: String,
    serp: String,
    limit: Mutex<(Instant, u32)>,
}
#[derive(Deserialize)]
struct Query {
    engine: String,
    q: String,
}
fn valid(input: &Query) -> bool {
    matches!(
        input.engine.as_str(),
        "google" | "brave" | "duckduckgo" | "bing"
    ) && (1..=256).contains(&input.q.trim().chars().count())
}
fn results(data: &Value) -> Vec<Value> {
    data["organic_results"].as_array().into_iter().flatten().filter_map(|r|{
 let url=Url::parse(r["link"].as_str()?).ok()?;
 if !matches!(url.scheme(),"http"|"https") || !url.username().is_empty() || url.password().is_some(){return None}
 Some(json!({"title":r["title"].as_str()?,"url":url.as_str(),"snippet":r["snippet"].as_str().unwrap_or("")}))
 }).take(12).collect()
}
async fn search(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Json(input): Json<Query>,
) -> Result<Json<Vec<Value>>, StatusCode> {
    use StatusCode as S;
    if !valid(&input) {
        return Err(S::BAD_REQUEST);
    }
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|x| x.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .filter(|s| !s.is_empty())
        .ok_or(S::UNAUTHORIZED)?;
    let resp = app
        .http
        .post("https://identitytoolkit.googleapis.com/v1/accounts:lookup")
        .query(&[("key", &app.firebase)])
        .json(&json!({"idToken":token}))
        .send()
        .await
        .map_err(|_| S::BAD_GATEWAY)?;
    if !resp.status().is_success() {
        return Err(S::UNAUTHORIZED);
    }
    let account = resp.json::<Value>().await.map_err(|_| S::BAD_GATEWAY)?;
    let user = &account["users"][0];
    if user["localId"].as_str().is_none()
        || user["disabled"] == true
        || user["emailVerified"] != true
    {
        return Err(S::FORBIDDEN);
    }
    {
        let mut quota = app.limit.lock().unwrap();
        if quota.0.elapsed() >= Duration::from_secs(60) {
            *quota = (Instant::now(), 0)
        }
        if quota.1 >= 20 {
            return Err(S::TOO_MANY_REQUESTS);
        }
        quota.1 += 1;
    }
    let data = app
        .http
        .get("https://serpapi.com/search.json")
        .query(&[
            ("engine", input.engine.as_str()),
            ("q", input.q.trim()),
            ("api_key", app.serp.as_str()),
        ])
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| S::BAD_GATEWAY)?
        .json::<Value>()
        .await
        .map_err(|_| S::BAD_GATEWAY)?;
    if data.get("error").is_some() {
        return Err(S::BAD_GATEWAY);
    }
    Ok(Json(results(&data)))
}
fn setting(name: &str) -> String {
    env::var(name)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| panic!("Missing {name}"))
}
#[tokio::main]
async fn main() {
    let origin: HeaderValue = setting("FRONTEND_ORIGIN").parse().unwrap();
    let app = Arc::new(App {
        http: Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(14))
            .build()
            .unwrap(),
        firebase: setting("FIREBASE_API_KEY"),
        serp: setting("SERPAPI_KEY"),
        limit: Mutex::new((Instant::now(), 0)),
    });
    let router = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/search", post(search))
        .with_state(app)
        .layer(axum::extract::DefaultBodyLimit::max(4096))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(
            CorsLayer::new()
                .allow_origin(origin)
                .allow_methods([Method::POST])
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]),
        );
    let listener = tokio::net::TcpListener::bind(format!(
        "0.0.0.0:{}",
        env::var("PORT").unwrap_or("8080".into())
    ))
    .await
    .unwrap();
    axum::serve(listener, router).await.unwrap();
}
#[test]
fn filter_results() {
    let rows = results(
        &json!({"organic_results":[{"link":"javascript:alert(1)","title":"bad"},{"link":"https://example.org","title":"ok"}]}),
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["title"], "ok");
}
#[test]
fn check_request() {
    for (engine, q, ok) in [
        ("google", "x", true),
        ("bing", " ", false),
        ("other", "x", false),
    ] {
        assert_eq!(
            valid(&Query {
                engine: engine.into(),
                q: q.into()
            }),
            ok
        );
    }
}
