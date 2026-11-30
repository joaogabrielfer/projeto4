use std::time::Duration;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tokio::task::JoinSet;
use tower::ServiceExt;
use uuid::Uuid;

use backend::{MIGRATOR, build_router, config::Config, state::AppState};

const TEST_JWT_SECRET: &str = "integration-test-jwt-secret-at-least-32-chars";

fn test_config(database_url: String, static_dir: Option<String>) -> Config {
    Config {
        database_url,
        database_url_unpooled: None,
        jwt_secret: TEST_JWT_SECRET.to_string(),
        jwt_exp_hours: 24,
        port: 0,
        cors_origins: vec!["http://localhost:5173".to_string()],
        static_dir,
    }
}

/// Builds a router backed by a lazy PgPool (no live DB needed) for testing
/// middleware, CORS, static serving, and auth extractors.
fn lazy_router_with_static(static_dir: Option<String>) -> Router {
    let url = "postgres://pelada:pelada@localhost:5432/pelada".to_string();
    let pool = PgPoolOptions::new()
        .connect_lazy(&url)
        .expect("lazy pool creation should succeed");
    let state = AppState::new(pool, test_config(url, static_dir));
    build_router(state).expect("router should build")
}

fn lazy_router() -> Router {
    lazy_router_with_static(None)
}

/// Connects to PostgreSQL (`TEST_DATABASE_URL` or `DATABASE_URL`) and runs migrations.
async fn setup_live_app() -> Router {
    let _ = dotenvy::dotenv();
    let database_url = std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .expect("Set TEST_DATABASE_URL or DATABASE_URL to run PostgreSQL integration tests");

    let pool = PgPoolOptions::new()
        .max_connections(15)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await
        .expect("failed to connect to PostgreSQL");

    MIGRATOR
        .run(&pool)
        .await
        .expect("failed to run migrations");

    let state = AppState::new(pool, test_config(database_url, None));
    build_router(state).expect("router should build")
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    guest_token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);

    if let Some(jwt) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {jwt}"));
    }
    if let Some(token) = guest_token {
        builder = builder.header("x-guest-token", token);
    }

    let req = match body {
        Some(val) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(val.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };

    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json_body: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, json_body)
}

