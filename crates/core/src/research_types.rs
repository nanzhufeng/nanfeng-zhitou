use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const RESEARCH_VERSION: &str = "research-evidence-chain-v1";
pub fn bytes_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn fingerprint(value: &impl Serialize) -> String {
    bytes_hash(&serde_json::to_vec(value).expect("serializable research fact"))
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchScope {
    pub owner: String,
    pub catalog: String,
    pub entity: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceReference {
    Url(String),
    Archive(String),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ResearchActor {
    Human {
        user_id: String,
    },
    Ai {
        model: String,
        prompt_version: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalReport {
    pub id: String,
    pub scope: ResearchScope,
    pub canonical_source: SourceReference,
    pub published_ms: i64,
    pub collected_ms: i64,
    pub document: Vec<u8>,
    pub document_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_extraction: Option<ArchiveExtraction>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveExtraction {
    pub format: String,
    pub parser_version: String,
    pub text: String,
    pub text_sha256: String,
    pub paragraphs: Vec<ArchiveParagraph>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<ArchiveParagraph>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_ocr: Option<ArchiveImageOcr>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_scan: Option<ArchivePdfScan>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchivePdfScan {
    pub candidate_id: String,
    pub original_sha256: String,
    pub plan_version: String,
    pub worker_version: String,
    pub language: String,
    pub processing: ImageProcessingOptions,
    pub reviewed: bool,
    pub pages: Vec<ArchivePdfScanPage>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchivePdfScanPage {
    pub number: u32,
    /// Original PDF user space, bottom-left origin; UserUnit is exactly one.
    pub crop_box_millipoints: [i64;4],
    pub rotation_quarters: u32,
    pub kind: String,
    pub text: String,
    pub render_png: Vec<u8>,
    pub render_sha256: String,
    pub render_width: u32,
    pub render_height: u32,
    /// All rendered pages freeze processing, including successful empty OCR.
    pub processed_width: u32,
    pub processed_height: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop_processing: Option<PdfPageCrop>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rectification_processing: Option<PdfPageRectification>,
    pub extraction: Option<Box<ArchiveExtraction>>,
    /// Indexed like OCR words; [left,bottom,right,top] in original PDF millipoints.
    pub pdf_bounds: Vec<[i64;4]>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfPageCrop {
    pub number: u32,
    pub crop_bounds: [u32; 4],
    pub rotation_quarters: u32,
    pub scale_divisor: u32,
}
impl PdfPageCrop {
    pub fn options(&self) -> ImageProcessingOptions {
        ImageProcessingOptions { rotation_quarters: self.rotation_quarters, scale_divisor: self.scale_divisor }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfPageRectification {
    pub number: u32,
    pub rectification: ImageRectification,
    pub rotation_quarters: u32,
    pub scale_divisor: u32,
}
impl PdfPageRectification {
    pub fn options(&self) -> ImageProcessingOptions {
        ImageProcessingOptions { rotation_quarters: self.rotation_quarters, scale_divisor: self.scale_divisor }
    }
    pub fn dimensions(&self, w:u32, h:u32) -> Option<(u32,u32)> {
        if !super::valid_rectification(w,h,&self.rectification) { return None }
        super::processed_dimensions(self.rectification.width,self.rectification.height,self.rotation_quarters,self.scale_divisor)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveImageOcr {
    pub candidate_id: String,
    pub width: u32,
    pub height: u32,
    pub language: String,
    pub reviewed: bool,
    /// Half-open pixel boundaries in the original image, top-left origin.
    pub words: Vec<ArchiveOcrWord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processing: Option<ArchiveImageProcessing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<ArchiveOrientation>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveOrientation {
    pub policy: String,
    pub original_sha256: String,
    pub scale_divisor: u32,
    pub trials: Vec<OrientationTrial>,
    pub recommended_rotation: Option<u32>,
    pub selected_rotation: Option<u32>,
    pub selection_confirmed: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrientationTrial {
    pub rotation_quarters: u32,
    pub angle_millidegrees: Option<i32>,
    pub outcome: String,
    pub text: String,
    pub text_sha256: String,
    /// ASCII letters/digits and common CJK characters, not confidence.
    pub readable_characters: u32,
    pub extraction: Option<Box<ArchiveExtraction>>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageProcessingOptions {
    pub rotation_quarters: u32,
    pub scale_divisor: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ImageEnhancement { Original, Grayscale, Binary128 }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageRectification {
    /// Original edge coordinates: top-left, top-right, bottom-right, bottom-left.
    pub corners: [[u32;2];4],
    pub width: u32,
    pub height: u32,
    pub enhancement: ImageEnhancement,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveImageProcessing {
    pub rotation_quarters: u32,
    pub scale_divisor: u32,
    /// Half-open rectangle in the untouched original; absent in legacy versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop_bounds: Option<[u32; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rectification: Option<ImageRectification>,
    pub processed_width: u32,
    pub processed_height: u32,
    /// Indexed exactly like words; half-open bounds in the processed bitmap.
    pub processed_bounds: Vec<[u32; 4]>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveOcrWord {
    pub line: u32,
    pub text: String,
    pub bounds: [u32; 4],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveParagraph {
    pub number: u32,
    pub byte_start: u32,
    pub byte_end: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    PublicFact,
    AuthorOpinion,
    ModelInference,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionMethod {
    Manual,
    StructuredImport,
    ModelExtraction,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelProvenance {
    pub model: String,
    pub prompt_version: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceLocator {
    pub label: String,
    pub byte_start: u32,
    pub byte_end: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveTextReference {
    pub original_sha256: String,
    pub parser_version: String,
    pub format: String,
    pub positions: Vec<ArchiveParagraph>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchEvidence {
    pub id: String,
    pub scope: ResearchScope,
    pub original_report_id: String,
    pub source: SourceReference,
    pub title: String,
    pub author: String,
    pub published_ms: i64,
    pub collected_ms: i64,
    pub applicable_from_ms: i64,
    pub applicable_to_ms: Option<i64>,
    pub locator: EvidenceLocator,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_text_reference: Option<ArchiveTextReference>,
    pub document: Vec<u8>,
    pub document_sha256: String,
    pub kind: EvidenceKind,
    pub extraction: ExtractionMethod,
    pub model: Option<ModelProvenance>,
    pub supersedes: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceAnchor {
    pub evidence_id: String,
    pub fingerprint: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceStance {
    Support,
    Counter,
    Neutral,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThesisEvidence {
    pub anchor: EvidenceAnchor,
    pub stance: EvidenceStance,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThesisCandidate {
    pub id: String,
    pub scope: ResearchScope,
    pub thesis_id: String,
    pub branch: String,
    pub base_publication: Option<String>,
    pub title: String,
    pub body: String,
    pub time_horizon: String,
    pub value_drivers: Vec<String>,
    pub assumptions: Vec<String>,
    pub risks: Vec<String>,
    pub invalidation_conditions: Vec<String>,
    pub catalysts: Vec<String>,
    pub monitoring_metrics: Vec<String>,
    pub evidence: Vec<ThesisEvidence>,
    pub author: ResearchActor,
    pub created_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublishThesis {
    pub id: String,
    pub candidate_id: String,
    pub expected_candidate_fingerprint: String,
    pub expected_review_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThesisPublication {
    pub id: String,
    pub frozen_candidate: ThesisCandidate,
    pub version: u32,
    pub candidate_fingerprint: String,
    pub evidence_set_fingerprint: String,
    pub review_fingerprint: String,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionStage {
    Plan,
    Decision,
    ExecutionFact,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionSnapshot {
    pub id: String,
    pub scope: ResearchScope,
    pub stage: DecisionStage,
    pub publication_id: String,
    pub publication_fingerprint: String,
    pub recorded_by: String,
    pub recorded_ms: i64,
    pub rationale: String,
    pub declared_context: String,
    pub execution_evidence: Option<EvidenceAnchor>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "fact",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ResearchFact {
    Original(OriginalReport),
    Evidence(ResearchEvidence),
    Candidate(ThesisCandidate),
    Publication(ThesisPublication),
    Decision(DecisionSnapshot),
}
impl ResearchFact {
    pub fn id(&self) -> &str {
        match self {
            Self::Original(v) => &v.id,
            Self::Evidence(v) => &v.id,
            Self::Candidate(v) => &v.id,
            Self::Publication(v) => &v.id,
            Self::Decision(v) => &v.id,
        }
    }
    pub fn scope(&self) -> &ResearchScope {
        match self {
            Self::Original(v) => &v.scope,
            Self::Evidence(v) => &v.scope,
            Self::Candidate(v) => &v.scope,
            Self::Publication(v) => &v.frozen_candidate.scope,
            Self::Decision(v) => &v.scope,
        }
    }
    pub fn recorded_ms(&self) -> i64 {
        match self {
            Self::Original(v) => v.collected_ms,
            Self::Evidence(v) => v.collected_ms,
            Self::Candidate(v) => v.created_ms,
            Self::Publication(v) => v.confirmed_ms,
            Self::Decision(v) => v.recorded_ms,
        }
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Original(_) => "original",
            Self::Evidence(_) => "evidence",
            Self::Candidate(_) => "candidate",
            Self::Publication(_) => "publication",
            Self::Decision(_) => "decision",
        }
    }
    pub fn dedup_key(&self) -> String {
        match self {
            Self::Original(v) => format!("original:{}", v.document_sha256),
            Self::Evidence(v) => {
                let source_key = fingerprint(&(
                    &v.source,
                    &v.locator,
                    &v.document_sha256,
                    &v.kind,
                    &v.extraction,
                ));
                match &v.supersedes {
                    Some(previous) => format!("evidence-revision:{previous}:{source_key}"),
                    None => format!("evidence:{source_key}"),
                }
            }
            Self::Publication(v) => format!(
                "publication:{}:{}:{}",
                v.frozen_candidate.thesis_id, v.frozen_candidate.branch, v.version
            ),
            _ => format!("{}:{}", self.kind(), self.id()),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchRequest {
    pub scope: ResearchScope,
    pub thesis_id: String,
    pub branch: String,
    pub as_of_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSummary {
    pub evidence_id: String,
    pub kind: EvidenceKind,
    pub original_report_id: String,
    pub independent_origin_key: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicationEvidenceSummary {
    pub publication_id: String,
    pub evidence_links: u64,
    pub independent_reports: u64,
    pub support_links: u64,
    pub counter_links: u64,
    pub neutral_links: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchReport {
    pub version: String,
    pub request: ResearchRequest,
    pub latest_publication: Option<ThesisPublication>,
    pub publications: Vec<ThesisPublication>,
    pub candidates_pending: Vec<ThesisCandidate>,
    pub pending_evidence_ids: Vec<String>,
    pub evidence: Vec<EvidenceSummary>,
    pub evidence_sets: Vec<PublicationEvidenceSummary>,
    pub decisions: Vec<DecisionSnapshot>,
    pub input_fingerprint: String,
}

/// A read-only comparison of two independently frozen thesis branches.
/// It deliberately returns publications rather than synthesizing a third thesis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchComparison {
    pub scope: ResearchScope,
    pub thesis_id: String,
    pub as_of_ms: i64,
    pub left: ThesisPublication,
    pub right: ThesisPublication,
    pub differences: BranchDifferences,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchDifferences {
    pub title_changed: bool,
    pub body_changed: bool,
    pub horizon_changed: bool,
    pub evidence_set_changed: bool,
    pub left_only_assumptions: Vec<String>,
    pub right_only_assumptions: Vec<String>,
    pub left_only_evidence: Vec<ThesisEvidence>,
    pub right_only_evidence: Vec<ThesisEvidence>,
}
#[derive(Debug, thiserror::Error)]
pub enum ResearchError {
    #[error("研究字段、引用、来源或时间无效")]
    Invalid,
    #[error("研究事实冲突、版本已变化或审阅输入已过期")]
    Conflict,
    #[error("正式发布或决策快照必须由所属用户确认")]
    HumanRequired,
}
