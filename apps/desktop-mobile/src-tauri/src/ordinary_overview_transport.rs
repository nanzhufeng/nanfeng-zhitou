//! Lossless IPC encoding only; Store facts and validation remain unchanged.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::collections::HashMap;

pub(crate) fn encode(mut value: Value) -> Result<Value, String> {
    let mut indices: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut documents = Vec::new();
    // Only these two original-fact collections contain archived source bytes.
    // Do not rewrite evidence, identifiers, hashes, scopes or computed results.
    for path in ["/research_view/facts", "/valuation_view/research"] {
        if let Some(rows) = value.pointer_mut(path).and_then(Value::as_array_mut) {
            for row in rows {
                if row["kind"] != "original" { continue; }
                let document = row.pointer_mut("/fact/document")
                    .ok_or("普通资料原件传输无法核对")?;
                let bytes: Vec<u8> = serde_json::from_value(document.take())
                    .map_err(|_| "普通资料原件字节无法核对")?;
                let index = if let Some(index) = indices.get(&bytes) { *index } else {
                    let index = documents.len();
                    documents.push(STANDARD.encode(&bytes));
                    indices.insert(bytes, index);
                    index
                };
                *document = json!({"document_index":index});
            }
        }
    }
    if documents.is_empty() { return Ok(value); }
    Ok(json!({"ordinary_overview_transport":"documents-base64-v1", "documents":documents, "overview":value}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde_json::json;

    #[test]
    fn original_documents_cross_ipc_once_without_losing_bytes_or_metadata() {
        let bytes: Vec<u8> = (0..=255).cycle().take(8192).collect();
        let original = json!({"kind":"original","fact":{"id":"first","scope":{"owner":"guest"},"document":bytes,"document_sha256":"unchanged"}});
        let input = json!({"research_view":{"facts":[original]},"valuation_view":{"research":[original]},"cash_view":{"snapshots":[]}});
        let encoded = encode(input.clone()).unwrap();
        assert_eq!(encoded["ordinary_overview_transport"], "documents-base64-v1");
        assert_eq!(encoded["documents"].as_array().unwrap().len(), 1);
        let decoded = STANDARD.decode(encoded["documents"][0].as_str().unwrap()).unwrap();
        assert_eq!(decoded, bytes);
        let mut restored = encoded["overview"].clone();
        restored["research_view"]["facts"][0]["fact"]["document"] = json!(decoded);
        restored["valuation_view"]["research"][0]["fact"]["document"] = json!(decoded);
        assert_eq!(restored, input);
        assert!(serde_json::to_vec(&encoded).unwrap().len() < serde_json::to_vec(&input).unwrap().len() / 3);
        if let (Ok(source), Ok(output)) = (std::env::var("NANFENG_NATIVE_FINANCIAL_RECEIPT"), std::env::var("NANFENG_COMPACT_FINANCIAL_RECEIPT")) {
            let raw: Value = serde_json::from_slice(&std::fs::read(source).unwrap()).unwrap();
            std::fs::write(output, serde_json::to_vec(&encode(raw).unwrap()).unwrap()).unwrap();
        }
    }

    #[test]
    fn different_bytes_never_share_a_reference_even_with_the_same_declared_hash() {
        let input = json!({"research_view":{"facts":[
            {"kind":"original","fact":{"document":[0,255],"document_sha256":"same"}},
            {"kind":"original","fact":{"document":[0,254],"document_sha256":"same"}}
        ]}});
        let result = encode(input).unwrap();
        assert_eq!(result["documents"].as_array().unwrap().len(), 2);
        assert_ne!(result["overview"]["research_view"]["facts"][0]["fact"]["document"], result["overview"]["research_view"]["facts"][1]["fact"]["document"]);
        assert!(encode(json!({"research_view":{"facts":[{"kind":"original","fact":{"document":[256]}}]}})).is_err());
        let empty = json!({"research_error":"unavailable", "cash_capture_allowed":false});
        assert_eq!(encode(empty.clone()).unwrap(), empty);
    }
}
