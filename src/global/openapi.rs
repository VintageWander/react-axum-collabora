use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "React + Axum + Collabora",
        version = "1.0.0",
        description = "React + Axum + Collabora",
    ),
    tags(
        (name = "Auth", description = "Authentication domain"),
        (name = "Users", description = "Users domain"),
        (name = "Files", description = "Files domain"),
        (name = "WOPI", description = "WOPI domain for Collabora")
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "SessionToken",
                // Session token in cookie
                SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("sessionToken"))),
            );
        }
    }
}
