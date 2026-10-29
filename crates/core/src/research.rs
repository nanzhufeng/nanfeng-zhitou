//! A local immutable research chain. AI may draft; only the owner may publish.
#[path = "research_types.rs"]
mod types;
use crate::{identity::valid_id, securities::IdentitySnapshot};
use std::collections::BTreeSet;
pub use types::*;
#[path = "research_image.rs"]
mod image;
#[path = "research_rectification.rs"]
mod rectification;
pub use rectification::{valid_rectification,rectification_sample,rectification_bounds,enhance_bgra,RectificationSampler,PNG_RECTIFICATION_VERSION,JPEG_RECTIFICATION_VERSION};
#[path = "research_pdf_geometry.rs"]
mod pdf_geometry;
pub use pdf_geometry::{pdf_render_dimensions,inverse_pdf_bounds};
#[path = "research_pdf_archive.rs"]
mod pdf_archive;
pub use pdf_archive::{valid_pdf_scan, select_pdf_orientation, PDF_SCAN_VERSION, PDF_SCAN_AUTO_VERSION, PDF_SCAN_CROP_VERSION, PDF_SCAN_RECTIFICATION_VERSION, PDF_SCAN_PREVIEW_VERSION};
pub use image::{png_dimensions, jpeg_dimensions, image_dimensions, valid_image_ocr, processed_dimensions, inverse_image_bounds, IMAGE_OCR_VERSION, JPEG_OCR_VERSION, PNG_TRANSFORM_VERSION, JPEG_TRANSFORM_VERSION, PNG_AUTO_VERSION, JPEG_AUTO_VERSION, ORIENTATION_POLICY, readable_characters, orientation_winner, select_orientation};
pub use image::{crop_rectangle, processing_dimensions, PNG_CROP_VERSION, JPEG_CROP_VERSION};
pub use image::{valid_image_empty,PNG_EMPTY_VERSION,JPEG_EMPTY_VERSION};
const MAX_TIME: i64 = 253_402_300_799_999;
fn time(v: i64) -> bool {
    (0..=MAX_TIME).contains(&v)
}
fn text(v: &str, max: usize) -> bool {
    !v.trim().is_empty() && v.len() <= max && !v.contains('\0')
}
fn hash_valid(v: &str) -> bool {
    v.len() == 64
        && v.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
fn source(v: &SourceReference) -> bool {
    match v {
        SourceReference::Archive(s) => {
            text(s, 2048) && s.trim() == s && !s.chars().any(char::is_control)
        }
        SourceReference::Url(s) => {
            let authority = s
                .strip_prefix("https://")
                .or_else(|| s.strip_prefix("http://"))
                .and_then(|s| s.split('/').next());
            text(s, 2048)
                && !s.chars().any(char::is_whitespace)
                && authority.is_some_and(|a| !a.is_empty() && !a.contains('@'))
        }
    }
}
fn document(raw: &[u8], hash: &str) -> bool {
    !raw.is_empty() && raw.len() <= 1_048_576 && hash_valid(hash) && bytes_hash(raw) == hash
}
fn archive_extraction_parts(canonical_source: &SourceReference, raw: &[u8], extraction: Option<&ArchiveExtraction>) -> bool {
    let Some(x) = extraction else { return true; };
    if x.pdf_scan.is_some() {
        return matches!(canonical_source,SourceReference::Archive(_)) && valid_pdf_scan(raw,x,true);
    }
    if matches!(x.format.as_str(),"png"|"jpeg") {
        if matches!(x.parser_version.as_str(),PNG_EMPTY_VERSION|JPEG_EMPTY_VERSION){
            return matches!(canonical_source,SourceReference::Archive(_))&&valid_image_empty(raw,x,true);
        }
        return matches!(canonical_source, SourceReference::Archive(_))
            && text(&x.text, 200_000) && valid_image_ocr(raw,x,true);
    }
    if x.image_ocr.is_some() {return false}
    let (positions, limit) = match (x.format.as_str(), x.parser_version.as_str()) {
        ("docx", "docx-main-paragraphs-v1") if raw.starts_with(b"PK\x03\x04") && x.pages.is_empty() => (&x.paragraphs, 4096),
        ("pdf", "pdf-basic-pages-v1") if raw.starts_with(b"%PDF-1.") && x.paragraphs.is_empty() => (&x.pages, 64),
        ("pdf", "pdfjs-6.3.289-text-layer-v1") if (raw.starts_with(b"%PDF-1.") || raw.starts_with(b"%PDF-2.")) && x.paragraphs.is_empty() => (&x.pages, 64),
        _ => return false,
    };
    if !matches!(canonical_source, SourceReference::Archive(_))
        || !text(&x.text, 1_048_576) || !document(x.text.as_bytes(), &x.text_sha256)
        || positions.is_empty() || positions.len() > limit { return false; }
    let mut end = 0usize;
    for (index, p) in positions.iter().enumerate() {
        let start = p.byte_start as usize;
        let next = p.byte_end as usize;
        if p.number as usize != index + 1 || start != end + usize::from(index > 0)
            || next < start || !x.text.is_char_boundary(start) || !x.text.is_char_boundary(next)
            || (index > 0 && x.text.as_bytes().get(end) != Some(&b'\n')) { return false; }
        end = next;
    }
    end == x.text.len()
}
fn archive_extraction(o: &OriginalReport) -> bool {
    archive_extraction_parts(&o.canonical_source, &o.document, o.archive_extraction.as_ref())
}
/// Content integrity is independent of research security or account ownership.
pub fn valid_original_content(source_ref: &SourceReference, published: i64, collected: i64, raw: &[u8], hash: &str, extraction: Option<&ArchiveExtraction>) -> bool {
    source(source_ref) && time(published) && time(collected) && published <= collected
        && document(raw, hash) && archive_extraction_parts(source_ref, raw, extraction)
}
/// Validate an immutable original before deriving a non-research import candidate.
pub fn valid_import_original(o: &OriginalReport) -> bool {
    valid_original_content(&o.canonical_source, o.published_ms, o.collected_ms, &o.document, &o.document_sha256, o.archive_extraction.as_ref())
}
fn strings(v: &[String]) -> bool {
    !v.is_empty() && v.len() <= 128 && v.iter().all(|s| text(s, 4096))
}
fn actor(v: &ResearchActor, scope: &ResearchScope) -> bool {
    match v {
        ResearchActor::Human { user_id } => user_id == &scope.owner,
        ResearchActor::Ai {
            model,
            prompt_version,
        } => text(model, 128) && text(prompt_version, 128),
    }
}
pub fn require_human(actor: &ResearchActor, scope: &ResearchScope) -> Result<(), ResearchError> {
    if matches!(actor,ResearchActor::Human{user_id} if user_id==&scope.owner) {
        Ok(())
    } else {
        Err(ResearchError::HumanRequired)
    }
}
impl ResearchScope {
    pub fn validate(&self, book: &IdentitySnapshot) -> Result<(), ResearchError> {
        if !valid_id(&self.owner)
            || !valid_id(&self.catalog)
            || !valid_id(&self.entity)
            || self.catalog != book.catalog.id
            || !book
                .instruments
                .iter()
                .any(|i| i.id == self.entity && i.catalog == self.catalog)
        {
            return Err(ResearchError::Invalid);
        }
        Ok(())
    }
}
fn find<'a>(facts: &'a [ResearchFact], id: &str) -> Result<&'a ResearchFact, ResearchError> {
    facts
        .iter()
        .find(|f| f.id() == id)
        .ok_or(ResearchError::Invalid)
}
fn linked_evidence<'a>(
    facts: &'a [ResearchFact],
    a: &EvidenceAnchor,
    scope: &ResearchScope,
) -> Result<&'a ResearchEvidence, ResearchError> {
    let ResearchFact::Evidence(e) = find(facts, &a.evidence_id)? else {
        return Err(ResearchError::Invalid);
    };
    if e.scope != *scope || fingerprint(e) != a.fingerprint {
        return Err(ResearchError::Conflict);
    }
    Ok(e)
}
fn origin<'a>(
    facts: &'a [ResearchFact],
    e: &ResearchEvidence,
) -> Result<&'a OriginalReport, ResearchError> {
    let ResearchFact::Original(o) = find(facts, &e.original_report_id)? else {
        return Err(ResearchError::Invalid);
    };
    if o.scope != e.scope {
        return Err(ResearchError::Invalid);
    }
    Ok(o)
}
fn last_publication<'a>(
    facts: &'a [ResearchFact],
    c: &ThesisCandidate,
) -> Option<&'a ThesisPublication> {
    facts.iter().rev().find_map(|f| match f {
        ResearchFact::Publication(p)
            if p.frozen_candidate.scope == c.scope
                && p.frozen_candidate.thesis_id == c.thesis_id
                && p.frozen_candidate.branch == c.branch =>
        {
            Some(p)
        }
        _ => None,
    })
}
pub fn review_fingerprint(facts: &[ResearchFact], candidate_id: &str) -> String {
    fingerprint(&(RESEARCH_VERSION, "review", candidate_id, facts))
}
fn evidence_set(
    facts: &[ResearchFact],
    candidate: &ThesisCandidate,
) -> Result<String, ResearchError> {
    let mut rows = vec![];
    for link in &candidate.evidence {
        let e = linked_evidence(facts, &link.anchor, &candidate.scope)?;
        rows.push((link, e, origin(facts, e)?));
    }
    Ok(fingerprint(&rows))
}
pub fn validate_append(
    facts: &[ResearchFact],
    new: &ResearchFact,
    book: &IdentitySnapshot,
) -> Result<(), ResearchError> {
    new.scope().validate(book)?;
    if !valid_id(new.id())
        || !time(new.recorded_ms())
        || facts.iter().any(|f| f.id() == new.id())
        || facts.iter().any(|f| f.scope() != new.scope())
    {
        return Err(ResearchError::Invalid);
    }
    if facts
        .last()
        .is_some_and(|f| f.recorded_ms() > new.recorded_ms())
        || facts.iter().any(|f| f.dedup_key() == new.dedup_key())
    {
        return Err(ResearchError::Conflict);
    }
    match new {
        ResearchFact::Original(o) => {
            if !source(&o.canonical_source)
                || !time(o.published_ms)
                || o.published_ms > o.collected_ms
                || !document(&o.document, &o.document_sha256)
                || !archive_extraction(o)
            {
                return Err(ResearchError::Invalid);
            }
        }
        ResearchFact::Evidence(e) => {
            let o = origin(facts, e)?;
            if let Some(reference) = &e.archive_text_reference {
                let x=o.archive_extraction.as_ref().ok_or(ResearchError::Invalid)?;
                let selected=x.text.get(e.locator.byte_start as usize..e.locator.byte_end as usize);
                let positions=if x.format=="pdf"{&x.pages}else{&x.paragraphs};
                let intersected=positions.iter().filter(|p|p.byte_start<p.byte_end&&p.byte_start<e.locator.byte_end&&p.byte_end>e.locator.byte_start).cloned().collect::<Vec<_>>();
                if !document(&o.document,&o.document_sha256)||!archive_extraction(o)
                    || reference.original_sha256!=o.document_sha256||reference.parser_version!=x.parser_version
                    || reference.format!=x.format||reference.positions!=intersected
                    || e.source!=o.canonical_source||e.published_ms!=o.published_ms
                    || e.document!=x.text.as_bytes()||e.document_sha256!=x.text_sha256
                    || selected.is_none_or(|text|text.trim().is_empty()) {
                    return Err(ResearchError::Invalid);
                }
            }
            if !source(&e.source)
                || !text(&e.title, 512)
                || !text(&e.author, 256)
                || !time(e.published_ms)
                || e.published_ms < o.published_ms
                || e.published_ms > e.collected_ms
                || !time(e.applicable_from_ms)
                || e.applicable_to_ms
                    .is_some_and(|end| !time(end) || end < e.applicable_from_ms)
                || !document(&e.document, &e.document_sha256)
                || !text(&e.locator.label, 512)
                || e.locator.byte_start >= e.locator.byte_end
                || e.locator.byte_end as usize > e.document.len()
                || ((e.kind == EvidenceKind::ModelInference
                    || e.extraction == ExtractionMethod::ModelExtraction)
                    && e.model.is_none())
                || e.model
                    .as_ref()
                    .is_some_and(|m| !text(&m.model, 128) || !text(&m.prompt_version, 128))
            {
                return Err(ResearchError::Invalid);
            }
            if let Some(id) = &e.supersedes {
                let ResearchFact::Evidence(previous) = find(facts, id)? else {
                    return Err(ResearchError::Invalid);
                };
                if previous.scope != e.scope || previous.id == e.id {
                    return Err(ResearchError::Invalid);
                }
            }
        }
        ResearchFact::Candidate(c) => {
            if !valid_id(&c.thesis_id)
                || !text(&c.branch, 64)
                || !text(&c.title, 512)
                || !text(&c.body, 32768)
                || !text(&c.time_horizon, 256)
                || ![
                    &c.value_drivers,
                    &c.assumptions,
                    &c.risks,
                    &c.invalidation_conditions,
                    &c.catalysts,
                    &c.monitoring_metrics,
                ]
                .iter()
                .all(|s| strings(s))
                || !actor(&c.author, &c.scope)
                || c.evidence.is_empty()
                || c.evidence.len() > 256
                || !c
                    .evidence
                    .windows(2)
                    .all(|p| p[0].anchor.evidence_id < p[1].anchor.evidence_id)
            {
                return Err(ResearchError::Invalid);
            }
            for link in &c.evidence {
                linked_evidence(facts, &link.anchor, &c.scope)?;
            }
            if c.base_publication.as_deref() != last_publication(facts, c).map(|p| p.id.as_str()) {
                return Err(ResearchError::Conflict);
            }
        }
        ResearchFact::Publication(p) => {
            let ResearchFact::Candidate(c) = find(facts, &p.frozen_candidate.id)? else {
                return Err(ResearchError::Invalid);
            };
            let parent = last_publication(facts, c);
            let version = parent
                .map_or(Some(1), |p| p.version.checked_add(1))
                .ok_or(ResearchError::Invalid)?;
            if p.confirmed_by != c.scope.owner {
                return Err(ResearchError::HumanRequired);
            }
            if c != &p.frozen_candidate
                || fingerprint(c) != p.candidate_fingerprint
                || p.evidence_set_fingerprint != evidence_set(facts, c)?
                || p.review_fingerprint != review_fingerprint(facts, &c.id)
                || c.base_publication.as_deref() != parent.map(|p| p.id.as_str())
                || p.version != version
                || facts.iter().any(
                    |f| matches!(f,ResearchFact::Publication(old) if old.frozen_candidate.id==c.id),
                )
                || !text(&p.reason, 4096)
            {
                return Err(ResearchError::Conflict);
            }
        }
        ResearchFact::Decision(d) => {
            let ResearchFact::Publication(p) = find(facts, &d.publication_id)? else {
                return Err(ResearchError::Invalid);
            };
            if p.frozen_candidate.scope != d.scope
                || fingerprint(p) != d.publication_fingerprint
                || d.recorded_by != d.scope.owner
                || !text(&d.rationale, 8192)
                || !text(&d.declared_context, 16384)
            {
                return Err(ResearchError::Invalid);
            }
            match (&d.stage, &d.execution_evidence) {
                (DecisionStage::ExecutionFact, Some(a)) => {
                    if linked_evidence(facts, a, &d.scope)?.kind != EvidenceKind::PublicFact {
                        return Err(ResearchError::Invalid);
                    }
                }
                (DecisionStage::ExecutionFact, None) => return Err(ResearchError::Invalid),
                (_, Some(_)) => return Err(ResearchError::Invalid),
                _ => {}
            }
        }
    }
    Ok(())
}
pub fn validate_history(
    facts: &[ResearchFact],
    book: &IdentitySnapshot,
) -> Result<(), ResearchError> {
    for (i, f) in facts.iter().enumerate() {
        validate_append(&facts[..i], f, book)?;
    }
    Ok(())
}
pub fn prepare_publication(
    facts: &[ResearchFact],
    command: &PublishThesis,
    actor: &ResearchActor,
    book: &IdentitySnapshot,
) -> Result<ThesisPublication, ResearchError> {
    validate_history(facts, book)?;
    let ResearchFact::Candidate(c) = find(facts, &command.candidate_id)? else {
        return Err(ResearchError::Invalid);
    };
    require_human(actor, &c.scope)?;
    if command.expected_candidate_fingerprint != fingerprint(c)
        || command.expected_review_fingerprint != review_fingerprint(facts, &c.id)
    {
        return Err(ResearchError::Conflict);
    }
    let version = last_publication(facts, c)
        .map_or(Some(1), |p| p.version.checked_add(1))
        .ok_or(ResearchError::Invalid)?;
    let p = ThesisPublication {
        id: command.id.clone(),
        frozen_candidate: c.clone(),
        version,
        candidate_fingerprint: fingerprint(c),
        evidence_set_fingerprint: evidence_set(facts, c)?,
        review_fingerprint: command.expected_review_fingerprint.clone(),
        confirmed_by: c.scope.owner.clone(),
        confirmed_ms: command.confirmed_ms,
        reason: command.reason.clone(),
    };
    validate_append(facts, &ResearchFact::Publication(p.clone()), book)?;
    Ok(p)
}
pub fn report(
    facts: &[ResearchFact],
    book: &IdentitySnapshot,
    request: &ResearchRequest,
) -> Result<ResearchReport, ResearchError> {
    request.scope.validate(book)?;
    if !valid_id(&request.thesis_id)
        || !text(&request.branch, 64)
        || !time(request.as_of_ms)
        || facts.iter().any(|f| f.scope() != &request.scope)
    {
        return Err(ResearchError::Invalid);
    }
    validate_history(facts, book)?;
    let visible: Vec<_> = facts
        .iter()
        .filter(|f| f.recorded_ms() <= request.as_of_ms)
        .cloned()
        .collect();
    let publications: Vec<_> = visible
        .iter()
        .filter_map(|f| match f {
            ResearchFact::Publication(p)
                if p.frozen_candidate.thesis_id == request.thesis_id
                    && p.frozen_candidate.branch == request.branch =>
            {
                Some(p.clone())
            }
            _ => None,
        })
        .collect();
    let latest = publications.last().cloned();
    let candidates_pending = visible
        .iter()
        .filter_map(|f| match f {
            ResearchFact::Candidate(c)
                if c.thesis_id == request.thesis_id
                    && c.branch == request.branch
                    && !publications.iter().any(|p| p.frozen_candidate.id == c.id) =>
            {
                Some(c.clone())
            }
            _ => None,
        })
        .collect();
    let evidence: Vec<_> = visible
        .iter()
        .filter_map(|f| match f {
            ResearchFact::Evidence(e) => Some(e),
            _ => None,
        })
        .collect();
    let pending_evidence_ids = evidence
        .iter()
        .filter(|e| {
            !evidence
                .iter()
                .any(|next| next.supersedes.as_deref() == Some(e.id.as_str()))
                && !latest.as_ref().is_some_and(|p| {
                    p.frozen_candidate
                        .evidence
                        .iter()
                        .any(|link| link.anchor.evidence_id == e.id)
                })
        })
        .map(|e| e.id.clone())
        .collect();
    let mut summaries = vec![];
    let mut sets = vec![];
    for e in &evidence {
        summaries.push(EvidenceSummary {
            evidence_id: e.id.clone(),
            kind: e.kind,
            original_report_id: e.original_report_id.clone(),
            independent_origin_key: fingerprint(&origin(&visible, e)?.canonical_source),
        });
    }
    for p in &publications {
        let mut origins = BTreeSet::new();
        let (mut support, mut counter, mut neutral) = (0, 0, 0);
        for link in &p.frozen_candidate.evidence {
            let e = linked_evidence(&visible, &link.anchor, &request.scope)?;
            origins.insert(fingerprint(&origin(&visible, e)?.canonical_source));
            match link.stance {
                EvidenceStance::Support => support += 1,
                EvidenceStance::Counter => counter += 1,
                EvidenceStance::Neutral => neutral += 1,
            }
        }
        sets.push(PublicationEvidenceSummary {
            publication_id: p.id.clone(),
            evidence_links: p.frozen_candidate.evidence.len() as u64,
            independent_reports: origins.len() as u64,
            support_links: support,
            counter_links: counter,
            neutral_links: neutral,
        });
    }
    let decisions = visible
        .iter()
        .filter_map(|f| match f {
            ResearchFact::Decision(d) if publications.iter().any(|p| p.id == d.publication_id) => {
                Some(d.clone())
            }
            _ => None,
        })
        .collect();
    Ok(ResearchReport {
        version: RESEARCH_VERSION.into(),
        request: request.clone(),
        latest_publication: latest,
        publications,
        candidates_pending,
        pending_evidence_ids,
        evidence: summaries,
        evidence_sets: sets,
        decisions,
        input_fingerprint: fingerprint(&(RESEARCH_VERSION, request, book, facts)),
    })
}

