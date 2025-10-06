use axum::middleware;
use axum::{Json, Router, routing::get};
use hello_axum::API_PREFIX;
use hello_axum::AppState;
use hello_axum::api_key::api_key_middleware;
use hello_axum::openapi_ext::with_security;
use hello_axum::{ApiDoc, ApiResponse, create_user, get_user, list_users};
use std::env;
use std::{sync::Arc, time::Instant};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod utils;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .or_else(|_| EnvFilter::try_new("hello_axum=debug,tower_http=warn"))
                .unwrap(),
        )
        .init();

    let protected_routes = Router::new()
        .route("/users/{id}", get(get_user))
        .route("/users", get(list_users).post(create_user))
        .layer(middleware::from_fn(api_key_middleware));

    let shared_state = Arc::new(AppState {
        start_time: Instant::now(),
        version: env!("CARGO_PKG_VERSION").to_string(), // ⬅ from Cargo.toml
    });

    let mut app = Router::new()
        .route("/", get(root))
        .route("/health", get(utils::health::health))
        .with_state(shared_state.clone())
        .nest(API_PREFIX, protected_routes);

    if env::var("RUST_ENV").unwrap_or_default() == "development" {
        app = app.merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-doc/openapi.json", with_security(ApiDoc::openapi())),
        );
    }

    app = app.layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!(
        "Server running at http://{}",
        listener.local_addr().unwrap()
    );
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> Json<ApiResponse> {
    Json(ApiResponse {
        message: "Welcome to the Rust Web Service!".to_string(),
    })
}
