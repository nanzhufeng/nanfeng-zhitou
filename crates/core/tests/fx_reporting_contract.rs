use nanfeng_core::{
    fx_rates::{FxRateObservation, FxStatus},
    fx_reporting::*,
    market_sessions::MarketSessionStatus,
};
#[path = "support/fx_reporting_fixture.rs"]
mod fixture;
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn rates() -> FxInputs {
    FxInputs {
        rates: vec![FxRateObservation {
            id: id(22001),
            base_currency: "USD".into(),
            quote_currency: "EUR".into(),
            rate: Some("0.9".parse().unwrap()),
            effective_ms: 86_400_100,
            recorded_ms: 86_400_101,
            source: "synthetic direct FX".into(),
            semantic_version: "v1".into(),
            status: FxStatus::Official,
        }],
        contexts: vec![FxContext {
            id: id(22002),
            owner: id(22000),
            observation_id: id(22001),
            timezone: "Etc/UTC".into(),
            utc_offset_minutes: 0,
            market_date: "1970-01-02".into(),
            session: MarketSessionStatus::Trading,
            source: "synthetic direct FX".into(),
            evidence: "confirmed synthetic UTC quote calendar".into(),
            confirmed_by: id(22000),
            recorded_ms: 86_400_102,
        }],
    }
}
#[test]
fn direct_rate_converts_exact_amount_without_changing_native_fact() {
    let q = ConversionRequest {
        owner: id(22000),
        base: "USD".into(),
        quote: "EUR".into(),
        amount: "100".parse().unwrap(),
        at_ms: 86_400_110,
        known_ms: 86_400_200,
        max_age_ms: 1000,
    };
    let c = convert(&rates(), &q);
    assert_eq!(c.status, ConversionStatus::Direct);
    assert_eq!(c.native_amount.to_string(), "100");
    assert_eq!(c.amount.unwrap().to_string(), "90");
}

fn shanghai_rates() -> (FxInputs, ConversionRequest) {
    let effective_ms = 86_400_000 + 15 * 3_600_000 + 59 * 60_000;
    let mut i = rates();
    i.rates[0].effective_ms = effective_ms;
    i.rates[0].recorded_ms = effective_ms + 1;
    i.contexts[0].timezone = "Asia/Shanghai".into();
    i.contexts[0].utc_offset_minutes = 480;
    i.contexts[0].market_date = "1970-01-02".into();
    i.contexts[0].recorded_ms = effective_ms + 2;
    let q = ConversionRequest {
        owner: id(22000),
        base: "USD".into(),
        quote: "EUR".into(),
        amount: "100".parse().unwrap(),
        at_ms: effective_ms + 30_000,
        known_ms: effective_ms + 200_000,
        max_age_ms: 180_000,
    };
    (i, q)
}

#[test]
fn explicit_shanghai_fixed_offset_converts_exactly_without_host_timezone() {
    let (i, q) = shanghai_rates();
    let c = convert(&i, &q);
    assert_eq!(c.status, ConversionStatus::Direct, "{:?}", c.issue);
    assert_eq!(c.amount.unwrap().to_string(), "90");
    assert_eq!(c.rate.unwrap().to_string(), "0.9");
    assert_eq!(c.context_ids, vec![id(22002)]);
}

