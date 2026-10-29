//! Fixed public HTTPS request. No account, user URL, cookies or request body.
use nanfeng_market_data::{ECB_URL, MAX_XML_BYTES};
use reqwest::{blocking::Client, header, redirect::Policy};
use std::{io::Read, time::Duration};

fn validate_headers(
    status: u16,
    content_type: &str,
    encoding: &str,
    length: Option<u64>,
) -> Result<(), String> {
    if status != 200 {
        return Err(format!("ECB 返回 HTTP {status}，旧记录保留。"));
    }
    let media = content_type.split(';').next().unwrap_or("").trim();
    if !media.eq_ignore_ascii_case("text/xml") && !media.eq_ignore_ascii_case("application/xml") {
        return Err("ECB 响应类型不是 XML。".into());
    }
    if !encoding.is_empty() && !encoding.eq_ignore_ascii_case("identity") {
        return Err("ECB 返回未支持的压缩内容。".into());
    }
    if length.is_some_and(|n| n == 0 || n > MAX_XML_BYTES as u64) {
        return Err("ECB 响应大小超出允许范围。".into());
    }
    Ok(())
}
fn bounded_body(input: impl Read) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    input
        .take(MAX_XML_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "ECB 响应读取失败，旧记录保留。")?;
    if bytes.is_empty() || bytes.len() > MAX_XML_BYTES {
        return Err("ECB 响应为空或超过 64 KiB。".into());
    }
    Ok(bytes)
}
pub fn read_response(
    status: u16,
    content_type: &str,
    encoding: &str,
    length: Option<u64>,
    input: impl Read,
) -> Result<Vec<u8>, String> {
    validate_headers(status, content_type, encoding, length)?;
    let bytes = bounded_body(input)?;
    if length.is_some_and(|length| length != bytes.len() as u64) {
        return Err("ECB 响应长度与声明不符。".into());
    }
    Ok(bytes)
}
pub fn fetch() -> Result<Vec<u8>, String> {
    let client = Client::builder()
        .use_native_tls()
        .https_only(true)
        .redirect(Policy::none())
        .timeout(Duration::from_secs(15))
        .connect_timeout(Duration::from_secs(5))
        .user_agent("NanfengZhitou/0.1 reference-probe")
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .no_zstd()
        .build()
        .map_err(|_| "无法建立系统 TLS 客户端。")?;
    let response = client
        .get(ECB_URL)
        .header(header::ACCEPT, "application/xml,text/xml")
        .header(header::ACCEPT_ENCODING, "identity")
        .send()
        .map_err(|e| {
            if e.is_timeout() {
                "ECB 请求超时，旧记录保留。"
            } else {
                "ECB HTTPS 连接失败，请检查网络和系统证书；旧记录保留。"
            }
            .to_owned()
        })?;
    let string_header = |name| {
        response
            .headers()
            .get(name)
            .map(|value| {
                value
                    .to_str()
                    .map_err(|_| "ECB 响应头编码无效。".to_owned())
            })
            .transpose()
            .map(|value| value.unwrap_or(""))
    };
    let media = string_header(header::CONTENT_TYPE)?.to_owned();
    let encoding = string_header(header::CONTENT_ENCODING)?.to_owned();
    read_response(
        response.status().as_u16(),
        &media,
        &encoding,
        response.content_length(),
        response,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_bounded_successful_xml_responses_are_admitted() {
        assert_eq!(
            read_response(200, "text/xml; charset=UTF-8", "", Some(6), &b"<xml/>"[..]).unwrap(),
            b"<xml/>"
        );
        for (status, media, encoding, length) in [
            (302, "text/xml", "", Some(128)),
            (429, "text/xml", "", Some(128)),
            (200, "text/html", "", Some(128)),
            (200, "text/xml", "gzip", None),
            (200, "text/xml", "", Some(65_537)),
        ] {
            assert!(read_response(status, media, encoding, length, &b"<xml/>"[..]).is_err());
        }
        assert!(read_response(200, "text/xml", "", None, std::io::repeat(b'x')).is_err());
        assert!(read_response(200, "text/xml", "", None, &[][..]).is_err());
        assert!(read_response(200, "text/xml", "", Some(30), &b"<xml/>"[..]).is_err());
    }
}
