//! HTTP/1.1 as it is written to and read from the target.

use ports_model::{HttpRequest, HttpResponse, Method, NetworkError};

/// The bytes of `request`. A path or header that could split the message is not written.
pub fn encode(request: &HttpRequest) -> Result<Vec<u8>, NetworkError> {
    if !request.path.starts_with('/') || request.path.bytes().any(is_unsafe_in_target) {
        return Err(NetworkError::InvalidRequest);
    }
    let method = match request.method {
        Method::Get => "GET",
        Method::Post => "POST",
    };
    let mut head = format!(
        "{method} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nContent-Length: {}\r\n",
        request.path,
        request.address,
        request.body.len()
    );
    for (name, value) in &request.headers {
        let reserved = ["host", "connection", "content-length", "transfer-encoding"]
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved));
        let name_ok = !name.is_empty() && name.bytes().all(is_token_byte);
        let value_ok = !value.bytes().any(|byte| byte.is_ascii_control());
        if reserved || !name_ok || !value_ok {
            return Err(NetworkError::InvalidRequest);
        }
        head.push_str(name);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    let mut message = head.into_bytes();
    message.extend_from_slice(&request.body);
    Ok(message)
}

/// Reads a whole answer that the target has finished sending.
pub fn decode(raw: &[u8]) -> Result<HttpResponse, NetworkError> {
    let head_end = find(raw, b"\r\n\r\n").ok_or(NetworkError::Malformed)?;
    let (head, rest) = raw.split_at(head_end);
    let body = rest.get(4..).ok_or(NetworkError::Malformed)?;
    let head = std::str::from_utf8(head).map_err(|_| NetworkError::Malformed)?;

    let mut lines = head.split("\r\n");
    let status = parse_status(lines.next().ok_or(NetworkError::Malformed)?)?;
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(NetworkError::Malformed)?;
        headers.push((name.trim().to_owned(), value.trim().to_owned()));
    }

    let header = |wanted: &str| {
        headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(wanted))
            .map(|(_, value)| value.as_str())
    };
    let body = if header("transfer-encoding")
        .is_some_and(|value| value.to_ascii_lowercase().contains("chunked"))
    {
        decode_chunked(body)?
    } else if let Some(length) = header("content-length") {
        let length: usize = length.parse().map_err(|_| NetworkError::Malformed)?;
        body.get(..length).ok_or(NetworkError::Malformed)?.to_vec()
    } else {
        body.to_vec()
    };
    Ok(HttpResponse {
        status,
        headers,
        body,
    })
}

fn parse_status(line: &str) -> Result<u16, NetworkError> {
    let mut parts = line.split_whitespace();
    let version = parts.next().ok_or(NetworkError::Malformed)?;
    if !version.starts_with("HTTP/1.") {
        return Err(NetworkError::Malformed);
    }
    parts
        .next()
        .and_then(|code| code.parse().ok())
        .ok_or(NetworkError::Malformed)
}

fn decode_chunked(mut rest: &[u8]) -> Result<Vec<u8>, NetworkError> {
    let mut body = Vec::new();
    loop {
        let line_end = find(rest, b"\r\n").ok_or(NetworkError::Malformed)?;
        let (size_line, after) = rest.split_at(line_end);
        let size_line = std::str::from_utf8(size_line).map_err(|_| NetworkError::Malformed)?;
        let size_text = size_line.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_text, 16).map_err(|_| NetworkError::Malformed)?;
        rest = after.get(2..).ok_or(NetworkError::Malformed)?;
        if size == 0 {
            // The last chunk must be complete: nothing may be cut off after it.
            return if rest.starts_with(b"\r\n") || find(rest, b"\r\n\r\n").is_some() {
                Ok(body)
            } else {
                Err(NetworkError::Malformed)
            };
        }
        body.extend_from_slice(rest.get(..size).ok_or(NetworkError::Malformed)?);
        rest = rest.get(size..).ok_or(NetworkError::Malformed)?;
        rest = rest.strip_prefix(b"\r\n").ok_or(NetworkError::Malformed)?;
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn is_unsafe_in_target(byte: u8) -> bool {
    byte.is_ascii_control() || byte == b' '
}

/// A byte allowed in a header name (RFC 9110 token).
fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}
