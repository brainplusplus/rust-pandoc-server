use axum::response::Json;

use crate::{
    api::models::{ConvertRequest, ConvertResponse},
    error::AppError,
    pandoc,
};

/// POST / — Convert a single document.
#[utoipa::path(
    post,
    path = "/",
    request_body = ConvertRequest,
    responses(
        (status = 200, description = "Conversion successful", body = ConvertResponse),
        (status = 400, description = "Bad request (invalid base64)"),
        (status = 401, description = "Unauthorized — missing or invalid X-API-KEY"),
        (status = 422, description = "Pandoc conversion error"),
        (status = 503, description = "Pandoc binary unavailable"),
    ),
    security(("api_key" = [])),
    tag = "Convert",
)]
pub async fn convert(
    Json(req): Json<ConvertRequest>,
) -> Result<Json<ConvertResponse>, AppError> {
    let output = pandoc::convert(&req).await?;
    Ok(Json(ConvertResponse { output }))
}