async fn register_organizer(app: &Router, name: &str) -> (String, String) {
    let email = format!("org-{}@example.com", Uuid::new_v4());
    let (status, body) = send_json(
        app,
        Method::POST,
        "/api/auth/register",
        None,
        None,
        Some(json!({
            "name": name,
            "email": email,
            "password": "password123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register failed: {body}");
    let token = body["token"].as_str().unwrap().to_string();
    (token, email)
}

async fn create_sample_game(app: &Router, jwt: &str, max_players: i32) -> (String, String) {
    let (status, body) = send_json(
        app,
        Method::POST,
        "/api/games",
        Some(jwt),
        None,
        Some(json!({
            "name": "Pelada de Quinta",
            "description": "Levar chuteira society",
            "sport": "Futebol",
            "format": "7x7 Society",
            "starts_at": "2026-12-10T22:00:00Z",
            "location_name": "Arena Boa Viagem",
            "location_address": "Av. Conselheiro Aguiar, 1000",
            "max_players": max_players,
            "price_cents": 2500
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create game failed: {body}");
    let id = body["id"].as_str().unwrap().to_string();
    let share_code = body["share_code"].as_str().unwrap().to_string();
    (id, share_code)
}

// ---------------------------------------------------------------------------
// Offline router / extractor / middleware tests (run without PostgreSQL)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn protected_organizer_routes_reject_missing_jwt() {
    let app = lazy_router();

    for (method, path) in [
        (Method::GET, "/api/auth/me"),
        (Method::GET, "/api/me/games"),
        (Method::POST, "/api/games"),
    ] {
        let (status, body) = send_json(&app, method, path, None, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["error"]["code"], "UNAUTHORIZED");
    }
}

#[tokio::test]
async fn protected_guest_routes_reject_missing_guest_token() {
    let app = lazy_router();

    for (method, path) in [
        (Method::GET, "/api/g/abcd1234/participants/me"),
        (Method::POST, "/api/g/abcd1234/participants/me/cancel"),
        (Method::POST, "/api/g/abcd1234/participants/me/mock-payment"),
    ] {
        let (status, body) = send_json(&app, method, path, None, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["error"]["code"], "UNAUTHORIZED");
    }
}

#[tokio::test]
async fn cors_preflight_allows_configured_origin_and_guest_header() {
    let app = lazy_router();

    let req = Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/g/abcd1234/participants")
        .header(header::ORIGIN, "http://localhost:5173")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(
            header::ACCESS_CONTROL_REQUEST_HEADERS,
            "content-type,x-guest-token",
        )
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN).unwrap(),
        "http://localhost:5173"
    );
}

#[tokio::test]
async fn static_dir_serves_spa_fallback_while_unknown_api_returns_json_404() {
    let temp_dir = std::env::temp_dir().join(format!("pelada-static-test-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&temp_dir).unwrap();
    std::fs::write(temp_dir.join("index.html"), "<html><body>Pelada SPA</body></html>").unwrap();

    let app = lazy_router_with_static(Some(temp_dir.to_string_lossy().into_owned()));

    // Deep SPA link falls back to index.html
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/g/demo1234")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    assert!(String::from_utf8_lossy(&body_bytes).contains("Pelada SPA"));

    // Unknown /api/* route still returns 404 JSON, never index.html
    let (status, json_body) = send_json(&app, Method::GET, "/api/does-not-exist", None, None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json_body["error"]["code"], "NOT_FOUND");

    let _ = std::fs::remove_dir_all(&temp_dir);
}

// ---------------------------------------------------------------------------
// Live PostgreSQL end-to-end integration tests
// Run with: cargo test -- --ignored
// ---------------------------------------------------------------------------

#[tokio::test]
#[ignore = "requires running PostgreSQL (run with: cargo test -- --ignored)"]
async fn organizer_auth_and_game_ownership_flow() {
    let app = setup_live_app().await;

    let (jwt_a, email_a) = register_organizer(&app, "Organizador A").await;
    let (jwt_b, _) = register_organizer(&app, "Organizador B").await;

    // Duplicate email -> 409 EMAIL_TAKEN
    let (status, body) = send_json(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        None,
        Some(json!({
            "name": "Outro",
            "email": email_a,
            "password": "password123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "EMAIL_TAKEN");

    // Login succeeds with valid password and fails with wrong password
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        None,
        Some(json!({ "email": email_a, "password": "wrongpassword" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        None,
        Some(json!({ "email": email_a, "password": "password123" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Create game — organizer is NOT auto-enrolled (RF-14)
    let (game_id, share_code) = create_sample_game(&app, &jwt_a, 10).await;
    let (status, public) = send_json(
        &app,
        Method::GET,
        &format!("/api/g/{share_code}"),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(public["game"]["confirmed_count"], 0);
    assert_eq!(public["game"]["spots_available"], 10);

    // Organizer B cannot edit or view management list for Organizer A's game (RF-04)
    let (status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/games/{game_id}"),
        Some(&jwt_b),
        None,
        Some(json!({ "name": "Hacked" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = send_json(
        &app,
        Method::GET,
        &format!("/api/games/{game_id}/participants"),
        Some(&jwt_b),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
#[ignore = "requires running PostgreSQL (run with: cargo test -- --ignored)"]
async fn guest_join_waitlist_cancel_promotion_payment_and_rejoin() {
    let app = setup_live_app().await;
    let (jwt, _) = register_organizer(&app, "Org Pelada").await;
    let (game_id, share_code) = create_sample_game(&app, &jwt, 2).await;

    let join_url = format!("/api/g/{share_code}/participants");
    let me_url = format!("/api/g/{share_code}/participants/me");
    let cancel_url = format!("/api/g/{share_code}/participants/me/cancel");
    let pay_url = format!("/api/g/{share_code}/participants/me/mock-payment");

    // Guest A joins -> confirmed
    let (status, a_res) = send_json(
        &app,
        Method::POST,
        &join_url,
        None,
        None,
        Some(json!({ "guest_name": "Carlos" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(a_res["participant"]["status"], "confirmed");
    assert_eq!(a_res["participant"]["payment_status"], "pending");
    let token_a = a_res["guest_token"].as_str().unwrap().to_string();

    // Idempotent join with existing active token recovers registration (200)
    let (status, recovered) = send_json(
        &app,
        Method::POST,
        &join_url,
        None,
        Some(&token_a),
        Some(json!({ "guest_name": "Carlos" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(recovered["recovered"], true);
    assert_eq!(recovered["participant"]["id"], a_res["participant"]["id"]);

    // Guest B joins -> confirmed
    let (status, b_res) = send_json(
        &app,
        Method::POST,
        &join_url,
        None,
        None,
        Some(json!({ "guest_name": "Bruno" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(b_res["participant"]["status"], "confirmed");

    // Guest C joins -> waiting (#1)
    let (status, c_res) = send_json(
        &app,
        Method::POST,
        &join_url,
        None,
        None,
        Some(json!({ "guest_name": "Diego" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(c_res["participant"]["status"], "waiting");
    assert_eq!(c_res["participant"]["waitlist_position"], 1);
    let token_c = c_res["guest_token"].as_str().unwrap().to_string();

    // Guest D joins -> waiting (#2)
    let (status, d_res) = send_json(
        &app,
        Method::POST,
        &join_url,
        None,
        None,
        Some(json!({ "guest_name": "Eduardo" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(d_res["participant"]["status"], "waiting");
    assert_eq!(d_res["participant"]["waitlist_position"], 2);
    let token_d = d_res["guest_token"].as_str().unwrap().to_string();

    // Waiting participant cannot simulate payment
    let (status, err) = send_json(&app, Method::POST, &pay_url, None, Some(&token_c), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["error"]["code"], "NOT_CONFIRMED");

    // Confirmed Guest A simulates payment -> paid
    let (status, paid) = send_json(&app, Method::POST, &pay_url, None, Some(&token_a), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(paid["payment_status"], "paid");

    // Public game view never exposes guest tokens or token hashes
    let (status, public) = send_json(
        &app,
        Method::GET,
        &format!("/api/g/{share_code}"),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let public_str = public.to_string();
    assert!(!public_str.contains(&token_a));
    assert!(!public_str.contains("guest_token_hash"));
    assert_eq!(public["game"]["paid_count"], 1);

    // Guest A cancels -> Guest C is automatically promoted to confirmed
    let (status, cancel_res) =
        send_json(&app, Method::POST, &cancel_url, None, Some(&token_a), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cancel_res["participant"]["status"], "cancelled");
    assert_eq!(
        cancel_res["promoted_participant_id"],
        c_res["participant"]["id"]
    );

    // Verify Guest C is now confirmed and Guest D moved to waitlist #1
    let (_, c_me) = send_json(&app, Method::GET, &me_url, None, Some(&token_c), None).await;
    assert_eq!(c_me["status"], "confirmed");
    assert!(c_me["waitlist_position"].is_null());

    let (_, d_me) = send_json(&app, Method::GET, &me_url, None, Some(&token_d), None).await;
    assert_eq!(d_me["status"], "waiting");
    assert_eq!(d_me["waitlist_position"], 1);

    // Guest A re-joins after cancelling -> new row, new token, lands at end of waitlist (#2)
    let (status, rejoin) = send_json(
        &app,
        Method::POST,
        &join_url,
        None,
        Some(&token_a),
        Some(json!({ "guest_name": "Carlos" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(rejoin["recovered"], false);
    assert_ne!(rejoin["participant"]["id"], a_res["participant"]["id"]);
    assert_ne!(rejoin["guest_token"].as_str().unwrap(), token_a);
    assert_eq!(rejoin["participant"]["status"], "waiting");
    assert_eq!(rejoin["participant"]["waitlist_position"], 2);

    // Organizer sees confirmed (2), waiting (2), cancelled (1)
    let (status, mgmt) = send_json(
        &app,
        Method::GET,
        &format!("/api/games/{game_id}/participants"),
        Some(&jwt),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mgmt["confirmed"].as_array().unwrap().len(), 2);
    assert_eq!(mgmt["waiting"].as_array().unwrap().len(), 2);
    assert_eq!(mgmt["cancelled"].as_array().unwrap().len(), 1);
}

#[tokio::test]
#[ignore = "requires running PostgreSQL (run with: cargo test -- --ignored)"]
async fn capacity_edit_blocks_below_confirmed_and_auto_promotes_on_increase() {
    let app = setup_live_app().await;
    let (jwt, _) = register_organizer(&app, "Org Cap").await;
    let (game_id, share_code) = create_sample_game(&app, &jwt, 1).await;
    let join_url = format!("/api/g/{share_code}/participants");

    for name in ["P1", "P2", "P3"] {
        let (status, _) = send_json(
            &app,
            Method::POST,
            &join_url,
            None,
            None,
            Some(json!({ "guest_name": name })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    // Increase max_players from 1 -> 2 auto-promotes P2
    let (status, updated) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/games/{game_id}"),
        Some(&jwt),
        None,
        Some(json!({ "max_players": 2 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["confirmed_count"], 2);
    assert_eq!(updated["waiting_count"], 1);

    // Decreasing max_players below confirmed count (2 -> 1) is rejected with 409
    let (status, err) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/games/{game_id}"),
        Some(&jwt),
        None,
        Some(json!({ "max_players": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["error"]["code"], "CAPACITY_BELOW_CONFIRMED");
}

#[tokio::test]
#[ignore = "requires running PostgreSQL (run with: cargo test -- --ignored)"]
async fn concurrent_last_spot_race_never_overbooks() {
    let app = setup_live_app().await;
    let (jwt, _) = register_organizer(&app, "Org Race").await;
    let (_, share_code) = create_sample_game(&app, &jwt, 1).await;

    let mut join_set = JoinSet::new();
    for i in 0..10 {
        let app = app.clone();
        let url = format!("/api/g/{share_code}/participants");
        join_set.spawn(async move {
            send_json(
                &app,
                Method::POST,
                &url,
                None,
                None,
                Some(json!({ "guest_name": format!("Player {i}") })),
            )
            .await
        });
    }

    let mut confirmed = 0;
    let mut waiting = 0;

    while let Some(res) = join_set.join_next().await {
        let (status, body) = res.unwrap();
        assert_eq!(status, StatusCode::CREATED, "unexpected error: {body}");
        match body["participant"]["status"].as_str().unwrap() {
            "confirmed" => confirmed += 1,
            "waiting" => waiting += 1,
            other => panic!("unexpected status: {other}"),
        }
    }

    assert_eq!(confirmed, 1, "must never overbook the single slot");
    assert_eq!(waiting, 9, "all remaining players must enter waitlist");
}

#[tokio::test]
#[ignore = "requires running PostgreSQL (run with: cargo test -- --ignored)"]
async fn cancelled_game_rejects_new_participants_and_edits() {
    let app = setup_live_app().await;
    let (jwt, _) = register_organizer(&app, "Org Cancel").await;
    let (game_id, share_code) = create_sample_game(&app, &jwt, 5).await;

    let (status, cancelled) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/games/{game_id}"),
        Some(&jwt),
        None,
        Some(json!({ "status": "cancelled" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cancelled["status"], "cancelled");

    let (status, err) = send_json(
        &app,
        Method::POST,
        &format!("/api/g/{share_code}/participants"),
        None,
        None,
        Some(json!({ "guest_name": "Latecomer" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["error"]["code"], "GAME_CLOSED");

    let (status, err) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/games/{game_id}"),
        Some(&jwt),
        None,
        Some(json!({ "name": "Too Late" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["error"]["code"], "GAME_CLOSED");
}
