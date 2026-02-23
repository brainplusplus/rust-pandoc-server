use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Binary input formats — text field must be base64-encoded.
const BINARY_FORMATS: &[&str] = &["docx", "odt", "epub", "pptx", "xlsx"];

pub fn is_binary_format(fmt: &str) -> bool {
    // Strip pandoc extensions (e.g. "docx+styles") before checking
    BINARY_FORMATS.contains(&fmt.split('+').next().unwrap_or(fmt))
}

/// Request body for `POST /` and `POST /batch`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConvertRequest {
    /// Document content. For binary formats (docx, epub, etc.) provide base64.
    pub text: String,
    /// Input format (e.g. "markdown", "docx"). Defaults to "markdown".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Output format (e.g. "html", "pdf"). Defaults to "html".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Produce standalone document (with header/footer).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standalone: Option<bool>,
    /// Custom document template string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Template variables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<HashMap<String, String>>,
    /// String-valued metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// Text wrap mode: "auto" | "preserve" | "none".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<String>,
    /// Column width for text wrapping.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    /// Include a table of contents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_of_contents: Option<bool>,
    /// Depth of TOC sections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toc_depth: Option<u32>,
    /// Embed images/resources as data URIs (HTML output only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed_resources: Option<bool>,
    /// Syntax highlighting style.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syntax_highlighting: Option<String>,
    /// Shift all heading levels by N.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift_heading_level_by: Option<i32>,
    /// Tab stop width in spaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_stop: Option<u32>,
    /// Track-changes handling for docx: "accept" | "reject" | "all".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_changes: Option<String>,
    /// Auxiliary files as filename → base64 content map.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<HashMap<String, String>>,
}

/// Successful conversion response.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ConvertResponse {
    /// Converted document. Binary outputs are base64-encoded.
    pub output: String,
}

/// Response for `GET /babelmark`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct BabelmarkResponse {
    /// Rendered HTML output.
    pub html: String,
    /// Pandoc version string.
    pub version: String,
}

/// Generic API error body.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
}

impl ErrorResponse {
    pub fn new(msg: impl Into<String>) -> Self {
        Self { error: msg.into() }
    }
}
