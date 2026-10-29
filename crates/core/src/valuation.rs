//! Deterministic, versioned enterprise FCFF multiple valuation and advisory conditions.
#[path = "valuation_types.rs"]
mod types;
use crate::{
    decimal::DecimalValue as D,
    identity::valid_id,
    research::{
        self, fingerprint, EvidenceAnchor, ResearchActor, ResearchEvidence, ResearchFact,
        ResearchScope, ThesisPublication,
    },
    securities::IdentitySnapshot,
};
use rust_decimal::Decimal;
pub use types::*;
#[path = "valuation_price_comparison.rs"]
mod price_comparison;
pub use price_comparison::*;
type Result<T> = std::result::Result<T, ValuationError>;
fn text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 4096 && !s.contains('\0')
}
fn time(t: i64) -> bool {
    (0..=253_402_300_799_999).contains(&t)
}
fn currency(s: &str) -> bool {
    s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase())
}
fn dec(n: i64) -> D {
    D::from_decimal(Decimal::from(n))
}
fn nonnegative(v: D) -> bool {
    v.decimal() >= Decimal::ZERO
}
fn positive(v: D) -> bool {
    v.decimal() > Decimal::ZERO
}
fn fingerprint_text(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}
fn fraction(v: D) -> bool {
    nonnegative(v) && v.decimal() < Decimal::ONE
}
fn one_percent() -> D {
    D::from_decimal(Decimal::new(1, 2))
}
fn add(a: D, b: D) -> Option<D> {
    a.checked_add_exact(b).ok()
}
fn sub(a: D, b: D) -> Option<D> {
    a.checked_sub_exact(b).ok()
}
// Exact coefficient multiplication: reject scale reduction or coefficient overflow.
fn mul(a: D, b: D) -> Option<D> {
    let a = a.decimal().normalize();
    let b = b.decimal().normalize();
    let mut m = a.mantissa().checked_mul(b.mantissa())?;
    let mut s = a.scale() + b.scale();
    while s > 0 && m % 10 == 0 {
        m /= 10;
        s -= 1;
    }
    Decimal::try_from_i128_with_scale(m, s)
        .ok()
        .map(D::from_decimal)
}
// Positive rational to 6 decimals, midpoint away from zero. No float or double rounding.
fn div6(a: D, b: D) -> Option<D> {
    if !nonnegative(a) || !positive(b) {
        return None;
    }
    let a = a.decimal().normalize();
    let b = b.decimal().normalize();
    let shift = 6 + b.scale() as i32 - a.scale() as i32;
    let mut n = a.mantissa();
    let mut d = b.mantissa();
    if shift >= 0 {
        n = n.checked_mul(10i128.checked_pow(shift as u32)?)?;
    } else {
        d = d.checked_mul(10i128.checked_pow((-shift) as u32)?)?;
    }
    let q = n / d;
    let rem = n % d;
    let threshold = d / 2 + d % 2;
    let rounded = q.checked_add(i128::from(rem >= threshold))?;
    Decimal::try_from_i128_with_scale(rounded, 6)
        .ok()
        .map(D::from_decimal)
}
fn unit(u: Unit) -> D {
    dec(match u {
        Unit::Units => 1,
        Unit::Thousands => 1000,
        Unit::Millions => 1_000_000,
    })
}
fn evidence<'a>(
    r: &'a [ResearchFact],
    a: &EvidenceAnchor,
    s: &ResearchScope,
    known: i64,
) -> Result<&'a ResearchEvidence> {
    let e = r
        .iter()
        .find_map(|f| match f {
            ResearchFact::Evidence(e) if e.id == a.evidence_id => Some(e),
            _ => None,
        })
        .ok_or(ValuationError::Invalid)?;
    if &e.scope != s || fingerprint(e) != a.fingerprint || e.collected_ms > known {
        return Err(ValuationError::Invalid);
    }
    Ok(e)
}
fn thesis<'a>(
    r: &'a [ResearchFact],
    a: &VersionAnchor,
    s: &ResearchScope,
    known: i64,
) -> Result<&'a ThesisPublication> {
    let p = r
        .iter()
        .find_map(|f| match f {
            ResearchFact::Publication(p) if p.id == a.id => Some(p),
            _ => None,
        })
        .ok_or(ValuationError::Invalid)?;
    if &p.frozen_candidate.scope != s || fingerprint(p) != a.fingerprint || p.confirmed_ms > known {
        return Err(ValuationError::Invalid);
    }
    Ok(p)
}
fn latest_thesis<'a>(
    r: &'a [ResearchFact],
    p: &ThesisPublication,
) -> Option<&'a ThesisPublication> {
    r.iter().rev().find_map(|f| match f {
        ResearchFact::Publication(v)
            if v.frozen_candidate.thesis_id == p.frozen_candidate.thesis_id
                && v.frozen_candidate.branch == p.frozen_candidate.branch =>
        {
            Some(v)
        }
        _ => None,
    })
}
fn candidate_valid(c: &ValuationCandidate, r: &[ResearchFact], b: &IdentitySnapshot) -> Result<()> {
    c.scope.validate(b)?;
    if !valid_id(&c.id)
        || !valid_id(&c.valuation_id)
        || c.base_publication.as_ref().is_some_and(|s| !valid_id(s))
        || !time(c.created_ms)
        || !time(c.as_of_ms)
        || c.as_of_ms > c.created_ms
        || c.forecast_start_ms != c.as_of_ms
        || !time(c.forecast_end_ms)
        || !forecast_period_valid(c)
        || !time(c.valid_until_ms)
        || c.valid_until_ms < c.created_ms
        || !text(&c.reason)
        || !text(&c.applicability_reason)
        || c.assumptions.is_empty()
        || c.risks.is_empty()
        || c.assumptions.len() > 128
        || c.risks.len() > 128
        || !c.assumptions.iter().chain(&c.risks).all(|s| text(s))
        || c.financial_evidence.len() > 128
    {
        return Err(ValuationError::Invalid);
    }
    match &c.author {
        ResearchActor::Human { .. } => research::require_human(&c.author, &c.scope)?,
        ResearchActor::Ai {
            model,
            prompt_version,
        } if text(model) && text(prompt_version) => {}
        _ => return Err(ValuationError::Invalid),
    }
    thesis(r, &c.thesis, &c.scope, c.as_of_ms)?;
    let mut seen = std::collections::BTreeSet::new();
    for a in &c.financial_evidence {
        evidence(r, a, &c.scope, c.as_of_ms)?;
        if !seen.insert(&a.evidence_id) {
            return Err(ValuationError::Invalid);
        }
    }
    Ok(())
}
fn forecast_period_valid(c: &ValuationCandidate) -> bool {
    let Some(duration_ms) = c.forecast_end_ms.checked_sub(c.forecast_start_ms) else {
        return false;
    };
    let day_ms = 86_400_000i64;
    match c.model {
        ValuationModel::FcffDcf => {
            // A DCF period is an explicit count of annual FCFF observations. A calendar year may
            // contain one leap day, so the whole horizon may contain 365..=366 days per year.
            let Some(dcf) = &c.dcf else {
                return true;
            };
            let years = dcf.scenarios[0].annual_fcff.len();
            years > 0
                && years <= 10
                && dcf.scenarios.iter().all(|s| s.annual_fcff.len() == years)
                && (years as i64)
                    .checked_mul(365 * day_ms)
                    .is_some_and(|min| duration_ms >= min)
                && (years as i64)
                    .checked_mul(366 * day_ms)
                    .is_some_and(|max| duration_ms <= max)
        }
        _ => (365..=366).any(|days| duration_ms == days * day_ms),
    }
}
fn formula_version(model: ValuationModel) -> &'static str {
    match model {
        ValuationModel::FcffForwardMultiple => VALUATION_VERSION,
        ValuationModel::PriceEarnings => PE_FORWARD_VERSION,
        ValuationModel::EquityFreeCashFlowMultiple => EQUITY_FCF_FORWARD_VERSION,
        ValuationModel::FcffDcf => FCFF_DCF_VERSION,
    }
}
fn applicable_model(model: ValuationModel, applicability: Applicability) -> bool {
    match model {
        // Direct per-share equity models do not infer enterprise value. A financial business
        // may therefore use them when its normalized per-share input is explicitly supplied.
        ValuationModel::PriceEarnings | ValuationModel::EquityFreeCashFlowMultiple => matches!(
            applicability,
            Applicability::NormalizedPositiveNonFinancial | Applicability::FinancialBusiness
        ),
        // The current FCFF implementations retain the non-financial gate until a dedicated
        // financial-business FCFF/DCF contract exists; never silently reuse the direct model.
        ValuationModel::FcffForwardMultiple | ValuationModel::FcffDcf => {
            applicability == Applicability::NormalizedPositiveNonFinancial
        }
    }
}
fn compute_fcff(c: &ValuationCandidate) -> Option<ComputedValues> {
    if c.dcf.is_some() || c.per_share_scenarios.is_some() {
        return None;
    }
    let money = unit(c.monetary_unit?);
    let shares_unit = unit(c.share_unit?);
    let cash = c.excess_cash?;
    let debt = c.interest_bearing_debt?;
    let basic = c.basic_shares?;
    let dilution = c.incremental_dilution?;
    if !nonnegative(cash) || !nonnegative(debt) || !positive(basic) || !nonnegative(dilution) {
        return None;
    }
    let net_cash = mul(sub(cash, debt)?, money)?;
    let shares = mul(add(basic, dilution)?, shares_unit)?;
    let ideal = c.ideal_margin?;
    let attractive = c.attractive_margin?;
    if !fraction(ideal) || !fraction(attractive) || attractive.decimal() <= ideal.decimal() {
        return None;
    }
    let mut f = [dec(0); 3];
    let mut m = [dec(0); 3];
    for i in 0..3 {
        f[i] = mul(c.scenarios[i].fcff?, money)?;
        m[i] = c.scenarios[i].multiple?;
        if !positive(f[i]) || !positive(m[i]) {
            return None;
        }
    }
    if !(0..2).all(|i| f[i].decimal() <= f[i + 1].decimal() && m[i].decimal() <= m[i + 1].decimal())
    {
        return None;
    }
    let mut equities = [dec(0); 3];
    let mut values = [dec(0); 3];
    let mut matrix = [[dec(0); 3]; 3];
    for row in 0..3 {
        for (col, multiple) in m.iter().enumerate() {
            let equity = add(mul(f[row], *multiple)?, net_cash)?;
            if !positive(equity) {
                return None;
            }
            matrix[row][col] = div6(equity, shares)?;
            if row == col {
                equities[row] = equity;
                values[row] = matrix[row][col];
            }
        }
    }
    if values[0] == values[2] {
        return None;
    } // A degenerate scenario set must not masquerade as a range.
    let ideal_factor = sub(dec(1), ideal)?;
    let attractive_factor = sub(dec(1), attractive)?;
    Some(ComputedValues {
        model: ValuationModel::FcffForwardMultiple,
        currency: c.currency.clone()?,
        diluted_shares: Some(shares),
        net_cash: Some(net_cash),
        scenarios: values,
        fair_range: [values[0], values[2]],
        ideal_range: [
            div6(mul(equities[0], ideal_factor)?, shares)?,
            div6(mul(equities[2], ideal_factor)?, shares)?,
        ],
        attractive_price: div6(mul(equities[0], attractive_factor)?, shares)?,
        sensitivity: matrix,
    })
}
fn compute_direct_equity_multiple(
    c: &ValuationCandidate,
    model: ValuationModel,
) -> Option<ComputedValues> {
    if !matches!(
        model,
        ValuationModel::PriceEarnings | ValuationModel::EquityFreeCashFlowMultiple
    ) || c.monetary_unit.is_some()
        || c.share_unit.is_some()
        || c.excess_cash.is_some()
        || c.interest_bearing_debt.is_some()
        || c.basic_shares.is_some()
        || c.incremental_dilution.is_some()
        || c.dcf.is_some()
    {
        return None;
    }
    let ideal = c.ideal_margin?;
    let attractive = c.attractive_margin?;
    if !fraction(ideal) || !fraction(attractive) || attractive.decimal() <= ideal.decimal() {
        return None;
    }
    let scenarios = c.per_share_scenarios.as_ref()?;
    let inputs = [
        scenarios[0].value?,
        scenarios[1].value?,
        scenarios[2].value?,
    ];
    let multiples = [
        scenarios[0].multiple?,
        scenarios[1].multiple?,
        scenarios[2].multiple?,
    ];
    if !inputs
        .iter()
        .chain(multiples.iter())
        .all(|value| positive(*value))
    {
        return None;
    }
    let mut values = [dec(0); 3];
    let mut matrix = [[dec(0); 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            matrix[row][col] = mul(inputs[row], multiples[col])?;
        }
        values[row] = matrix[row][row];
    }
    if !(0..2).all(|i| {
        values[i].decimal() <= values[i + 1].decimal()
            && multiples[i].decimal() <= multiples[i + 1].decimal()
    }) || values[0] == values[2]
    {
        return None;
    }
    let ideal_factor = sub(dec(1), ideal)?;
    let attractive_factor = sub(dec(1), attractive)?;
    Some(ComputedValues {
        model,
        currency: c.currency.clone()?,
        diluted_shares: None,
        net_cash: None,
        scenarios: values,
        fair_range: [values[0], values[2]],
        ideal_range: [mul(values[0], ideal_factor)?, mul(values[2], ideal_factor)?],
        attractive_price: mul(values[0], attractive_factor)?,
        sensitivity: matrix,
    })
}
fn dcf_enterprise_value(scenario: &DcfScenario, money: D, discount_rate: D) -> Option<D> {
    let growth = scenario.terminal_growth?;
    if !positive(discount_rate)
        || !fraction(discount_rate)
        || !fraction(growth)
        || growth.decimal() >= discount_rate.decimal()
        || scenario.annual_fcff.is_empty()
        || scenario.annual_fcff.len() > 10
        || !scenario.annual_fcff.iter().all(|v| positive(*v))
    {
        return None;
    }
    let mut enterprise_value = dec(0);
    let mut discount_factor = dec(1);
    let discount_base = add(dec(1), discount_rate)?;
    for fcff in &scenario.annual_fcff {
        discount_factor = mul(discount_factor, discount_base)?;
        enterprise_value = add(enterprise_value, div6(mul(*fcff, money)?, discount_factor)?)?;
    }
    let terminal_cash_flow = mul(*scenario.annual_fcff.last()?, add(dec(1), growth)?)?;
    let terminal_value = div6(mul(terminal_cash_flow, money)?, sub(discount_rate, growth)?)?;
    add(enterprise_value, div6(terminal_value, discount_factor)?)
}
fn compute_fcff_dcf(c: &ValuationCandidate) -> Option<ComputedValues> {
    if c.per_share_scenarios.is_some()
        || c.scenarios
            .iter()
            .any(|s| s.fcff.is_some() || s.multiple.is_some())
    {
        return None;
    }
    let dcf = c.dcf.as_ref()?;
    let discount_rate = dcf.discount_rate?;
    let money = unit(c.monetary_unit?);
    let shares_unit = unit(c.share_unit?);
    let cash = c.excess_cash?;
    let debt = c.interest_bearing_debt?;
    let basic = c.basic_shares?;
    let dilution = c.incremental_dilution?;
    let ideal = c.ideal_margin?;
    let attractive = c.attractive_margin?;
    if !nonnegative(cash)
        || !nonnegative(debt)
        || !positive(basic)
        || !nonnegative(dilution)
        || !fraction(ideal)
        || !fraction(attractive)
        || attractive.decimal() <= ideal.decimal()
    {
        return None;
    }
    let years = dcf.scenarios[0].annual_fcff.len();
    if years == 0 || years > 10 || !dcf.scenarios.iter().all(|s| s.annual_fcff.len() == years) {
        return None;
    }
    let net_cash = mul(sub(cash, debt)?, money)?;
    let shares = mul(add(basic, dilution)?, shares_unit)?;
    let sensitivity_rates = [
        sub(discount_rate, one_percent())?,
        discount_rate,
        add(discount_rate, one_percent())?,
    ];
    let mut equities = [dec(0); 3];
    let mut values = [dec(0); 3];
    let mut matrix = [[dec(0); 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            let equity = add(
                dcf_enterprise_value(&dcf.scenarios[row], money, sensitivity_rates[col])?,
                net_cash,
            )?;
            if !positive(equity) {
                return None;
            }
            matrix[row][col] = div6(equity, shares)?;
            if col == 1 {
                equities[row] = equity;
                values[row] = matrix[row][col];
            }
        }
    }
    if !(0..2).all(|i| values[i].decimal() <= values[i + 1].decimal()) || values[0] == values[2] {
        return None;
    }
    let ideal_factor = sub(dec(1), ideal)?;
    let attractive_factor = sub(dec(1), attractive)?;
    Some(ComputedValues {
        model: ValuationModel::FcffDcf,
        currency: c.currency.clone()?,
        diluted_shares: Some(shares),
        net_cash: Some(net_cash),
        scenarios: values,
        fair_range: [values[0], values[2]],
        ideal_range: [
            div6(mul(equities[0], ideal_factor)?, shares)?,
            div6(mul(equities[2], ideal_factor)?, shares)?,
        ],
        attractive_price: div6(mul(equities[0], attractive_factor)?, shares)?,
        sensitivity: matrix,
    })
}
fn compute(c: &ValuationCandidate) -> Option<ComputedValues> {
    match c.model {
        ValuationModel::FcffForwardMultiple => compute_fcff(c),
        model @ (ValuationModel::PriceEarnings | ValuationModel::EquityFreeCashFlowMultiple) => {
            compute_direct_equity_multiple(c, model)
        }
        ValuationModel::FcffDcf => compute_fcff_dcf(c),
    }
}
pub fn calculate(
    c: &ValuationCandidate,
    r: &[ResearchFact],
    b: &IdentitySnapshot,
) -> Result<ValuationCalculation> {
    research::validate_history(r, b)?;
    candidate_valid(c, r, b)?;
    let p = thesis(r, &c.thesis, &c.scope, c.as_of_ms)?;
    let mut sources = vec![];
    let mut issues = vec![];
    for a in &c.financial_evidence {
        let e = evidence(r, a, &c.scope, c.as_of_ms)?;
        let origin = r
            .iter()
            .find(|f| matches!(f,ResearchFact::Original(o) if o.id==e.original_report_id))
            .ok_or(ValuationError::Invalid)?;
        if e.kind != research::EvidenceKind::PublicFact
            || e.applicable_from_ms > c.as_of_ms
            || e.applicable_to_ms.is_some_and(|t| t < c.as_of_ms)
        {
            issues.push("financial_evidence_not_applicable_public_fact".into());
        }
        sources.push((e, origin));
    }
    if sources.is_empty() {
        issues.push("missing_financial_evidence".into())
    }
    if !applicable_model(c.model, c.applicability) {
        issues.push("model_not_applicable".into())
    }
    if !c.currency.as_ref().is_some_and(|s| currency(s)) {
        issues.push("missing_or_invalid_currency".into())
    }
    let status = if issues.is_empty() {
        match compute(c) {
            Some(v) => CalculationStatus::Computed(Box::new(v)),
            None => CalculationStatus::Unknown(vec![
                "missing_invalid_degenerate_or_unrepresentable_numeric_inputs".into(),
            ]),
        }
    } else {
        CalculationStatus::Unknown(issues)
    };
    Ok(ValuationCalculation {
        formula_version: formula_version(c.model).into(),
        candidate_fingerprint: fingerprint(c),
        source_fingerprint: fingerprint(&(p, sources)),
        status,
    })
}
pub fn review_fingerprint(h: &[ValuationFact], r: &[ResearchFact], id: &str) -> String {
    fingerprint(&(VALUATION_VERSION, "human-review", id, h, r))
}
fn latest<'a>(h: &'a [ValuationFact], valuation_id: &str) -> Option<&'a ValuationPublication> {
    h.iter().rev().find_map(|f| match f {
        ValuationFact::Publication(p) if p.frozen_candidate.valuation_id == valuation_id => Some(p),
        _ => None,
    })
}
fn build_publication(
    h: &[ValuationFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
    cmd: &PublishValuation,
    actor: &ResearchActor,
) -> Result<ValuationPublication> {
    let c = h
        .iter()
        .find_map(|f| match f {
            ValuationFact::Candidate(c) if c.id == cmd.candidate_id => Some(c),
            _ => None,
        })
        .ok_or(ValuationError::Invalid)?;
    research::require_human(actor, &c.scope)?;
    let prior = latest(h, &c.valuation_id);
    let p = thesis(r, &c.thesis, &c.scope, c.as_of_ms)?;
    if c.base_publication.as_deref() != prior.map(|p| p.id.as_str())
        || latest_thesis(r, p).map(|p| p.id.as_str()) != Some(p.id.as_str())
    {
        return Err(ValuationError::Conflict);
    }
    if !valid_id(&cmd.id)
        || h.iter().any(|f| f.id() == cmd.id)
        || !time(cmd.confirmed_ms)
        || cmd.confirmed_ms < c.created_ms
        || cmd.confirmed_ms > c.valid_until_ms
        || !text(&cmd.reason)
        || h.iter().any(|f| f.recorded_ms() > cmd.confirmed_ms)
        || r.iter().any(|f| f.recorded_ms() > cmd.confirmed_ms)
    {
        return Err(ValuationError::Invalid);
    }
    let calc = calculate(c, r, b)?;
    if !matches!(calc.status, CalculationStatus::Computed(_)) {
        return Err(ValuationError::Unknown);
    }
    let review = review_fingerprint(h, r, &c.id);
    if cmd.expected_calculation_fingerprint != fingerprint(&calc)
        || cmd.expected_review_fingerprint != review
    {
        return Err(ValuationError::Conflict);
    }
    Ok(ValuationPublication {
        id: cmd.id.clone(),
        frozen_candidate: Box::new(c.clone()),
        calculation: calc,
        version: prior
            .map_or(Some(1), |p| p.version.checked_add(1))
            .ok_or(ValuationError::Invalid)?,
        research_count: r.len(),
        review_fingerprint: review,
        confirmed_by: c.scope.owner.clone(),
        confirmed_ms: cmd.confirmed_ms,
        reason: cmd.reason.clone(),
    })
}
pub fn prepare_publication(
    h: &[ValuationFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
    cmd: &PublishValuation,
    actor: &ResearchActor,
) -> Result<ValuationPublication> {
    validate_history(h, r, b)?;
    build_publication(h, r, b, cmd, actor)
}
fn published<'a>(
    h: &'a [ValuationFact],
    a: &VersionAnchor,
    s: &ResearchScope,
    t: i64,
) -> Result<&'a ValuationPublication> {
    let p = h
        .iter()
        .find_map(|f| match f {
            ValuationFact::Publication(p) if p.id == a.id => Some(p),
            _ => None,
        })
        .ok_or(ValuationError::Invalid)?;
    if &p.frozen_candidate.scope != s || fingerprint(p) != a.fingerprint || p.confirmed_ms > t {
        return Err(ValuationError::Invalid);
    }
    Ok(p)
}
pub fn validate_append(
    h: &[ValuationFact],
    f: &ValuationFact,
    r: &[ResearchFact],
    b: &IdentitySnapshot,
) -> Result<()> {
    f.scope().validate(b)?;
    if !valid_id(f.id())
        || !time(f.recorded_ms())
        || h.iter().any(|v| {
            v.scope() != f.scope()
                || v.id() == f.id()
                || v.dedup_key() == f.dedup_key()
                || v.recorded_ms() > f.recorded_ms()
        })
        || r.iter().any(|v| v.scope() != f.scope())
    {
        return Err(ValuationError::Invalid);
    }
    match f {
        ValuationFact::Candidate(c) => {
            candidate_valid(c, r, b)?;
            if c.base_publication.as_deref() != latest(h, &c.valuation_id).map(|p| p.id.as_str()) {
                return Err(ValuationError::Conflict);
            }
        }
        ValuationFact::Publication(p) => {
            let historical = r.get(..p.research_count).ok_or(ValuationError::Invalid)?;
            let cmd = PublishValuation {
                id: p.id.clone(),
                candidate_id: p.frozen_candidate.id.clone(),
                expected_calculation_fingerprint: fingerprint(&p.calculation),
                expected_review_fingerprint: p.review_fingerprint.clone(),
                confirmed_ms: p.confirmed_ms,
                reason: p.reason.clone(),
            };
            let expected = build_publication(
                h,
                historical,
                b,
                &cmd,
                &ResearchActor::Human {
                    user_id: p.confirmed_by.clone(),
                },
            )?;
            if &expected != p {
                return Err(ValuationError::Conflict);
            }
        }
        ValuationFact::Observation(o) => {
            if o.recorded_by != o.scope.owner
                || !text(&o.assessment_reason)
                || !time(o.observed_ms)
                || o.observed_ms > o.recorded_ms
                || !time(o.valid_until_ms)
                || o.valid_until_ms < o.recorded_ms
            {
                return Err(ValuationError::Invalid);
            }
            if let Some(source) = &o.portfolio_source {
                if source.version != OPPORTUNITY_PORTFOLIO_SOURCE_VERSION
                    || !valid_id(&source.summary_id)
                    || !fingerprint_text(&source.summary_fingerprint)
                    || !time(source.as_of_ms)
                    || source.as_of_ms != o.observed_ms
                    || !currency(&source.report_currency)
                    || !nonnegative(source.investable_cash)
                    || !positive(source.portfolio_value)
                    || !nonnegative(source.position_value)
                    || source.position_value.decimal() > source.portfolio_value.decimal()
                    || !fingerprint_text(&source.position_projection_fingerprint)
                    || !fingerprint_text(&source.market_input_fingerprint)
                    || o.investable_cash.is_some()
                    || o.portfolio_value.is_some()
                    || o.position_value.is_some()
                    || o.concentration_value.is_some()
                {
                    return Err(ValuationError::Invalid);
                }
                if let Some(concentration) = &source.concentration_source {
                    let valid_mapping = concentration.version
                        == OPPORTUNITY_CONCENTRATION_SOURCE_VERSION
                        && text(&concentration.category)
                        && positive(concentration.category_value)
                        && concentration.mappings.len() <= 256
                        && !concentration.mappings.is_empty()
                        && fingerprint_text(&concentration.mapping_fingerprint)
                        && concentration.mappings.iter().all(|mapping| {
                            valid_id(&mapping.catalog)
                                && valid_id(&mapping.instrument)
                                && text(&mapping.category)
                                && positive(mapping.position_value)
                        })
                        && !concentration.mappings.windows(2).any(|pair| {
                            (&pair[0].catalog, &pair[0].instrument)
                                >= (&pair[1].catalog, &pair[1].instrument)
                        });
                    let category_values: Vec<_> = concentration
                        .mappings
                        .iter()
                        .filter(|mapping| mapping.category == concentration.category)
                        .map(|mapping| mapping.position_value)
                        .collect();
                    if !valid_mapping
                        || category_values.is_empty()
                        || D::checked_sum_exact(&category_values)
                            .map(|value| value != concentration.category_value)
                            .unwrap_or(true)
                        || concentration.category_value.decimal() > source.portfolio_value.decimal()
                    {
                        return Err(ValuationError::Invalid);
                    }
                }
            }
            published(h, &o.valuation, &o.scope, o.observed_ms)?;
            if let Some(a) = &o.price_evidence {
                evidence(r, a, &o.scope, o.observed_ms)?;
            }
        }
    }
    Ok(())
}
pub fn validate_history(
    h: &[ValuationFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
) -> Result<()> {
    research::validate_history(r, b)?;
    for (i, f) in h.iter().enumerate() {
        validate_append(&h[..i], f, r, b)?;
    }
    Ok(())
}
fn state(v: Option<bool>) -> GateState {
    match v {
        Some(true) => GateState::Pass,
        Some(false) => GateState::Fail,
        None => GateState::Unknown,
    }
}
fn add_gate(g: &mut Vec<OpportunityGate>, name: &str, v: Option<bool>, reason: &str) {
    g.push(OpportunityGate {
        name: name.into(),
        state: state(v),
        reason: reason.into(),
    });
}
fn cash(o: &OpportunityObservation) -> Option<bool> {
    let cash = o
        .portfolio_source
        .as_ref()
        .map(|source| source.investable_cash)
        .or(o.investable_cash)?;
    let (budget, reserve) = (o.order_budget?, o.minimum_cash_reserve?);
    if !positive(budget) || !nonnegative(cash) || !nonnegative(reserve) {
        return None;
    }
    Some(sub(cash, budget)?.decimal() >= reserve.decimal())
}
fn liquidity(o: &OpportunityObservation) -> Option<bool> {
    let (budget, capacity) = (o.order_budget?, o.liquidity_capacity?);
    if !positive(budget) || !nonnegative(capacity) {
        return None;
    }
    Some(budget.decimal() <= capacity.decimal())
}
fn exposure(o: &OpportunityObservation, concentrated: bool) -> Option<bool> {
    let total = o
        .portfolio_source
        .as_ref()
        .map(|source| source.portfolio_value)
        .or(o.portfolio_value)?;
    let budget = o.order_budget?;
    let (current, limit) = if concentrated {
        (
            o.portfolio_source
                .as_ref()
                .and_then(|source| source.concentration_source.as_ref())
                .map(|source| source.category_value)
                .or(o.concentration_value)?,
            o.concentration_limit?,
        )
    } else {
        (
            o.portfolio_source
                .as_ref()
                .map(|source| source.position_value)
                .or(o.position_value)?,
            o.position_limit?,
        )
    };
    if !positive(total)
        || !positive(budget)
        || !nonnegative(current)
        || current.decimal() > total.decimal()
        || !fraction(limit)
    {
        return None;
    }
    if concentrated {
        let single = o
            .portfolio_source
            .as_ref()
            .map(|source| source.position_value)
            .or(o.position_value)?;
        if !nonnegative(single) || current.decimal() < single.decimal() {
            return None;
        }
    }
    let max = mul(total, limit)?;
    Some(current.decimal() <= max.decimal() && add(current, budget)?.decimal() <= max.decimal())
}
pub fn report(
    h: &[ValuationFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
    q: &OpportunityRequest,
) -> Result<OpportunityReport> {
    validate_history(h, r, b)?;
    q.scope.validate(b)?;
    if !time(q.as_of_ms) {
        return Err(ValuationError::Invalid);
    }
    let o = h
        .iter()
        .find_map(|f| match f {
            ValuationFact::Observation(o) if o.id == q.observation_id => Some(o),
            _ => None,
        })
        .ok_or(ValuationError::Invalid)?;
    if o.scope != q.scope || o.recorded_ms > q.as_of_ms {
        return Err(ValuationError::Invalid);
    }
    let p = published(h, &o.valuation, &q.scope, q.as_of_ms)?;
    let c = &p.frozen_candidate;
    let CalculationStatus::Computed(values) = &p.calculation.status else {
        return Err(ValuationError::Unknown);
    };
    let mut gates = vec![];
    let price = match (o.price, o.currency.as_ref(), o.price_evidence.as_ref()) {
        (Some(price), Some(currency), Some(anchor))
            if positive(price) && currency == &values.currency =>
        {
            let e = evidence(r, anchor, &o.scope, o.observed_ms)?;
            if e.kind == research::EvidenceKind::PublicFact
                && e.applicable_from_ms <= o.observed_ms
                && e.applicable_to_ms.is_none_or(|t| t >= o.observed_ms)
            {
                Some(price.decimal() <= values.ideal_range[1].decimal())
            } else {
                None
            }
        }
        _ => None,
    };
    add_gate(
        &mut gates,
        "price",
        price,
        "price <= published ideal upper bound; positive sourced price in same currency",
    );
    add_gate(
        &mut gates,
        "freshness",
        if q.as_of_ms <= o.valid_until_ms && q.as_of_ms <= c.valid_until_ms {
            Some(true)
        } else {
            None
        },
        "observation and valuation must both be within explicit validity windows",
    );
    add_gate(
        &mut gates,
        "thesis",
        match o.thesis_health {
            ThesisHealth::Valid => Some(true),
            ThesisHealth::Invalid => Some(false),
            ThesisHealth::Unknown => None,
        },
        "human assessment of frozen thesis invalidation conditions",
    );
    add_gate(
        &mut gates,
        "evidence",
        match o.evidence_quality {
            EvidenceQuality::Complete => Some(true),
            EvidenceQuality::Weak => Some(false),
            EvidenceQuality::Unknown => None,
        },
        "human quality assessment of declared evidence, not automatic truth verification",
    );
    add_gate(
        &mut gates,
        "financials",
        o.latest_financials_processed,
        "latest financial statements reviewed",
    );
    add_gate(
        &mut gates,
        "cooldown",
        o.cooldown_elapsed,
        "user-declared cooling-off rule",
    );
    add_gate(
        &mut gates,
        "cash",
        cash(o),
        "investable cash minus fee-inclusive order budget >= reserve",
    );
    add_gate(
        &mut gates,
        "liquidity",
        liquidity(o),
        "order budget <= declared executable liquidity capacity",
    );
    add_gate(
        &mut gates,
        "position",
        exposure(o, false),
        "current and post-order position <= portfolio value * position limit",
    );
    add_gate(
        &mut gates,
        "concentration",
        exposure(o, true),
        "current and post-order group exposure <= portfolio value * concentration limit",
    );
    let visible: Vec<_> = h
        .iter()
        .filter(|f| f.recorded_ms() <= q.as_of_ms)
        .cloned()
        .collect();
    let new_research = r.iter().skip(p.research_count).any(|f| {
        f.recorded_ms() <= q.as_of_ms
            && matches!(f, ResearchFact::Evidence(_) | ResearchFact::Publication(_))
    });
    let newer_observation=visible.iter().any(|f|matches!(f,ValuationFact::Observation(v) if v.valuation.id==o.valuation.id && v.id!=o.id && v.recorded_ms>=o.recorded_ms));
    add_gate(
        &mut gates,
        "version_review",
        Some(
            !new_research
                && !newer_observation
                && latest(&visible, &c.valuation_id).is_some_and(|v| v.id == p.id),
        ),
        "new evidence, thesis publication, valuation version, or observation requires renewed review",
    );
    let failed = |names: &[&str]| {
        gates
            .iter()
            .any(|g| names.contains(&g.name.as_str()) && g.state == GateState::Fail)
    };
    let status = if failed(&["cash", "liquidity", "position", "concentration"]) {
        OpportunityStatus::Risk
    } else if failed(&[
        "thesis",
        "evidence",
        "financials",
        "cooldown",
        "version_review",
    ]) {
        OpportunityStatus::Review
    } else if gates.iter().any(|g| g.state == GateState::Unknown) {
        OpportunityStatus::Unknown
    } else if price == Some(false) {
        OpportunityStatus::Watching
    } else {
        OpportunityStatus::ReadyForReview
    };
    Ok(OpportunityReport {
        version: VALUATION_VERSION.into(),
        request: q.clone(),
        valuation: o.valuation.clone(),
        thesis: c.thesis.clone(),
        calculation: p.calculation.clone(),
        observation: o.clone(),
        gates,
        status,
        input_fingerprint: fingerprint(&(VALUATION_VERSION, h, r, b, q)),
        blocks_execution_record: false,
    })
}
