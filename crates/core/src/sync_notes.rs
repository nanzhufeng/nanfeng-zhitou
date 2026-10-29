//! Research annotation replica facts. No research publication, AI or financial writes.
use crate::identity::valid_id;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub research_id: String,
    pub fingerprint: String,
    pub title: String,
    pub body: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub id: String,
    pub owner: String,
    pub group: String,
    pub device: String,
    pub sequence: u64,
    pub object: String,
    pub parents: Vec<String>,
    pub source: Source,
    pub text: Option<String>,
    pub created_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub object: String,
    pub heads: Vec<Operation>,
    pub conflict: bool,
    pub deleted: bool,
}
pub fn notes(h: &[Operation]) -> Vec<Note> {
    let objects = h
        .iter()
        .map(|o| o.object.clone())
        .collect::<std::collections::BTreeSet<_>>();
    objects
        .into_iter()
        .map(|object| {
            let mut heads: Vec<_> = h
                .iter()
                .filter(|o| o.object == object && !h.iter().any(|n| n.parents.contains(&o.id)))
                .cloned()
                .collect();
            heads.sort_by(|a, b| a.id.cmp(&b.id));
            let conflict = heads.len() > 1;
            let deleted = heads.len() == 1 && heads[0].text.is_none();
            Note {
                object,
                heads,
                conflict,
                deleted,
            }
        })
        .collect()
}
pub fn append(
    h: &mut Vec<Operation>,
    o: &Operation,
    owner: &str,
    group: &str,
    members: &[String],
    source: &Source,
) -> Result<bool, String> {
    if let Some(old) = h.iter().find(|v| v.id == o.id) {
        return if old == o {
            Ok(false)
        } else {
            Err("操作ID冲突".into())
        };
    }
    if ![
        &o.id,
        &o.object,
        &o.device,
        &o.group,
        &o.owner,
        &source.research_id,
    ]
    .iter()
    .all(|id| valid_id(id))
        || o.owner != owner
        || o.group != group
        || !members.contains(&o.device)
        || &o.source != source
        || source.fingerprint.len() != 64
        || source.title.trim().is_empty()
        || source.body.len() > 32768
        || o.created_ms < 0
        || o.sequence == 0
        || o.text
            .as_ref()
            .is_some_and(|s| s.trim().is_empty() || s.len() > 8192 || s.contains('\0'))
    {
        return Err("批注归属、研究锚点或内容无效".into());
    }
    let prior = h
        .iter()
        .filter(|v| v.device == o.device)
        .map(|v| v.sequence)
        .max()
        .unwrap_or(0);
    if o.sequence != prior + 1 {
        return Err("设备操作序号缺口或乱序".into());
    }
    let unique = o.parents.iter().collect::<std::collections::BTreeSet<_>>();
    if unique.len() != o.parents.len()
        || o.parents
            .iter()
            .any(|p| !h.iter().any(|v| &v.id == p && v.object == o.object))
    {
        return Err("父版本缺失或重复".into());
    }
    if o.parents.is_empty() && h.iter().any(|v| v.object == o.object) {
        return Err("已有批注不能无父版本重建".into());
    }
    h.push(o.clone());
    Ok(true)
}
pub fn edit(h: &[Operation], mut o: Operation, resolve: bool) -> Result<Operation, String> {
    let n = notes(h).into_iter().find(|n| n.object == o.object);
    if let Some(n) = n {
        if n.conflict && !resolve {
            return Err("存在并发版本，请明确审阅全部冲突后解决".into());
        }
        o.parents = n.heads.iter().map(|v| v.id.clone()).collect();
    }
    Ok(o)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(n: u8) -> String {
        format!("{n:032x}")
    }
    #[test]
    fn concurrent_delete_and_stale_edit_require_review_instead_of_resurrection() {
        let src = Source {
            research_id: id(7),
            fingerprint: "a".repeat(64),
            title: "research".into(),
            body: "reference".into(),
        };
        let base = Operation {
            id: id(1),
            owner: id(9),
            group: id(8),
            device: id(4),
            sequence: 1,
            object: id(6),
            parents: vec![],
            source: src.clone(),
            text: Some("initial".into()),
            created_ms: 1,
        };
        let members = vec![id(4), id(5)];
        let mut h = vec![];
        append(&mut h, &base, &id(9), &id(8), &members, &src).unwrap();
        let mut deletion = base.clone();
        deletion.id = id(2);
        deletion.sequence = 2;
        deletion.parents = vec![base.id.clone()];
        deletion.text = None;
        append(&mut h, &deletion, &id(9), &id(8), &members, &src).unwrap();
        let mut stale = base.clone();
        stale.id = id(3);
        stale.device = id(5);
        stale.parents = vec![base.id.clone()];
        stale.text = Some("offline stale edit".into());
        append(&mut h, &stale, &id(9), &id(8), &members, &src).unwrap();
        let n = notes(&h);
        assert!(n[0].conflict);
        assert!(n[0].heads.iter().any(|o| o.text.is_none()));
        assert!(edit(&h, base.clone(), false).is_err());
        let before = h.clone();
        assert!(!append(&mut h, &base, &id(9), &id(8), &members, &src).unwrap());
        assert_eq!(before, h);
    }
}