/// Compares two distinct, already-frozen branches at one identical knowledge cutoff.
/// This never merges facts, chooses a winning branch, or creates a publication.
pub fn compare_branches(
    left: &ResearchReport,
    right: &ResearchReport,
) -> Result<BranchComparison, ResearchError> {
    let (Some(left_publication), Some(right_publication)) =
        (&left.latest_publication, &right.latest_publication)
    else {
        return Err(ResearchError::Invalid);
    };
    if left.request.scope != right.request.scope
        || left.request.thesis_id != right.request.thesis_id
        || left.request.as_of_ms != right.request.as_of_ms
        || left.request.branch == right.request.branch
        || left_publication.frozen_candidate.branch != left.request.branch
        || right_publication.frozen_candidate.branch != right.request.branch
    {
        return Err(ResearchError::Invalid);
    }
    let left_candidate = &left_publication.frozen_candidate;
    let right_candidate = &right_publication.frozen_candidate;
    let left_assumptions: BTreeSet<_> = left_candidate.assumptions.iter().cloned().collect();
    let right_assumptions: BTreeSet<_> = right_candidate.assumptions.iter().cloned().collect();
    let left_evidence: BTreeSet<_> = left_candidate
        .evidence
        .iter()
        .map(|v| serde_json::to_string(v).expect("serializable evidence"))
        .collect();
    let right_evidence: BTreeSet<_> = right_candidate
        .evidence
        .iter()
        .map(|v| serde_json::to_string(v).expect("serializable evidence"))
        .collect();
    Ok(BranchComparison {
        scope: left.request.scope.clone(),
        thesis_id: left.request.thesis_id.clone(),
        as_of_ms: left.request.as_of_ms,
        left: left_publication.clone(),
        right: right_publication.clone(),
        differences: BranchDifferences {
            title_changed: left_candidate.title != right_candidate.title,
            body_changed: left_candidate.body != right_candidate.body,
            horizon_changed: left_candidate.time_horizon != right_candidate.time_horizon,
            evidence_set_changed: left_publication.evidence_set_fingerprint
                != right_publication.evidence_set_fingerprint,
            left_only_assumptions: left_assumptions
                .difference(&right_assumptions)
                .cloned()
                .collect(),
            right_only_assumptions: right_assumptions
                .difference(&left_assumptions)
                .cloned()
                .collect(),
            left_only_evidence: left_candidate
                .evidence
                .iter()
                .filter(|v| !right_evidence.contains(&serde_json::to_string(v).expect("serializable evidence")))
                .cloned()
                .collect(),
            right_only_evidence: right_candidate
                .evidence
                .iter()
                .filter(|v| !left_evidence.contains(&serde_json::to_string(v).expect("serializable evidence")))
                .cloned()
                .collect(),
        },
    })
}

pub mod reviews;
pub mod decisions;
pub mod sell_followup;
pub mod meeting_calendar;

pub mod sell_price;

pub mod sell_total_return;
