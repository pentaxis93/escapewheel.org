use std::{fs::File, io};

use axum::body::Body;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

pub fn byte_range(value: &str, length: u64) -> Option<(u64, u64)> {
    let (begin, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    if length == 0
        || !begin
            .bytes()
            .chain(end.bytes())
            .all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    if begin.is_empty() {
        let suffix: u64 = end.parse().ok()?;
        return (suffix > 0).then_some((length.saturating_sub(suffix), length - 1));
    }
    let begin = begin.parse().ok()?;
    let end = if end.is_empty() {
        length - 1
    } else {
        end.parse::<u64>().ok()?.min(length - 1)
    };
    (begin <= end).then_some((begin, end))
}

pub(crate) async fn video(file: File, headers: &HeaderMap, head: bool) -> io::Result<Response> {
    let length = file.metadata()?.len();
    let mut response = Response::new(Body::empty());
    let (start, size) = if let Some(value) = headers
        .get(header::RANGE)
        .filter(|_| !head && !headers.contains_key(header::IF_RANGE))
    {
        let single = headers.get_all(header::RANGE).iter().count() == 1;
        let Some((start, end)) = value
            .to_str()
            .ok()
            .filter(|_| single)
            .and_then(|v| byte_range(v, length))
        else {
            return Ok((
                StatusCode::RANGE_NOT_SATISFIABLE,
                [(header::CONTENT_RANGE, format!("bytes */{length}"))],
            )
                .into_response());
        };
        *response.status_mut() = StatusCode::PARTIAL_CONTENT;
        response.headers_mut().insert(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{length}")
                .parse()
                .expect("byte range"),
        );
        (start, end - start + 1)
    } else {
        (0, length)
    };
    response
        .headers_mut()
        .insert(header::ACCEPT_RANGES, "bytes".parse().unwrap());
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, "video/mp4".parse().unwrap());
    response
        .headers_mut()
        .insert(header::CONTENT_LENGTH, size.into());
    if !head {
        let mut file = tokio::fs::File::from_std(file);
        file.seek(io::SeekFrom::Start(start)).await?;
        *response.body_mut() = Body::from_stream(ReaderStream::new(file.take(size)));
    }
    Ok(response)
}