#[test]
fn explicit_ordered_multi_hop_path_freezes_each_direct_leg_and_total_factor() {
    let (mut inputs, request) = shanghai_rates();
    inputs.rates.clear();
    inputs.contexts.clear();
    for (n, base, quote, rate) in [(22011, "USD", "GBP", "0.8"), (22012, "GBP", "EUR", "1.125")] {
        let mut observation = rates().rates.remove(0);
        observation.id = id(n);
        observation.base_currency = base.into();
        observation.quote_currency = quote.into();
        observation.rate = Some(rate.parse().unwrap());
        observation.effective_ms = request.at_ms - 30_000;
        observation.recorded_ms = request.at_ms - 20_000;
        let mut context = rates().contexts.remove(0);
        context.id = id(n + 100);
        context.observation_id = observation.id.clone();
        context.timezone = "Asia/Shanghai".into();
        context.utc_offset_minutes = 480;
        context.market_date = nanfeng_core::market_sessions::market_date_at(
            observation.effective_ms,
            context.utc_offset_minutes,
        )
        .unwrap();
        context.source = observation.source.clone();
        context.recorded_ms = observation.recorded_ms + 1;
        inputs.rates.push(observation);
        inputs.contexts.push(context);
    }
    let path = ExplicitFxPath {
        currencies: vec!["USD".into(), "GBP".into(), "EUR".into()],
    };
    let converted = convert_path(&inputs, &request, &path);
    assert_eq!(converted.status, ConversionStatus::ExplicitPath);
    assert_eq!(converted.amount.unwrap().to_string(), "90");
    assert_eq!(converted.rate.unwrap().to_string(), "0.9");
    assert_eq!(converted.currency_path, path.currencies);
    assert_eq!(converted.legs.len(), 2);
    assert_eq!(converted.legs[0].rate.to_string(), "0.8");
    assert_eq!(converted.legs[1].rate.to_string(), "1.125");
    assert_eq!(converted.observation_ids, vec![id(22011), id(22012)]);
    assert_eq!(converted.context_ids, vec![id(22111), id(22112)]);
}

#[test]
fn report_uses_only_the_declared_path_and_keeps_old_single_hop_json() {
    let inputs = fixture::path_inputs();
    let automatic = report(&fixture::request(), &inputs).unwrap();
    assert_eq!(automatic.status, FxReportStatus::Partial);
    assert!(automatic.holding_total.is_none() && automatic.cash_total.is_none());

    let request = fixture::path_request();
    let current = report(&request, &inputs).unwrap();
    assert_eq!(current.version, PATH_VERSION);
    assert_eq!(
        current.status,
        FxReportStatus::Ready,
        "{:?}",
        current.issues
    );
    assert_eq!(current.holding_total.unwrap().to_string(), "3562.5");
    assert_eq!(current.cash_total.unwrap().to_string(), "590");
    let usd = current
        .cash
        .iter()
        .find(|component| component.native_currency == "USD")
        .unwrap()
        .conversion
        .as_ref()
        .unwrap();
    assert_eq!(usd.status, ConversionStatus::ExplicitPath);
    assert_eq!(usd.currency_path, vec!["USD", "GBP", "EUR"]);
    assert_eq!(usd.legs.len(), 2);
    assert_eq!(current, replay(PATH_VERSION, &request, &inputs).unwrap());

    let mut historical_inputs = fixture::return_inputs();
    let original_rates = std::mem::take(&mut historical_inputs.fx.rates);
    let original_contexts = std::mem::take(&mut historical_inputs.fx.contexts);
    for (index, ((mut first, first_context), second_rate)) in original_rates
        .into_iter()
        .zip(original_contexts)
        .zip(["1.25", "2.5", "5"])
        .enumerate()
    {
        first.quote_currency = "GBP".into();
        first.rate = Some("0.8".parse().unwrap());
        let mut second = first.clone();
        second.id = fixture::id(22601 + index as u32);
        second.base_currency = "GBP".into();
        second.quote_currency = "EUR".into();
        second.rate = Some(second_rate.parse().unwrap());
        let mut second_context = first_context.clone();
        second_context.id = fixture::id(22611 + index as u32);
        second_context.observation_id = second.id.clone();
        historical_inputs.fx.rates.extend([first, second]);
        historical_inputs
            .fx
            .contexts
            .extend([first_context, second_context]);
    }
    let mut historical_request = fixture::return_request();
    historical_request.paths = request.paths.clone();
    let historical = report(&historical_request, &historical_inputs).unwrap();
    assert_eq!(
        historical.returns[0].report_money_pnl.unwrap().to_string(),
        "6240"
    );
    assert!(
        historical.returns[0]
            .conversions
            .iter()
            .all(|(_, conversion)| {
                conversion.status == ConversionStatus::ExplicitPath && conversion.legs.len() == 2
            })
    );

    let legacy = report(&fixture::request(), &fixture::inputs()).unwrap();
    let json = serde_json::to_string(&legacy).unwrap();
    assert!(!json.contains("\"paths\""));
    assert!(!json.contains("\"currency_path\""));
    assert!(!json.contains("\"legs\""));
    assert_eq!(legacy, serde_json::from_str::<FxReport>(&json).unwrap());
}

