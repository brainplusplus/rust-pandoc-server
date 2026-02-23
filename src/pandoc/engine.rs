use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use tokio::process::Command;
use tokio::io::AsyncWriteExt;

use crate::api::models::{ConvertRequest, is_binary_format};
use crate::error::PandocError;

/// Converts a document using the pandoc binary as an async subprocess.
pub async fn convert(req: &ConvertRequest) -> Result<String, PandocError> {
    let from = req.from.as_deref().unwrap_or("markdown");
    let to   = req.to.as_deref().unwrap_or("html");

    let mut args: Vec<String> = vec![
        "--from".into(), from.into(),
        "--to".into(), to.into(),
    ];

    if req.standalone.unwrap_or(false) {
        args.push("--standalone".into());
    }
    if let Some(ref tpl) = req.template {
        args.push("--template".into());
        args.push(tpl.clone());
    }
    if let Some(ref wrap) = req.wrap {
        args.push(format!("--wrap={wrap}"));
    }
    if let Some(cols) = req.columns {
        args.push(format!("--columns={cols}"));
    }
    if req.table_of_contents.unwrap_or(false) {
        args.push("--table-of-contents".into());
    }
    if let Some(depth) = req.toc_depth {
        args.push(format!("--toc-depth={depth}"));
    }
    if req.embed_resources.unwrap_or(false) {
        args.push("--embed-resources".into());
    }
    if let Some(ref hl) = req.syntax_highlighting {
        args.push(format!("--highlight-style={hl}"));
    }
    if let Some(shift) = req.shift_heading_level_by {
        args.push(format!("--shift-heading-level-by={shift}"));
    }
    if let Some(tab) = req.tab_stop {
        args.push(format!("--tab-stop={tab}"));
    }
    if let Some(ref tc) = req.track_changes {
        args.push(format!("--track-changes={tc}"));
    }
    if let Some(ref meta) = req.metadata {
        for (k, v) in meta {
            args.push(format!("--metadata={k}:{v}"));
        }
    }
    if let Some(ref vars) = req.variables {
        for (k, v) in vars {
            args.push(format!("--variable={k}:{v}"));
        }
    }

    // Binary input formats require base64-decode before piping
    let stdin_bytes: Vec<u8> = if is_binary_format(from) {
        BASE64.decode(req.text.trim())?
    } else {
        req.text.as_bytes().to_vec()
    };

    let mut child = Command::new("pandoc")
        .args(&args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(&stdin_bytes).await?;
    }

    let output = child.wait_with_output().await?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(PandocError::ConversionFailed(stderr));
    }

    // Binary output formats: base64-encode the result for JSON transport
    let result = if is_binary_format(to) {
        BASE64.encode(&output.stdout)
    } else {
        String::from_utf8_lossy(&output.stdout).to_string()
    };

    Ok(result)
}

/// Returns the first line of `pandoc --version` (e.g. "pandoc 3.6.1").
pub async fn version() -> Result<String, PandocError> {
    let output = Command::new("pandoc").arg("--version").output().await?;
    let full = String::from_utf8_lossy(&output.stdout);
    Ok(full.lines().next().unwrap_or("").to_string())
}
