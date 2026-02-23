use axum::{http::header, response::{IntoResponse, Response}};

use crate::{error::AppError, pandoc};

/// GET /version — Returns the running pandoc version. Public endpoint.
#[utoipa::path(
    get,
    path = "/version",
    responses(
        (status = 200, description = "Pandoc version string (plain text)"),
    ),
    tag = "Info",
)]
pub async fn version() -> Result<Response, AppError> {
    let ver: String = pandoc::version().await?;
    let resp = (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        ver,
    )
        .into_response();
    Ok(resp)
}