#[test]
fn path_legs_validate_their_own_fixed_offset_market_dates_at_the_same_instant() {
    let mut inputs = fixture::path_fx();
    let effective_ms = fixture::DAY + 16 * 3_600_000 + 60_000;
    for (index, rate) in inputs.rates.iter_mut().enumerate() {
        rate.effective_ms = effective_ms;
        rate.recorded_ms = effective_ms + 1;
        let context = &mut inputs.contexts[index];
        context.recorded_ms = effective_ms + 2;
        if index == 1 {
            context.timezone = "Etc/UTC".into();
            context.utc_offset_minutes = 0;
        }
        context.market_date =
            nanfeng_core::market_sessions::market_date_at(effective_ms, context.utc_offset_minutes)
                .unwrap();
    }
    assert_ne!(
        inputs.contexts[0].market_date,
        inputs.contexts[1].market_date
    );
    let request = ConversionRequest {
        owner: fixture::id(15000),
        base: "USD".into(),
        quote: "EUR".into(),
        amount: "100".parse().unwrap(),
        at_ms: effective_ms + 30_000,
        known_ms: effective_ms + 200_000,
        max_age_ms: 180_000,
    };
    let conversion = convert_path(
        &inputs,
        &request,
        &ExplicitFxPath {
            currencies: vec!["USD".into(), "GBP".into(), "EUR".into()],
        },
    );
    assert_eq!(
        conversion.status,
        ConversionStatus::ExplicitPath,
        "{:?}",
        conversion.issue
    );
    assert_eq!(conversion.amount.unwrap().to_string(), "90");
}

