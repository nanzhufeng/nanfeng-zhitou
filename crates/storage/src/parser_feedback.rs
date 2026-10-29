//! Default feedback contains locations only. Exact legacy text is used solely to
//! validate immutable pre-fix records, never as outward feedback.
use serde::de::DeserializeOwned;

pub(crate) fn readback(error: serde_json::Error) -> String {
    format!("历史记录格式无效：第{}行，第{}列；请核对资料库完整性，原记录未修改。", error.line(), error.column())
}

// Deserialization from a stored Value has lost the source positions. Do not
// echo its field value or invent line/column zero as a meaningful location.
pub(crate) fn readback_value(_: serde_json::Error) -> String {
    "历史记录字段格式无效；请核对资料库完整性，原记录未修改。".into()
}

pub(crate) fn safe<T: DeserializeOwned>(raw: &[u8], label: &str) -> Option<Vec<String>> {
    serde_json::from_slice::<T>(raw).err().map(|e| vec![format!("{label}：第{}行，第{}列；请核对字段类型与格式。", e.line(), e.column())])
}

pub(crate) fn matches<T: DeserializeOwned>(raw: &[u8], stored: &[String], expected: &[String], legacy_prefix: &str) -> bool {
    stored == expected || serde_json::from_slice::<T>(raw).err().is_some_and(|e| stored == [format!("{legacy_prefix}{e}")])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_match_requires_exact_typed_error_and_rejects_forged_feedback() {
        let raw = br#""synthetic-private""#;
        let expected = safe::<u64>(raw,"解析失败").unwrap();
        let old = vec![format!("旧：{}",serde_json::from_slice::<u64>(raw).unwrap_err())];
        assert!(matches::<u64>(raw,&old,&expected,"旧："));
        assert!(matches::<u64>(raw,&expected,&expected,"旧："));
        assert!(!matches::<u64>(raw,&["旧：伪造内容".into()],&expected,"旧："));
        assert!(!matches::<u64>(b"42",&old,&[],"旧："));
        assert!(!expected.join("").contains("synthetic-private"));
    }
}
