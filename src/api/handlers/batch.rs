use axum::response::Json;
use futures::future::join_all;

use crate::{
    api::models::{ConvertRequest, ConvertResponse},
    error::AppError,
    pandoc,
};

/// POST /batch — Convert multiple documents concurrently.
#[utoipa::path(
    post,
    path = "/batch",
    request_body(content = Vec<ConvertRequest>, description = "Array of conversion requests"),
    responses(
        (status = 200, description = "All conversions completed", body = Vec<ConvertResponse>),
        (status = 401, description = "Unauthorized — missing or invalid X-API-KEY"),
        (status = 422, description = "One or more conversions failed"),
    ),
    security(("api_key" = [])),
    tag = "Convert",
)]
pub async fn batch(
    Json(requests): Json<Vec<ConvertRequest>>,
) -> Result<Json<Vec<ConvertResponse>>, AppError> {
    let tasks = requests.iter().map(|req| pandoc::convert(req));
    let results = join_all(tasks).await;

    let responses = results
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|output| ConvertResponse { output })
        .collect();

    Ok(Json(responses))
}