#[test]
fn explicit_path_never_searches_inverts_falls_back_or_accepts_mixed_contracts() {
    let request = ConversionRequest {
        owner: fixture::id(15000),
        base: "USD".into(),
        quote: "EUR".into(),
        amount: "100".parse().unwrap(),
        at_ms: fixture::DAY + 250,
        known_ms: fixture::DAY + 1000,
        max_age_ms: 1000,
    };
    let path = ExplicitFxPath {
        currencies: vec!["USD".into(), "GBP".into(), "EUR".into()],
    };
    for case in [
        "missing",
        "inverse",
        "mixed",
        "date",
        "quality",
        "human",
        "conflict",
        "expired",
        "future",
        "precision",
    ] {
        let mut inputs = fixture::path_fx();
        let mut request = request.clone();
        match case {
            "missing" => {
                inputs.rates.pop();
                inputs.contexts.pop();
            }
            "inverse" => {
                inputs.rates[1].base_currency = "EUR".into();
                inputs.rates[1].quote_currency = "GBP".into();
            }
            "mixed" => {
                let mut context = inputs.contexts[1].clone();
                context.id = fixture::id(22114);
                context.timezone = "Etc/UTC".into();
                context.utc_offset_minutes = 0;
                context.market_date = nanfeng_core::market_sessions::market_date_at(
                    inputs.rates[1].effective_ms,
                    context.utc_offset_minutes,
                )
                .unwrap();
                inputs.contexts.push(context);
            }
            "date" => inputs.contexts[1].market_date = "1970-01-01".into(),
            "quality" => inputs.rates[1].status = FxStatus::Derived,
            "human" => inputs.contexts[1].confirmed_by = fixture::id(42),
            "conflict" => {
                let mut rate = inputs.rates[1].clone();
                rate.id = fixture::id(22103);
                rate.rate = Some("1.2".parse().unwrap());
                let mut context = inputs.contexts[1].clone();
                context.id = fixture::id(22113);
                context.observation_id = rate.id.clone();
                inputs.rates.push(rate);
                inputs.contexts.push(context);
            }
            "expired" => request.max_age_ms = 1,
            "future" => inputs.rates[1].recorded_ms = request.known_ms + 1,
            "precision" => {
                request.amount = "1".parse().unwrap();
                inputs.rates[0].rate = Some("79228162514264337593543950335".parse().unwrap());
            }
            _ => unreachable!(),
        }
        let conversion = convert_path(&inputs, &request, &path);
        assert_eq!(conversion.status, ConversionStatus::NotAvailable, "{case}");
        assert!(conversion.amount.is_none(), "{case}");
    }

    for currencies in [
        vec!["USD", " Ring", "EUR"],
        vec!["USD", "GBP", "USD", "EUR"],
        vec!["USD", "GBP", "CHF", "JPY", "EUR"],
    ] {
        let invalid = ExplicitFxPath {
            currencies: currencies.into_iter().map(str::to_string).collect(),
        };
        assert_eq!(
            convert_path(&fixture::path_fx(), &request, &invalid).status,
            ConversionStatus::NotAvailable
        );
    }

    let mut inputs = fixture::path_inputs();
    inputs.fx.rates.extend(fixture::fx().rates);
    inputs.fx.contexts.extend(fixture::fx().contexts);
    let mut conflict = inputs.fx.contexts[1].clone();
    conflict.id = fixture::id(22114);
    conflict.timezone = "Etc/UTC".into();
    conflict.utc_offset_minutes = 0;
    conflict.market_date = nanfeng_core::market_sessions::market_date_at(
        inputs.fx.rates[1].effective_ms,
        conflict.utc_offset_minutes,
    )
    .unwrap();
    inputs.fx.contexts.push(conflict);
    let no_fallback = report(&fixture::path_request(), &inputs).unwrap();
    assert_eq!(no_fallback.status, FxReportStatus::Partial);
    assert!(no_fallback.holding_total.is_none());

    let mut ambiguous_request = fixture::path_request();
    ambiguous_request
        .paths
        .push(ambiguous_request.paths[0].clone());
    let ambiguous = report(&ambiguous_request, &fixture::path_inputs()).unwrap();
    assert_eq!(ambiguous.status, FxReportStatus::Partial);
    assert!(ambiguous.holdings.iter().any(|component| {
        component
            .conversion
            .as_ref()
            .and_then(|conversion| conversion.issue.as_deref())
            == Some("explicit_fx_path_ambiguous")
    }));

    let mut unused = fixture::path_request();
    unused.paths[0].currencies[0] = "JPY".into();
    assert!(report(&unused, &fixture::path_inputs()).is_err());
}

#[test]
fn local_market_day_crossing_and_mixed_context_declarations_are_rejected() {
    let (i, mut q) = shanghai_rates();
    q.at_ms += 90_000;
    let crossed = convert(&i, &q);
    assert_eq!(crossed.status, ConversionStatus::NotAvailable);
    assert_eq!(crossed.issue.as_deref(), Some("fx_market_date_mismatch"));

    let (mut i, q) = shanghai_rates();
    let mut other = i.contexts[0].clone();
    other.id = id(22003);
    other.timezone = "Etc/UTC".into();
    other.utc_offset_minutes = 0;
    i.contexts.push(other);
    let mixed = convert(&i, &q);
    assert_eq!(mixed.status, ConversionStatus::NotAvailable);
    assert_eq!(mixed.issue.as_deref(), Some("fx_context_conflict"));
}

