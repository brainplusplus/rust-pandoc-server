pub mod handlers;
pub mod models;

use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
    Modify, OpenApi,
};

use crate::api::{
    handlers::{batch, babelmark, convert, version},
    models::{BabelmarkResponse, ConvertRequest, ConvertResponse, ErrorResponse},
};

struct ApiKeyAddon;

impl Modify for ApiKeyAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "api_key",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-API-KEY"))),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Rust Pandoc Server",
        description = "Universal document format converter powered by Pandoc.\n\n\
            🔒 Protected endpoints require an `X-API-KEY` header.\n\
            Click **Authorize** and enter your key to test them here.",
        version = "0.1.0",
        license(name = "MIT"),
    ),
    paths(
        convert::convert,
        batch::batch,
        version::version,
        babelmark::babelmark,
    ),
    components(schemas(
        ConvertRequest,
        ConvertResponse,
        BabelmarkResponse,
        ErrorResponse,
    )),
    modifiers(&ApiKeyAddon),
    tags(
        (name = "Convert", description = "Document conversion endpoints (require auth)"),
        (name = "Info",    description = "Public server info endpoints"),
    )
)]
pub struct ApiDoc;
