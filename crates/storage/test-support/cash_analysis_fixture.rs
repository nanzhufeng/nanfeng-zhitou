//! A frozen interpretation of an already-present synthetic account, including
//! closed-account history. No new financial facts or accounts are invented.
use nanfeng_core::{
    cash_analysis::*,
    cash_projection::*,
    events::{AccountContext, Evidence},
};
use nanfeng_storage::{
    cash_analysis::save_analysis,
    events::{JournalError, read_journal},
    vault::EncryptedDatabase,
};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn source(key: &str) -> Evidence {
    Evidence {
        source: "synthetic-analysis-request".into(),
        natural_key: key.into(),
        version: "1".into(),
        raw: vec![0, 255, 16, 128],
    }
}
pub fn populate(db: &mut EncryptedDatabase, context: &AccountContext) -> Result<(), JournalError> {
    let journal = read_journal(db, context)?;
    let known = journal.records().last().expect("synthetic journal").seq;
    let from = BusinessPoint {
        effective_ms: 0,
        order: 0,
        order_domain: "confirmed".into(),
    };
    let to = BusinessPoint {
        effective_ms: 1000,
        order: 0,
        order_domain: "confirmed".into(),
    };
    let balance = CashBalanceSpec {
        context: context.clone(),
        known_seq: known,
        from: from.clone(),
        to: to.clone(),
        opening: Some(OpeningCash {
            amount: "100".parse().unwrap(),
            evidence: source("opening"),
        }),
    };
    let projected = project_cash(&journal, &balance).expect("synthetic projection");
    let mut spec = CashAnalysisSpec {
        id: id(700),
        recorded_ms: 500,
        balance,
        flows: vec![],
        valuations: vec![
            ValuationPoint {
                id: id(710),
                role: ValuationRole::Opening,
                at: from,
                value: projected.opening,
                confirmed: true,
                recorded_ms: 500,
                evidence: source("valuation-opening"),
            },
            ValuationPoint {
                id: id(711),
                role: ValuationRole::Closing,
                at: to,
                value: projected.closing,
                confirmed: true,
                recorded_ms: 500,
                evidence: source("valuation-closing"),
            },
        ],
    };
    let mut previous = projected.opening;
    for (index, step) in projected.steps.iter().enumerate() {
        spec.flows.push(FlowExplanation {
            event_id: step.event_id.clone(),
            kind: FlowKind::External,
            evidence: source(&format!("flow-{index}")),
        });
        spec.valuations.push(ValuationPoint {
            id: id(720 + index as u32 * 2),
            role: ValuationRole::BeforeFlow {
                event_id: step.event_id.clone(),
            },
            at: step.at.clone(),
            value: previous,
            confirmed: true,
            recorded_ms: 500,
            evidence: source(&format!("before-{index}")),
        });
        spec.valuations.push(ValuationPoint {
            id: id(721 + index as u32 * 2),
            role: ValuationRole::AfterFlow {
                event_id: step.event_id.clone(),
            },
            at: step.at.clone(),
            value: step.balance,
            confirmed: true,
            recorded_ms: 500,
            evidence: source(&format!("after-{index}")),
        });
        previous = step.balance;
    }
    save_analysis(db, spec)?;
    Ok(())
}
