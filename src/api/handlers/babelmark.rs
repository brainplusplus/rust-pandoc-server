use axum::{extract::Query, response::Json};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{
    api::models::{BabelmarkResponse, ConvertRequest},
    error::AppError,
    pandoc,
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct BabelmarkParams {
    /// Text to convert (required).
    pub text: String,
    /// Input format. Defaults to "markdown".
    #[serde(default = "default_from")]
    pub from: String,
    /// Output format. Defaults to "html".
    #[serde(default = "default_to")]
    pub to: String,
    /// Produce standalone document.
    #[serde(default)]
    pub standalone: bool,
}

fn default_from() -> String { "markdown".into() }
fn default_to()   -> String { "html".into() }

/// GET /babelmark — Babelmark-compatible endpoint. Public endpoint.
#[utoipa::path(
    get,
    path = "/babelmark",
    params(BabelmarkParams),
    responses(
        (status = 200, description = "Babelmark result", body = BabelmarkResponse),
        (status = 422, description = "Conversion error"),
    ),
    tag = "Info",
)]
pub async fn babelmark(
    Query(params): Query<BabelmarkParams>,
) -> Result<Json<BabelmarkResponse>, AppError> {
    let req = ConvertRequest {
        text: params.text,
        from: Some(params.from),
        to: Some(params.to),
        standalone: Some(params.standalone),
        template: None, variables: None, metadata: None,
        wrap: None, columns: None, table_of_contents: None,
        toc_depth: None, embed_resources: None, syntax_highlighting: None,
        shift_heading_level_by: None, tab_stop: None,
        track_changes: None, files: None,
    };

    let html: String = pandoc::convert(&req).await?;
    let version: String = pandoc::version().await?;

    Ok(Json(BabelmarkResponse { html, version }))
}
