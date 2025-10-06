use axum::{Json, extract::Path};
use log::info;
use serde::{Deserialize, Serialize};
use std::time::Instant;
use utoipa::ToSchema;

pub mod api_key;
pub mod openapi;
pub mod openapi_ext;
pub mod utils;
pub use openapi::ApiDoc;

pub const API_PREFIX: &str = "/api";

#[derive(Serialize, ToSchema)]
pub struct ApiResponse {
    pub message: String,
}

#[derive(Serialize, ToSchema)]
pub struct UserResponse {
    pub id: u32,
    pub name: String,
    pub age: u8,
}

#[derive(Deserialize, ToSchema)]
pub struct CreateUser {
    pub name: String,
    pub age: u8,
}

// GET /users/{id} handler
#[utoipa::path(
    get,
    path = "/api/users/{id}",
    params(
        ("id" = u32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User found", body = ApiResponse)
    )
)]
pub async fn get_user(Path(id): Path<u32>) -> Json<ApiResponse> {
    info!("Handling get_user request");
    Json(ApiResponse {
        message: format!("User with ID: {}", id),
    })
}
// POST /users handler
#[utoipa::path(
    post,
    path = "/api/users",
    request_body = CreateUser,
    responses(
        (status = 200, description = "User created successfully", body = UserResponse)
    ),
    tag = "User API"
)]
pub async fn create_user(Json(payload): Json<CreateUser>) -> Json<UserResponse> {
    // In a real application, you would save to a database here
    // and get back a real ID. For now, we'll simulate with a dummy ID
    Json(UserResponse {
        id: 1, // In real app, this would be from the database
        name: payload.name,
        age: payload.age,
    })
}
// GET /users handler
#[utoipa::path(
    get,
    path = "/api/users",
    responses(
        (status = 200, description = "List all users", body = ApiResponse)
    ),
    tag = "User API"
)]
pub async fn list_users() -> Json<ApiResponse> {
    info!("Handling list_users request");
    Json(ApiResponse {
        message: format!("Here are the users"),
    })
}

#[derive(Clone)]
pub struct AppState {
    pub start_time: Instant,
    pub version: String,
}
