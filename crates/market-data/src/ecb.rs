use crate::{ECB_URL, MAX_XML_BYTES, ReferenceObservation, ReferenceRate};
use chrono::{DateTime, NaiveDate};
use quick_xml::{NsReader, events::Event, name::ResolveResult};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const GESMES: &[u8] = b"http://www.gesmes.org/xml/2002-08-01";
const FX: &[u8] = b"http://www.ecb.int/vocabulary/2002-08-01/eurofxref";
#[derive(Clone, Copy, PartialEq)]
enum Node {
    Envelope,
    Subject,
    Sender,
    Name,
    Container,
    Day,
    Rate,
}
fn invalid() -> String {
    "ECB 响应不符合已验证的日参考汇率格式。".into()
}

pub fn parse_ecb(raw: &[u8], fetched_at: &str) -> Result<ReferenceObservation, String> {
    if raw.is_empty() || raw.len() > MAX_XML_BYTES {
        return Err("ECB 响应为空或超过 64 KiB。".into());
    }
    let text = std::str::from_utf8(raw).map_err(|_| "ECB 响应不是 UTF-8。")?;
    let fetched = DateTime::parse_from_rfc3339(fetched_at).map_err(|_| "抓取时间无效。")?;
    if !fetched_at.ends_with('Z') {
        return Err("抓取时间必须是 UTC。".into());
    }
    let mut reader = NsReader::from_str(text);
    let mut stack = Vec::new();
    let mut roots = 0;
    let mut containers = 0;
    let mut dates = Vec::new();
    let mut rates = BTreeMap::new();
    let mut declaration = false;
    loop {
        let (namespace, event) = reader.read_resolved_event().map_err(|_| invalid())?;
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::Start(element) | Event::Empty(element) => {
                let namespace = match namespace {
                    ResolveResult::Bound(ns) => ns.0,
                    _ => return Err(invalid()),
                };
                let local = element.local_name();
                let node = match (stack.last(), namespace, local.as_ref()) {
                    (None, GESMES, b"Envelope") if roots == 0 => {
                        roots += 1;
                        Node::Envelope
                    }
                    (Some(Node::Envelope), GESMES, b"subject") => Node::Subject,
                    (Some(Node::Envelope), GESMES, b"Sender") => Node::Sender,
                    (Some(Node::Sender), GESMES, b"name") => Node::Name,
                    (Some(Node::Envelope), FX, b"Cube") if containers == 0 => {
                        containers += 1;
                        Node::Container
                    }
                    (Some(Node::Container), FX, b"Cube") if dates.is_empty() => Node::Day,
                    (Some(Node::Day), FX, b"Cube") => Node::Rate,
                    _ => return Err(invalid()),
                };
                let mut attrs = BTreeMap::new();
                for attr in element.attributes() {
                    let attr = attr.map_err(|_| invalid())?;
                    if attr.key.as_ref() == b"xmlns" || attr.key.as_ref().starts_with(b"xmlns:") {
                        continue;
                    }
                    let key = std::str::from_utf8(attr.key.as_ref())
                        .map_err(|_| invalid())?
                        .to_owned();
                    let value = attr
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|_| invalid())?
                        .into_owned();
                    if attrs.insert(key, value).is_some() {
                        return Err(invalid());
                    }
                }
                match node {
                    Node::Day => {
                        if attrs.len() != 1 {
                            return Err(invalid());
                        }
                        let day = attrs.remove("time").ok_or_else(invalid)?;
                        let date =
                            NaiveDate::parse_from_str(&day, "%Y-%m-%d").map_err(|_| invalid())?;
                        if date.to_string() != day || day.len() != 10 || date > fetched.date_naive()
                        {
                            return Err("ECB 来源日期无效或晚于抓取日期。".into());
                        }
                        dates.push(day);
                    }
                    Node::Rate => {
                        if attrs.len() != 2 || rates.len() >= 64 {
                            return Err(invalid());
                        }
                        let currency = attrs.remove("currency").ok_or_else(invalid)?;
                        let source_text = attrs.remove("rate").ok_or_else(invalid)?;
                        if currency.len() != 3
                            || !currency.bytes().all(|b| b.is_ascii_uppercase())
                            || currency == "EUR"
                        {
                            return Err(invalid());
                        }
                        let value: nanfeng_core::decimal::DecimalValue = source_text
                            .parse()
                            .map_err(|_| "ECB 汇率超出精确十进制范围。")?;
                        if source_text.starts_with('-') || value.to_string() == "0" {
                            return Err("ECB 参考汇率必须大于零。".into());
                        }
                        if rates
                            .insert(currency, ReferenceRate { value, source_text })
                            .is_some()
                        {
                            return Err("ECB 响应包含重复币种。".into());
                        }
                    }
                    _ if !attrs.is_empty() => return Err(invalid()),
                    _ => {}
                }
                if !empty {
                    stack.push(node);
                }
            }
            Event::End(_) => {
                stack.pop().ok_or_else(invalid)?;
            }
            Event::Text(value) => {
                if !matches!(stack.last(), Some(Node::Subject | Node::Name))
                    && !value.as_ref().iter().all(u8::is_ascii_whitespace)
                {
                    return Err(invalid());
                }
            }
            Event::Comment(_) => {}
            Event::Decl(value) if roots == 0 && !declaration => {
                declaration = true;
                if value.version().map_err(|_| invalid())?.as_ref() != b"1.0" {
                    return Err(invalid());
                }
                if let Some(encoding) = value.encoding()
                    && !encoding
                        .map_err(|_| invalid())?
                        .eq_ignore_ascii_case(b"UTF-8")
                {
                    return Err("只支持 UTF-8 XML。".into());
                }
            }
            Event::Eof => break,
            // No DTD, processing instructions, CDATA or entity expansion.
            _ => return Err(invalid()),
        }
    }
    if roots != 1 || !stack.is_empty() || dates.len() != 1 || rates.is_empty() {
        return Err(invalid());
    }
    Ok(ReferenceObservation {
        schema_version: 1,
        source_id: "ecb-eurofxref-daily-v1".into(),
        source_url: ECB_URL.into(),
        usage: "reference_only".into(),
        quote_convention: "quote_per_base".into(),
        base: "EUR".into(),
        provider_date: dates.remove(0),
        published_at: None,
        fetched_at: fetched_at.into(),
        raw_sha256: format!("{:x}", Sha256::digest(raw)),
        rates,
    })
}
