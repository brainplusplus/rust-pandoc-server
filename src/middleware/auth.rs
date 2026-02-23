use axum::{
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::{Json, Response},
};

use crate::{api::models::ErrorResponse, config::AppConfig};

/// Validates the X-API-KEY request header against the configured key.
pub async fn require_api_key(
    State(config): State<AppConfig>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, (StatusCode, Json<ErrorResponse>)> {
    let key = request
        .headers()
        .get("X-API-KEY")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if key != config.api_key {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse::new("Invalid or missing X-API-KEY header")),
        ));
    }

    Ok(next.run(request).await)
}
