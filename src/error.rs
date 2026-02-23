use thiserror::Error;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};

use crate::api::models::ErrorResponse;

/// All pandoc subprocess errors.
#[derive(Debug, Error)]
pub enum PandocError {
    #[error("pandoc binary not found or failed to spawn: {0}")]
    SpawnFailed(#[from] std::io::Error),

    #[error("pandoc conversion failed: {0}")]
    ConversionFailed(String),

    #[error("invalid base64 input: {0}")]
    Base64Decode(#[from] base64::DecodeError),
}

/// Wraps PandocError into an axum HTTP response.
pub struct AppError(pub PandocError);

impl From<PandocError> for AppError {
    fn from(e: PandocError) -> Self {
        Self(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            PandocError::SpawnFailed(_) => StatusCode::SERVICE_UNAVAILABLE,
            PandocError::ConversionFailed(_) => StatusCode::UNPROCESSABLE_ENTITY,
            PandocError::Base64Decode(_) => StatusCode::BAD_REQUEST,
        };
        (status, Json(ErrorResponse::new(self.0.to_string()))).into_response()
    }
}
