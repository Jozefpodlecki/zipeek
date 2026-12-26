use std::io::{BufRead, BufReader, Error as IoError, ErrorKind, Read};
use std::str::from_utf8;

use super::*;

const MAX_CHUNK_METADATA: usize = 64 * 1024;

#[derive(Clone, Copy)]
enum BodyFraming {
    Empty,
    Length(usize),
    Chunked,
    Close,
}

struct ResponseHead {
    status: u16,
    framing: BodyFraming,
}

fn body_error(error: IoError) -> HttpError {
    if error.kind() == ErrorKind::UnexpectedEof {
        HttpError::Invalid("Incomplete native HTTP response".into())
    } else {
        HttpError::Io(error)
    }
}

fn bounded_line(reader: &mut impl BufRead, budget: &mut usize) -> Result<Vec<u8>, HttpError> {
    let mut line = Vec::new();
    loop {
        let bytes = reader.fill_buf().map_err(body_error)?;
        if bytes.is_empty() {
            return Err("Incomplete native HTTP line".into());
        }
        let end = bytes.iter().position(|byte| *byte == b'\n');
        let count = end.map_or(bytes.len(), |index| index + 1);
        if count > *budget {
            return Err("Native HTTP framing exceeds its size limit".into());
        }
        line.extend_from_slice(&bytes[..count]);
        reader.consume(count);
        *budget -= count;
        if end.is_some() {
            if !line.ends_with(b"\r\n") {
                return Err("Invalid native HTTP line ending".into());
            }
            line.truncate(line.len() - 2);
            return Ok(line);
        }
    }
}

impl ResponseHead {
    fn read(reader: &mut impl BufRead) -> Result<Self, HttpError> {
        let mut budget = MAX_HEADERS;
        let line = bounded_line(reader, &mut budget)?;
        let status_line = from_utf8(&line).map_err(|_| "Invalid native response status")?;
        let mut parts = status_line.split_whitespace();
        if !matches!(parts.next(), Some("HTTP/1.0" | "HTTP/1.1")) {
            return Err("Unsupported native HTTP version".into());
        }
        let status = parts
            .next()
            .and_then(|part| part.parse::<u16>().ok())
            .filter(|code| (200..=599).contains(code))
            .ok_or("Invalid native response status")?;
        let mut length = None;
        let mut chunked = false;
        loop {
            let line = bounded_line(reader, &mut budget)?;
            if line.is_empty() {
                break;
            }
            let text = from_utf8(&line).map_err(|_| "Invalid native response header")?;
            let (name, value) = text.split_once(':').ok_or("Malformed native HTTP header")?;
            if name.is_empty()
                || name
                    .bytes()
                    .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
            {
                return Err("Invalid native HTTP header name".into());
            }
            if name.eq_ignore_ascii_case("content-length") {
                if length.is_some() {
                    return Err("Duplicate content length".into());
                }
                length = Some(
                    value
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| "Invalid content length")?,
                );
            } else if name.eq_ignore_ascii_case("transfer-encoding") {
                if chunked || !value.trim().eq_ignore_ascii_case("chunked") {
                    return Err("Unsupported transfer encoding".into());
                }
                chunked = true;
            }
        }
        if chunked && length.is_some() {
            return Err("Conflicting HTTP body framing".into());
        }
        let framing = if matches!(status, 204 | 304) {
            BodyFraming::Empty
        } else if chunked {
            BodyFraming::Chunked
        } else if let Some(length) = length {
            BodyFraming::Length(length)
        } else {
            BodyFraming::Close
        };
        Ok(Self { status, framing })
    }
}

fn append_exact(
    reader: &mut impl Read,
    body: &mut Vec<u8>,
    size: usize,
    max_body: usize,
) -> Result<(), HttpError> {
    if size > max_body.saturating_sub(body.len()) {
        return Err("Native response exceeds size limit".into());
    }
    let start = body.len();
    body.resize(start + size, 0);
    reader.read_exact(&mut body[start..]).map_err(body_error)
}

fn read_chunked(reader: &mut impl BufRead, max_body: usize) -> Result<Vec<u8>, HttpError> {
    let mut body = Vec::new();
    let mut budget = MAX_CHUNK_METADATA;
    loop {
        let line = bounded_line(reader, &mut budget)?;
        let size = from_utf8(&line)
            .ok()
            .and_then(|part| usize::from_str_radix(part.split(';').next()?.trim(), 16).ok())
            .ok_or("Malformed chunk length")?;
        if size == 0 {
            loop {
                let trailer = bounded_line(reader, &mut budget)?;
                if trailer.is_empty() {
                    return Ok(body);
                }
                if !trailer.contains(&b':') {
                    return Err("Malformed native HTTP trailer".into());
                }
            }
        }
        append_exact(reader, &mut body, size, max_body)?;
        if !bounded_line(reader, &mut budget)?.is_empty() {
            return Err("Malformed chunk terminator".into());
        }
    }
}

pub(super) fn read_response(reader: impl Read, max_body: usize) -> Result<HttpResponse, HttpError> {
    let mut reader = BufReader::new(reader);
    let head = ResponseHead::read(&mut reader)?;
    let body = match head.framing {
        BodyFraming::Empty => Vec::new(),
        BodyFraming::Length(length) => {
            let mut body = Vec::new();
            append_exact(&mut reader, &mut body, length, max_body)?;
            body
        }
        BodyFraming::Chunked => read_chunked(&mut reader, max_body)?,
        BodyFraming::Close => {
            let mut body = Vec::new();
            reader
                .take(max_body.saturating_add(1) as u64)
                .read_to_end(&mut body)
                .map_err(body_error)?;
            if body.len() > max_body {
                return Err("Native response exceeds size limit".into());
            }
            body
        }
    };
    Ok(HttpResponse {
        status: head.status,
        body,
    })
}