#[test]
fn legacy_non_utc_report_replays_unavailable_while_new_report_uses_fixed_offset_contract() {
    let mut inputs = fixture::inputs();
    for (rate, context) in inputs.fx.rates.iter().zip(&mut inputs.fx.contexts) {
        context.timezone = "Asia/Shanghai".into();
        context.utc_offset_minutes = 480;
        context.market_date = nanfeng_core::market_sessions::market_date_at(
            rate.effective_ms,
            context.utc_offset_minutes,
        )
        .unwrap();
    }
    let q = fixture::request();
    let current = report(&q, &inputs).unwrap();
    assert_eq!(current.version, VERSION);
    assert_eq!(
        current.status,
        FxReportStatus::Ready,
        "{:?}",
        current.issues
    );
    let legacy = replay(LEGACY_VERSION, &q, &inputs).unwrap();
    assert_eq!(legacy.version, LEGACY_VERSION);
    assert_eq!(legacy.status, FxReportStatus::Partial);
    assert!(legacy.holding_total.is_none() && legacy.cash_total.is_none());
    assert!(legacy.holdings.iter().any(|v| {
        v.conversion.as_ref().and_then(|c| c.issue.as_deref()) == Some("fx_timezone_not_supported")
    }));
    assert_eq!(legacy, replay(LEGACY_VERSION, &q, &inputs).unwrap());
}
#[test]
fn inverse_missing_conflicting_old_and_uncertain_calendar_rates_never_fallback() {
    for case in [
        "inverse", "missing", "conflict", "expired", "derived", "delayed", "closed", "date",
        "context", "future",
    ] {
        let mut i = rates();
        let q = ConversionRequest {
            owner: id(22000),
            base: "USD".into(),
            quote: "EUR".into(),
            amount: "100".parse().unwrap(),
            at_ms: 86_400_110,
            known_ms: 86_400_200,
            max_age_ms: 5,
        };
        let mut q = q;
        q.max_age_ms = if case == "expired" { 5 } else { 1000 };
        match case {
            "inverse" => {
                i.rates[0].base_currency = "EUR".into();
                i.rates[0].quote_currency = "USD".into();
            }
            "missing" => {
                i.rates[0].rate = None;
                i.rates[0].status = FxStatus::Missing;
            }
            "conflict" => {
                let mut r = i.rates[0].clone();
                r.id = id(22003);
                r.rate = Some("0.8".parse().unwrap());
                i.rates.push(r);
            }
            "derived" => i.rates[0].status = FxStatus::Derived,
            "delayed" => i.rates[0].status = FxStatus::Delayed,
            "closed" => i.contexts[0].session = MarketSessionStatus::Closed,
            "date" => i.contexts[0].market_date = "1970-01-01".into(),
            "context" => i.contexts.clear(),
            "future" => i.rates[0].recorded_ms = q.known_ms + 1,
            _ => {}
        }
        let c = convert(&i, &q);
        assert_eq!(c.status, ConversionStatus::NotAvailable, "{case}");
        assert!(c.amount.is_none(), "{case}");
        assert_eq!(c.native_amount.to_string(), "100");
    }
}
#[test]
fn multi_currency_holdings_and_cash_are_separate_exact_totals() {
    let i = fixture::inputs();
    let before = i.clone();
    let r = report(&fixture::request(), &i).unwrap();
    assert_eq!(
        r.status,
        FxReportStatus::Ready,
        "{:?}",
        r.holdings.iter().map(|h| &h.issue).collect::<Vec<_>>()
    );
    assert_eq!(r.holding_total.unwrap().to_string(), "3562.5");
    assert_eq!(r.cash_total.unwrap().to_string(), "590");
    assert!(r.holdings.iter().any(|h| h.native_currency == "EUR"
        && h.conversion.as_ref().unwrap().status == ConversionStatus::NativeCurrency
        && h.conversion.as_ref().unwrap().rate.is_none()));
    assert_eq!(i, before);
    assert!(!r.combined_return_available && !r.writes_financial_facts);
}

