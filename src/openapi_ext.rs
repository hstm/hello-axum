use utoipa::openapi::{
    OpenApi as Spec,
    security::{ApiKey, ApiKeyValue, SecurityScheme},
};

pub fn with_security(mut spec: Spec) -> Spec {
    if let Some(mut components) = spec.components.take() {
        let mut value = ApiKeyValue::new("x-api-key");
        value.description = Some("API key required".to_string());

        components.add_security_scheme("api_key", SecurityScheme::ApiKey(ApiKey::Header(value)));
        spec.components = Some(components);
    }

    spec
}
