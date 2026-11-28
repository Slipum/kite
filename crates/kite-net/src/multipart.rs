use std::path::Path;

use reqwest::multipart::{Form, Part};

use crate::error::NetError;

/// Builds a multipart form from lines `name=value` or `name=@path/to/file`.
/// Empty lines are skipped.
pub async fn build_form(content: &str) -> Result<Form, NetError> {
    let mut form = Form::new();
    for line in content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let (name, value) = line.split_once('=').ok_or_else(|| {
            NetError::InvalidBody(format!("multipart line `{line}` is not name=value"))
        })?;
        form = form.part(name.trim().to_owned(), build_part(value.trim()).await?);
    }
    Ok(form)
}

async fn build_part(value: &str) -> Result<Part, NetError> {
    let Some(path) = value.strip_prefix('@') else {
        return Ok(Part::text(value.to_owned()));
    };
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|error| NetError::InvalidBody(format!("cannot read file `{path}`: {error}")))?;
    let file_name = Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Part::bytes(bytes).file_name(file_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn builds_text_parts_and_skips_empty_lines() {
        assert!(build_form("a=1\n\n b = 2 \n").await.is_ok());
    }

    #[tokio::test]
    async fn rejects_line_without_equals_sign() {
        let result = build_form("just text").await;
        assert!(matches!(result, Err(NetError::InvalidBody(_))));
    }

    #[tokio::test]
    async fn rejects_missing_file() {
        let result = build_form("f=@/definitely/not/here.txt").await;
        assert!(matches!(result, Err(NetError::InvalidBody(_))));
    }
}
