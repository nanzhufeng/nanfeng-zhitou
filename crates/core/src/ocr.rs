//! OCR evidence and explicit human review. No financial inference or ledger writes.
use serde::{Deserialize, Serialize};

pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
pub const MAX_TEXT_BYTES: usize = 200_000;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OcrLine {
    pub text: String,
    /// Axis-aligned pixels in the oriented, downsampled image.
    pub bounds: Option<[i32; 4]>,
    /// Engine score, not probability of a correct financial record.
    pub confidence: Option<f32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OcrEvidence {
    pub source: String,
    pub mime_type: String,
    pub sha256: String,
    pub bytes: u64,
    pub original_width: u32,
    pub original_height: u32,
    pub width: u32,
    pub height: u32,
    pub exif_orientation: u8,
    pub engine: String,
    pub text: String,
    pub lines: Vec<OcrLine>,
}

#[derive(thiserror::Error, Debug)]
pub enum ReviewError {
    #[error("识别证据缺失或格式无效")]
    InvalidEvidence,
    #[error("候选已被替换，请重新核对当前内容")]
    StaleCandidate,
    #[error("确认文本不能为空或超过长度限制")]
    InvalidReview,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReviewedOcr {
    pub candidate_id: String,
    pub evidence: OcrEvidence,
    pub reviewed_text: String,
}

pub struct ReviewDraft {
    id: String,
    evidence: OcrEvidence,
}

impl ReviewDraft {
    pub fn new(id: String, evidence: OcrEvidence) -> Result<Self, ReviewError> {
        let e = &evidence;
        if id.is_empty()
            || id.len() > 128
            || !matches!(e.source.as_str(), "image" | "camera")
            || !matches!(
                e.mime_type.as_str(),
                "image/png" | "image/jpeg" | "image/webp"
            )
            || e.sha256.len() != 64
            || !e
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || e.bytes == 0
            || e.bytes > MAX_IMAGE_BYTES
            || e.original_width == 0
            || e.original_height == 0
            || u64::from(e.original_width) * u64::from(e.original_height) > 48_000_000
            || e.width == 0
            || e.height == 0
            || u64::from(e.width) * u64::from(e.height) > 4_000_000
            || !(1..=8).contains(&e.exif_orientation)
            || e.engine.is_empty()
            || e.engine.len() > 128
            || e.text.trim().is_empty()
            || e.text.len() > MAX_TEXT_BYTES
            || e.lines.is_empty()
            || e.lines.len() > 1000
            || e.lines.iter().map(|line| line.text.len()).sum::<usize>() > MAX_TEXT_BYTES
            || e.lines.iter().any(|line| {
                line.text.len() > MAX_TEXT_BYTES
                    || line
                        .confidence
                        .is_some_and(|score| !score.is_finite() || !(0.0..=1.0).contains(&score))
                    || line
                        .bounds
                        .is_some_and(|[left, top, right, bottom]| left > right || top > bottom)
            })
        {
            return Err(ReviewError::InvalidEvidence);
        }
        Ok(Self { id, evidence })
    }

    pub fn review(&self, expected_id: &str, text: String) -> Result<ReviewedOcr, ReviewError> {
        if self.id != expected_id {
            return Err(ReviewError::StaleCandidate);
        }
        if text.trim().is_empty() || text.len() > MAX_TEXT_BYTES {
            return Err(ReviewError::InvalidReview);
        }
        Ok(ReviewedOcr {
            candidate_id: self.id.clone(),
            evidence: self.evidence.clone(),
            reviewed_text: text,
        })
    }
}
