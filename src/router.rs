use axum::{middleware, routing::{get, post}, Router};

use crate::{
    api::handlers::{batch, babelmark, convert, swagger, version},
    config::AppConfig,
    middleware::auth::require_api_key,
};

pub fn build(config: AppConfig) -> Router {
    // Protected: X-API-KEY required
    let protected = Router::new()
        .route("/", post(convert::convert))
        .route("/batch", post(batch::batch))
        .layer(middleware::from_fn_with_state(config.clone(), require_api_key));

    // Public: no auth required
    let public = Router::new()
        .route("/version", get(version::version))
        .route("/babelmark", get(babelmark::babelmark))
        .route("/swagger-ui", get(swagger::swagger_ui))
        .route("/api-doc/openapi.json", get(swagger::openapi_json));

    Router::new()
        .merge(protected)
        .merge(public)
        .with_state(config)
}
