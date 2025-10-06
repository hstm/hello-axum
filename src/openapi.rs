use crate::{ApiResponse, CreateUser, UserResponse};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(crate::list_users, crate::create_user, crate::get_user),
    components(schemas(ApiResponse, UserResponse, CreateUser)),
    security(("api_key" = [])),
    tags((name = "User API", description = "User operations"))
)]
pub struct ApiDoc;
