//! Bounded source-text intake, not a transaction parser or financial write path.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_FILE_BYTES: usize = 1024 * 1024;
const MAX_RECORDS: usize = 10_000;
const MAX_COLUMNS: usize = 256;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FileInputError {
    #[error("文件或审阅文字为空。")]
    Empty,
    #[error("超过工程限制（1 MiB、10,000 条记录或每条 256 列）。")]
    TooLarge,
    #[error("仅支持 UTF-8 编码的 TXT 和 CSV 工程样本。")]
    UnsupportedFormat,
    #[error("文件不是有效 UTF-8 文本，请另存为 UTF-8 后重试。")]
    Encoding,
    #[error("文本含二进制或不支持的控制字符。")]
    ControlCharacter,
    #[error("CSV 引号结构不完整或不符合当前逗号分隔格式。")]
    CsvSyntax,
    #[error("候选已失效，请重新选择文件。")]
    StaleCandidate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FileEvidence {
    pub file_name: String,
    pub media_type: String,
    pub encoding: String,
    pub sha256: String,
    pub bytes: usize,
    pub text: String,
    pub records: usize,
    pub min_columns: usize,
    pub max_columns: usize,
    pub validator: String,
}

#[derive(Debug)]
pub struct FileDraft {
    candidate_id: String,
    evidence: FileEvidence,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReviewedFile {
    pub candidate_id: String,
    pub evidence: FileEvidence,
    pub reviewed_text: String,
}

impl FileDraft {
    pub fn from_bytes(
        candidate_id: String,
        file_name: String,
        bytes: &[u8],
    ) -> Result<Self, FileInputError> {
        if bytes.len() > MAX_FILE_BYTES {
            return Err(FileInputError::TooLarge);
        }
        // A display name only: never an authority to open a path.
        if file_name.is_empty()
            || file_name.len() > 1024
            || file_name
                .chars()
                .any(|c| c.is_control() || ['/', '\\', ':'].contains(&c))
        {
            return Err(FileInputError::UnsupportedFormat);
        }
        let csv = match file_name
            .rsplit_once('.')
            .map(|(_, s)| s.to_ascii_lowercase())
            .as_deref()
        {
            Some("txt") => false,
            Some("csv") => true,
            _ => return Err(FileInputError::UnsupportedFormat),
        };
        let (content, encoding) = match bytes.strip_prefix(b"\xef\xbb\xbf") {
            Some(content) => (content, "UTF-8 BOM"),
            None => (bytes, "UTF-8"),
        };
        let text = std::str::from_utf8(content).map_err(|_| FileInputError::Encoding)?;
        validate_text(text)?;
        let (records, min_columns, max_columns) = if csv {
            csv_shape(text)?
        } else {
            let count = text.lines().count();
            if count > MAX_RECORDS {
                return Err(FileInputError::TooLarge);
            }
            (count, 1, 1)
        };
        Ok(Self {
            candidate_id,
            evidence: FileEvidence {
                file_name,
                media_type: if csv { "text/csv" } else { "text/plain" }.into(),
                encoding: encoding.into(),
                sha256: format!("{:x}", Sha256::digest(bytes)),
                bytes: bytes.len(),
                text: text.into(),
                records,
                min_columns,
                max_columns,
                validator: "source-text-v1".into(),
            },
        })
    }

    pub fn evidence(&self) -> &FileEvidence {
        &self.evidence
    }

    pub fn review(
        &self,
        expected_id: &str,
        reviewed_text: String,
    ) -> Result<ReviewedFile, FileInputError> {
        if expected_id != self.candidate_id {
            return Err(FileInputError::StaleCandidate);
        }
        validate_text(&reviewed_text)?;
        Ok(ReviewedFile {
            candidate_id: self.candidate_id.clone(),
            evidence: self.evidence.clone(),
            reviewed_text,
        })
    }
}

fn validate_text(text: &str) -> Result<(), FileInputError> {
    if text.len() > MAX_FILE_BYTES {
        return Err(FileInputError::TooLarge);
    }
    if text.trim().is_empty() {
        return Err(FileInputError::Empty);
    }
    if text
        .chars()
        .any(|c| c.is_control() && !['\r', '\n', '\t'].contains(&c))
    {
        return Err(FileInputError::ControlCharacter);
    }
    Ok(())
}

// Conservative comma/double-quote syntax validation only. Preserve every source
// byte; allow variable section widths (e.g. Activity Statements), never evaluate
// formulas, infer headers or coerce financial cells. Other dialects need V03.
fn csv_shape(text: &str) -> Result<(usize, usize, usize), FileInputError> {
    #[derive(Clone, Copy)]
    enum State {
        Start,
        Plain,
        Quoted,
        Closed,
    }
    let mut state = State::Start;
    let (mut records, mut columns, mut min, mut max) = (0, 1, usize::MAX, 0);
    let mut at_record_start = true;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if matches!(state, State::Quoted) {
            if ch == '"' {
                state = State::Closed;
            }
            continue;
        }
        match ch {
            '"' => {
                state = match state {
                    State::Start | State::Closed => State::Quoted,
                    _ => return Err(FileInputError::CsvSyntax),
                };
                at_record_start = false;
            }
            ',' => {
                columns += 1;
                state = State::Start;
                at_record_start = false;
            }
            '\r' | '\n' => {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                records += 1;
                min = min.min(columns);
                max = max.max(columns);
                columns = 1;
                state = State::Start;
                at_record_start = true;
            }
            _ => {
                if matches!(state, State::Closed) {
                    return Err(FileInputError::CsvSyntax);
                }
                state = State::Plain;
                at_record_start = false;
            }
        }
        if columns > MAX_COLUMNS || records > MAX_RECORDS {
            return Err(FileInputError::TooLarge);
        }
    }
    if matches!(state, State::Quoted) {
        return Err(FileInputError::CsvSyntax);
    }
    if !at_record_start {
        records += 1;
        min = min.min(columns);
        max = max.max(columns);
    }
    if records > MAX_RECORDS {
        return Err(FileInputError::TooLarge);
    }
    Ok((records, min, max))
}