#[test]
fn applied_action_needs_same_as_of_post_action_market_snapshot_and_confirmed_fx() {
    let inputs = fixture::action_market_value_inputs();
    let request = fixture::action_market_value_request();
    let current = report(&request, &inputs).unwrap();
    assert_eq!(current.version, ACTION_MARKET_VALUE_VERSION);
    assert_eq!(current.status, FxReportStatus::Ready, "{:?}", current.issues);
    assert_eq!(
        current.holdings[0].source_id,
        request.action_market_value_bindings[0].action_snapshot_id
    );
    assert_eq!(current.holdings[0].native_amount.unwrap().to_string(), "2000");
    assert_eq!(
        current.holdings[0]
            .conversion
            .as_ref()
            .unwrap()
            .amount
            .unwrap()
            .to_string(),
        "1800"
    );
    assert_eq!(
        current.holdings[0]
            .conversion
            .as_ref()
            .unwrap()
            .observation_ids,
        vec![fixture::id(22001)]
    );
    assert_eq!(
        current.holdings[0].conversion.as_ref().unwrap().context_ids,
        vec![fixture::id(22002)]
    );
    assert_eq!(current.holding_total.unwrap().to_string(), "1800");

    let mut missing_fx_confirmation = inputs.clone();
    missing_fx_confirmation.fx.contexts.clear();
    let unavailable = report(&request, &missing_fx_confirmation).unwrap();
    assert_eq!(unavailable.status, FxReportStatus::NotAvailable);
    assert_eq!(unavailable.holdings[0].native_amount.unwrap().to_string(), "2000");
    assert!(unavailable.holdings[0]
        .conversion
        .as_ref()
        .unwrap()
        .amount
        .is_none());

    let mut missing = inputs.clone();
    missing.action_market_values.clear();
    assert!(report(&request, &missing).is_err());

    let wrong_as_of = fixture::action_market_value_inputs_with_market_target(fixture::DAY + 249);
    let unavailable = report(&request, &wrong_as_of).unwrap();
    assert_eq!(unavailable.status, FxReportStatus::NotAvailable);
    assert_eq!(
        unavailable.holdings[0].issue.as_deref(),
        Some("action_market_snapshot_scope_or_cutoff_mismatch")
    );

    let unconfirmed_basis = fixture::action_market_value_inputs_with_quote_action_basis(Default::default());
    let unavailable = report(&request, &unconfirmed_basis).unwrap();
    assert_eq!(unavailable.status, FxReportStatus::NotAvailable);
    assert_eq!(
        unavailable.holdings[0].issue.as_deref(),
        Some("action_market_snapshot_action_basis_unknown")
    );
}

