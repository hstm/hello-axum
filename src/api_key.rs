use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};

pub async fn api_key_middleware(req: Request<Body>, next: Next) -> Result<Response, StatusCode> {
    const EXPECTED_KEY: &str = "test123";

    if let Some(key) = req.headers().get("x-api-key") {
        if key == EXPECTED_KEY {
            return Ok(next.run(req).await);
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}