#[test]
fn missing_fx_keeps_native_components_and_does_not_publish_partial_totals() {
    let mut i = fixture::inputs();
    i.fx.rates.clear();
    i.fx.contexts.clear();
    let r = report(&fixture::request(), &i).unwrap();
    assert_eq!(r.status, FxReportStatus::Partial);
    assert!(r.holding_total.is_none() && r.cash_total.is_none());
    assert!(
        r.holdings
            .iter()
            .all(|v| v.native_amount.unwrap().to_string() == "1875")
    );
    assert!(
        r.holdings
            .iter()
            .find(|v| v.native_currency == "USD")
            .unwrap()
            .conversion
            .as_ref()
            .unwrap()
            .amount
            .is_none()
    );
}
#[test]
fn return_translation_uses_every_historical_boundary_not_current_fx_on_native_profit() {
    let i = fixture::return_inputs();
    let r = report(&fixture::return_request(), &i).unwrap();
    let v = &r.returns[0];
    assert_eq!(v.native_money_pnl.unwrap().to_string(), "310");
    assert_eq!(v.report_money_pnl.unwrap().to_string(), "6240");
    assert!(
        matches!(&v.twr,nanfeng_core::strict_returns::StrictTwrStatus::Certified{numerator,denominator,..}if numerator=="96" && denominator=="25")
    );
    match &v.xirr.status {
        nanfeng_core::strict_xirr::StrictXirrStatus::Unique { root } => {
            let target = "1.2".parse::<rust_decimal::Decimal>().unwrap();
            assert!(
                root.lower
                    .to_string()
                    .parse::<rust_decimal::Decimal>()
                    .unwrap()
                    <= target
                    && root
                        .upper
                        .to_string()
                        .parse::<rust_decimal::Decimal>()
                        .unwrap()
                        >= target
            );
        }
        other => panic!("{other:?}"),
    };
    assert_eq!(i.returns[0], fixture::return_source());
}
#[test]
fn missing_historical_fx_or_calendar_never_produces_strict_reporting_currency_returns() {
    for case in ["opening", "closed", "inverse", "native_history"] {
        let mut i = fixture::return_inputs();
        match case {
            "opening" => {
                i.fx.rates.remove(0);
            }
            "closed" => i.fx.contexts[0].session = MarketSessionStatus::Holiday,
            "inverse" => {
                i.fx.rates[0].base_currency = "EUR".into();
                i.fx.rates[0].quote_currency = "USD".into();
            }
            _ => i.returns[0].spec.fees_taxes_in_values_confirmed = false,
        };
        let r = report(&fixture::return_request(), &i).unwrap();
        let v = &r.returns[0];
        assert!(v.report_money_pnl.is_none(), "{case}");
        assert!(matches!(
            v.twr,
            nanfeng_core::strict_returns::StrictTwrStatus::NotAvailable { .. }
        ));
        assert!(matches!(
            v.xirr.status,
            nanfeng_core::strict_xirr::StrictXirrStatus::NotAvailable { .. }
        ));
    }
}
#[test]
fn knowledge_cutoff_excludes_late_fx_until_explicit_new_report() {
    let mut i = fixture::inputs();
    let q = fixture::request();
    let old = report(&q, &i).unwrap();
    let mut later = i.fx.rates[0].clone();
    later.id = id(22011);
    later.rate = Some("0.8".parse().unwrap());
    later.recorded_ms = q.known_ms + 10;
    let mut ctx = fixture::context(&later, 22012);
    ctx.recorded_ms = q.known_ms + 11;
    i.fx.rates.push(later);
    i.fx.contexts.push(ctx);
    assert_eq!(report(&q, &i).unwrap(), old);
    let mut q = q;
    q.known_ms += 20;
    let r = report(&q, &i).unwrap();
    assert_eq!(r.status, FxReportStatus::Partial);
    assert!(r.holding_total.is_none());
}
#[test]
fn duplicate_scope_bad_snapshots_and_precision_limits_are_rejected() {
    let mut i = fixture::inputs();
    let mut q = fixture::request();
    i.holdings.push(i.holdings[0].clone());
    q.holding_snapshots.push(q.holding_snapshots[0].clone());
    assert!(report(&q, &i).is_err());
    let mut i = fixture::inputs();
    i.holdings[0].report.position.as_mut().unwrap().book_cost = "999".parse().unwrap();
    assert!(
        report(&fixture::request(), &i).unwrap().holdings[0]
            .conversion
            .is_none()
    );
    let q = ConversionRequest {
        owner: id(22000),
        base: "USD".into(),
        quote: "EUR".into(),
        amount: "79228162514264337593543950335".parse().unwrap(),
        at_ms: 86_400_110,
        known_ms: 86_400_200,
        max_age_ms: 1000,
    };
    let mut i = rates();
    i.rates[0].rate = Some("2".parse().unwrap());
    let r = convert(&i, &q);
    assert!(r.amount.is_none());
    assert_eq!(r.issue.as_deref(), Some("fx_decimal_precision_limit"));
    let mut q = fixture::request();
    let mut i = fixture::inputs();
    i.holdings.clear();
    q.holding_snapshots.clear();
    i.cash = vec![
        fixture::cash(22301, "EUR", "79228162514264337593543950335"),
        fixture::cash(22302, "EUR", "1"),
    ];
    q.cash = i.cash.iter().map(|c| c.spec.clone()).collect();
    let r = report(&q, &i).unwrap();
    assert!(r.cash_total.is_none());
    assert_eq!(r.status, FxReportStatus::Partial);
    assert_eq!(r.issues, vec!["cash_total_decimal_limit"]);
}
