use nanfeng_core::fund_overlap::*;
#[path = "support/fund_overlap_fixture.rs"]
mod fixture;
use fixture::*;
use std::collections::BTreeMap;

fn valuation() -> OverlapValuationInput {
    OverlapValuationInput {
        source_id: id(300),
        source_fingerprint: "c".repeat(64),
        currency: "USD".into(),
        direct_basket_value: "300".parse().unwrap(),
        fund_values: BTreeMap::from([
            (id(10), "100".parse().unwrap()),
            (id(11), "200".parse().unwrap()),
        ]),
    }
}
#[test]
fn different_disclosure_periods_never_produce_an_exact_overlap() {
    let report = analyze(
        &request(),
        &identities(),
        &[disclosure(100, 10, 90), disclosure(101, 11, 100)],
        &[direct()],
    )
    .unwrap();
    assert_eq!(report.status, OverlapStatus::Unknown);
    assert!(report.common_disclosure_ms.is_none());
    assert!(report.funds.is_empty());
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.kind == OverlapIssueKind::NoCommonDisclosureDate)
    );
    assert_eq!(
        report.available_disclosure_range,
        Some(DateRange {
            earliest_ms: 90,
            latest_ms: 100
        })
    );
}

#[test]
fn same_period_uses_stable_identity_and_exact_known_weights_per_fund() {
    let mut second = disclosure(101, 11, 100);
    second.components = vec![
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.3".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: id(22),
            nav_weight: Some("0.7".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let report = analyze(
        &request(),
        &identities(),
        &[disclosure(100, 10, 100), second],
        &[direct()],
    )
    .unwrap();
    assert_eq!(report.status, OverlapStatus::Comparable);
    assert!(report.issues.is_empty());
    assert_eq!(report.common_disclosure_ms, Some(100));
    assert_eq!(report.funds[0].matched_known_weight, "0.4".parse().unwrap());
    assert_eq!(report.funds[0].matches.len(), 1); // Identical names / ADR do not merge IDs.
    assert_eq!(report.funds[0].matches[0].instrument, id(20));
    assert_eq!(
        report.funds[0].matches[0].direct_shares,
        Some("10".parse().unwrap())
    );
    assert_eq!(
        report.funds[0].matches[0].direct_basket_weight,
        Some("0.5".parse().unwrap())
    );
    assert_eq!(report.funds[1].matched_known_weight, "1".parse().unwrap());
    assert_eq!(report.input_fingerprints.len(), 5);
}
#[test]
fn partial_estimated_unknown_weights_and_old_dates_are_not_comparable() {
    for variant in 0..5 {
        let mut d = disclosure(100, 10, 100);
        let mut other = disclosure(101, 11, 100);
        let expected = match variant {
            0 => {
                d.coverage = Coverage::Partial;
                d.components.pop();
                OverlapIssueKind::IncompleteComponents
            }
            1 => {
                d.quality = DataQuality::Estimated;
                OverlapIssueKind::EstimatedInput
            }
            2 => {
                d.components[0].nav_weight = None;
                OverlapIssueKind::MissingComponentWeight
            }
            3 => {
                d.as_of_ms = 90;
                other.as_of_ms = 90;
                OverlapIssueKind::DirectDateMismatch
            }
            _ => {
                d.coverage = Coverage::Unknown;
                d.components.clear();
                OverlapIssueKind::UnknownInput
            }
        };
        let r = analyze(&request(), &identities(), &[d, other], &[direct()]).unwrap();
        assert_ne!(r.status, OverlapStatus::Comparable);
        assert!(r.issues.iter().any(|i| i.kind == expected));
        if variant == 2 {
            assert!(r.funds[0].matches[0].fund_nav_weight.is_none());
        }
    }
}
#[test]
fn conflicts_missing_disclosures_and_unknown_direct_input_remain_explicit() {
    let first = disclosure(100, 10, 100);
    let second = disclosure(101, 11, 100);
    let mut conflict = first.clone();
    conflict.id = id(102);
    conflict.evidence.record_key = "conflict".into();
    conflict.components[0].nav_weight = Some("0.2".parse().unwrap());
    conflict.components[1].nav_weight = Some("0.8".parse().unwrap());
    let r = analyze(
        &request(),
        &identities(),
        &[first.clone(), second.clone(), conflict],
        &[direct()],
    )
    .unwrap();
    assert_eq!(r.status, OverlapStatus::Unknown);
    assert_eq!(r.funds.len(), 1);
    assert!(
        r.issues
            .iter()
            .any(|i| i.kind == OverlapIssueKind::ConflictingDisclosures)
    );
    let r = analyze(
        &request(),
        &identities(),
        std::slice::from_ref(&first),
        &[direct()],
    )
    .unwrap();
    assert!(r.funds.is_empty());
    assert!(
        r.issues
            .iter()
            .any(|i| i.kind == OverlapIssueKind::MissingDisclosure)
    );
    let mut holdings = direct();
    holdings.quality = DataQuality::Unknown;
    let r = analyze(
        &request(),
        &identities(),
        &[first.clone(), second.clone()],
        &[holdings],
    )
    .unwrap();
    assert_eq!(r.status, OverlapStatus::Unknown);
    assert!(r.funds.is_empty());
    let mut conflict = direct();
    conflict.id = id(201);
    conflict.positions[0].shares = Some("20".parse().unwrap());
    let r = analyze(
        &request(),
        &identities(),
        &[first, second],
        &[direct(), conflict],
    )
    .unwrap();
    assert!(r.funds.is_empty());
    assert!(
        r.issues
            .iter()
            .any(|i| i.kind == OverlapIssueKind::ConflictingDirectHoldings)
    );
}
#[test]
fn late_publication_is_unavailable_at_cutoff_and_new_evidence_changes_fingerprint() {
    let mut req = request();
    req.known_at_ms = 110;
    let rows = vec![disclosure(100, 10, 100), disclosure(101, 11, 100)];
    let r = analyze(&req, &identities(), &rows, &[direct()]).unwrap();
    assert_eq!(r.status, OverlapStatus::Unknown);
    assert!(r.available_disclosure_range.is_none());
    let first = analyze(&request(), &identities(), &rows, &[direct()]).unwrap();
    let mut changed = rows.clone();
    changed[0].evidence.fingerprint = "b".repeat(64);
    let next = analyze(&request(), &identities(), &changed, &[direct()]).unwrap();
    assert_eq!(first.funds, next.funds);
    assert_ne!(first.input_fingerprint, next.input_fingerprint);
    let reordered = analyze(
        &request(),
        &identities(),
        &[rows[1].clone(), rows[0].clone()],
        &[direct()],
    )
    .unwrap();
    assert_eq!(first, reordered);
}
#[test]
fn invalid_identity_duplicate_components_weights_and_dates_are_rejected() {
    let b = identities();
    for variant in 0..7 {
        let mut d = disclosure(100, 10, 100);
        match variant {
            0 => d.components[0].instrument = id(99),
            1 => d.components[1].instrument = id(20),
            2 => d.components[0].nav_weight = Some("1.1".parse().unwrap()),
            3 => d.components[0].nav_weight = Some("-0.4".parse().unwrap()),
            4 => d.components[0].nav_weight = Some("0.2".parse().unwrap()),
            5 => d.as_of_ms = 111,
            _ => d.fund = id(20),
        }
        assert!(d.validate(&b).is_err(), "{variant}");
    }
    let mut d = direct();
    d.positions[0].shares = Some("-1".parse().unwrap());
    assert!(d.validate(&b).is_err());
    d = direct();
    d.positions[0].basket_weight = None;
    d.positions[0].shares = None;
    assert!(d.validate(&b).is_err());
    d = direct();
    for p in &mut d.positions {
        p.basket_weight = None;
    } // Shares-only declarations are supported.
    d.validate(&b).unwrap();
    let mut req = request();
    req.funds.push(id(10));
    assert!(req.validate().is_err());
}

#[test]
fn personal_overlap_amounts_combine_direct_and_each_fund_without_double_counting() {
    let mut second = disclosure(101, 11, 100);
    second.components = vec![
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.3".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: id(22),
            nav_weight: Some("0.7".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let overlap = analyze(
        &request(),
        &identities(),
        &[disclosure(100, 10, 100), second],
        &[direct()],
    )
    .unwrap();
    let report = value_personal_overlap(&overlap, &valuation()).unwrap();
    assert_eq!(report.version, PERSONAL_OVERLAP_VALUE_VERSION);
    assert_eq!(report.status, ExposureValueStatus::ComparableEstimate);
    assert_eq!(report.currency, "USD");
    assert!(report.issues.is_empty());
    assert_eq!(report.rows.len(), 2);

    let stock = report.rows.iter().find(|row| row.instrument == id(20)).unwrap();
    assert_eq!(stock.direct_value, Some("150".parse().unwrap()));
    assert_eq!(stock.funds[0].fund, id(10));
    assert_eq!(stock.funds[0].value, Some("40".parse().unwrap()));
    assert_eq!(stock.funds[1].fund, id(11));
    assert_eq!(stock.funds[1].value, Some("60".parse().unwrap()));
    assert_eq!(stock.combined_value, Some("250".parse().unwrap()));

    let adr = report.rows.iter().find(|row| row.instrument == id(22)).unwrap();
    assert_eq!(adr.direct_value, Some("150".parse().unwrap()));
    assert_eq!(adr.funds.len(), 1);
    assert_eq!(adr.funds[0].value, Some("140".parse().unwrap()));
    assert_eq!(adr.combined_value, Some("290".parse().unwrap()));
}

#[test]
fn stale_or_estimated_overlap_is_only_a_limited_amount_estimate() {
    let mut old_a = disclosure(100, 10, 90);
    let mut old_b = disclosure(101, 11, 90);
    old_a.quality = DataQuality::Estimated;
    old_b.quality = DataQuality::Estimated;
    let overlap = analyze(
        &request(),
        &identities(),
        &[old_a, old_b],
        &[direct()],
    )
    .unwrap();
    let report = value_personal_overlap(&overlap, &valuation()).unwrap();
    assert_eq!(report.status, ExposureValueStatus::LimitedEstimate);
    assert!(report.rows.iter().all(|row| row.combined_value.is_some()));
    assert!(report
        .issues
        .iter()
        .any(|issue| issue.kind == ExposureValueIssueKind::LimitedOverlapInputs));
}

#[test]
fn fund_of_fund_component_never_claims_first_level_overlap_is_comparable() {
    let mut parent = disclosure(100, 10, 100);
    parent.components = vec![
        FundComponent {
            instrument: id(11),
            nav_weight: Some("0.4".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.6".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let overlap = analyze(
        &request(),
        &identities(),
        &[parent, disclosure(101, 11, 100)],
        &[direct()],
    )
    .unwrap();

    assert_eq!(overlap.status, OverlapStatus::Limited);
    assert!(overlap.issues.iter().any(|issue| {
        issue.kind == OverlapIssueKind::NestedFundComponent && issue.fund.as_deref() == Some(&id(10))
    }));
    let values = value_personal_overlap(&overlap, &valuation()).unwrap();
    assert_eq!(values.status, ExposureValueStatus::LimitedEstimate);
}

#[test]
fn explicit_same_day_child_identity_enables_one_level_comparable_lookthrough() {
    let mut parent = disclosure(100, 10, 100);
    parent.components = vec![
        FundComponent {
            instrument: id(11),
            nav_weight: Some("0.4".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: id(1),
                fund: id(11),
            }),
        },
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.6".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let mut child = disclosure(101, 11, 100);
    child.components = vec![
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: id(21),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: None,
        },
    ];

    let overlap = analyze(&request(), &identities(), &[parent, child], &[direct()]).unwrap();
    assert_eq!(overlap.status, OverlapStatus::Comparable);
    assert!(overlap.issues.is_empty());
    let parent = overlap.funds.iter().find(|item| item.fund == id(10)).unwrap();
    assert_eq!(parent.disclosure_ids, vec![id(100), id(101)]);
    assert_eq!(parent.matched_known_weight, "0.8".parse().unwrap());
    assert_eq!(parent.matches.len(), 1);
    assert_eq!(parent.matches[0].instrument, id(20));
    assert_eq!(parent.matches[0].fund_nav_weight, Some("0.8".parse().unwrap()));

    let values = value_personal_overlap(&overlap, &valuation()).unwrap();
    let stock = values.rows.iter().find(|row| row.instrument == id(20)).unwrap();
    assert_eq!(stock.funds[0].fund, id(10));
    assert_eq!(stock.funds[0].value, Some("80".parse().unwrap()));
}

#[test]
fn explicit_same_day_nested_funds_expand_each_frozen_level_without_double_counting() {
    let mut parent = disclosure(100, 10, 100);
    parent.components = vec![
        FundComponent {
            instrument: id(11),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: id(1),
                fund: id(11),
            }),
        },
        FundComponent {
            instrument: id(21),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let mut child = disclosure(101, 11, 100);
    child.components = vec![
        FundComponent {
            instrument: id(12),
            nav_weight: Some("0.4".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: id(1),
                fund: id(12),
            }),
        },
        FundComponent {
            instrument: id(21),
            nav_weight: Some("0.6".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let mut grandchild = disclosure(102, 12, 100);
    grandchild.components = vec![
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.25".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: id(21),
            nav_weight: Some("0.75".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let mut only_parent = request();
    only_parent.funds = vec![id(10)];

    let overlap = analyze(
        &only_parent,
        &identities(),
        &[parent, child, grandchild],
        &[direct()],
    )
    .unwrap();
    assert_eq!(overlap.status, OverlapStatus::Comparable);
    assert!(overlap.issues.is_empty());
    let parent = &overlap.funds[0];
    assert_eq!(parent.disclosure_ids, vec![id(100), id(101), id(102)]);
    assert_eq!(parent.matched_known_weight, "0.05".parse().unwrap());
    assert_eq!(parent.matches.len(), 1);
    assert_eq!(parent.matches[0].instrument, id(20));
    assert_eq!(parent.matches[0].fund_nav_weight, Some("0.05".parse().unwrap()));

    let mut values_input = valuation();
    values_input.fund_values.remove(&id(11));
    let values = value_personal_overlap(&overlap, &values_input).unwrap();
    assert_eq!(values.status, ExposureValueStatus::ComparableEstimate);
    let stock = values.rows.iter().find(|row| row.instrument == id(20)).unwrap();
    assert_eq!(stock.direct_value, Some("150".parse().unwrap()));
    assert_eq!(stock.funds, vec![FundExposureValue { fund: id(10), value: Some("5".parse().unwrap()) }]);
    assert_eq!(stock.combined_value, Some("155".parse().unwrap()));
}

#[test]
fn nested_fund_cycle_remains_limited_without_a_recursive_exposure_claim() {
    let mut parent = disclosure(100, 10, 100);
    parent.components = vec![FundComponent {
        instrument: id(11),
        nav_weight: Some("1".parse().unwrap()),
        nested_fund: Some(NestedFundIdentity {
            catalog: id(1),
            fund: id(11),
        }),
    }];
    let mut child = disclosure(101, 11, 100);
    child.components = vec![FundComponent {
        instrument: id(10),
        nav_weight: Some("1".parse().unwrap()),
        nested_fund: Some(NestedFundIdentity {
            catalog: id(1),
            fund: id(10),
        }),
    }];
    let mut only_parent = request();
    only_parent.funds = vec![id(10)];

    let overlap = analyze(&only_parent, &identities(), &[parent, child], &[direct()]).unwrap();
    assert_eq!(overlap.status, OverlapStatus::Limited);
    assert!(overlap.issues.iter().any(|issue| {
        issue.kind == OverlapIssueKind::NestedFundComponent
            && issue.fund.as_deref() == Some(id(10).as_str())
    }));
    assert!(overlap.funds[0].matches.is_empty());
}

#[test]
fn ninth_explicit_nested_hop_remains_limited_without_an_unbounded_traversal() {
    let chain = [10, 30, 31, 32, 33, 34, 35, 36, 37, 38];
    let disclosures: Vec<_> = chain[..chain.len() - 1]
        .iter()
        .enumerate()
        .map(|(index, fund)| {
            let mut value = disclosure(100 + index as u32, *fund, 100);
            value.components = vec![FundComponent {
                instrument: id(chain[index + 1]),
                nav_weight: Some("1".parse().unwrap()),
                nested_fund: Some(NestedFundIdentity {
                    catalog: id(1),
                    fund: id(chain[index + 1]),
                }),
            }];
            value
        })
        .collect();
    let mut only_parent = request();
    only_parent.funds = vec![id(10)];

    let overlap = analyze(&only_parent, &identities(), &disclosures, &[direct()]).unwrap();
    assert_eq!(overlap.status, OverlapStatus::Limited);
    assert!(overlap.issues.iter().any(|issue| {
        issue.kind == OverlapIssueKind::NestedFundComponent
            && issue.fund.as_deref() == Some(id(10).as_str())
    }));
    assert_eq!(overlap.funds[0].disclosure_ids.len(), 9);
    assert!(overlap.funds[0].matches.is_empty());
}

#[test]
fn mapped_child_from_a_different_reporting_date_remains_limited() {
    let mut parent = disclosure(100, 10, 100);
    parent.components = vec![
        FundComponent {
            instrument: id(11),
            nav_weight: Some("0.4".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: id(1),
                fund: id(11),
            }),
        },
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.6".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let mut only_parent = request();
    only_parent.funds = vec![id(10)];
    let overlap = analyze(
        &only_parent,
        &identities(),
        &[parent, disclosure(101, 11, 90)],
        &[direct()],
    )
    .unwrap();

    assert_eq!(overlap.status, OverlapStatus::Limited);
    assert!(overlap.issues.iter().any(|issue| {
        issue.kind == OverlapIssueKind::NestedFundComponent && issue.fund.as_deref() == Some(&id(10))
    }));
    let parent = overlap.funds.iter().find(|item| item.fund == id(10)).unwrap();
    assert_eq!(parent.disclosure_ids, vec![id(100)]);
    assert_eq!(parent.matches[0].fund_nav_weight, Some("0.6".parse().unwrap()));
}

#[test]
fn unknown_base_or_missing_weight_never_returns_a_pseudo_exact_amount() {
    let mut unknown = direct();
    unknown.quality = DataQuality::Unknown;
    let overlap = analyze(
        &request(),
        &identities(),
        &[disclosure(100, 10, 100), disclosure(101, 11, 100)],
        &[unknown],
    )
    .unwrap();
    let report = value_personal_overlap(&overlap, &valuation()).unwrap();
    assert_eq!(report.status, ExposureValueStatus::Unknown);
    assert!(report.rows.is_empty());

    let mut missing = direct();
    for position in &mut missing.positions {
        position.basket_weight = None;
    }
    let overlap = analyze(
        &request(),
        &identities(),
        &[disclosure(100, 10, 100), disclosure(101, 11, 100)],
        &[missing],
    )
    .unwrap();
    let report = value_personal_overlap(&overlap, &valuation()).unwrap();
    assert_eq!(report.status, ExposureValueStatus::Unknown);
    assert!(report.rows.iter().all(|row| row.direct_value.is_none()));
    assert!(report.rows.iter().all(|row| row.combined_value.is_none()));
}

#[test]
fn personal_overlap_amount_inputs_are_exact_scoped_and_fingerprinted() {
    let overlap = analyze(
        &request(),
        &identities(),
        &[disclosure(100, 10, 100), disclosure(101, 11, 100)],
        &[direct()],
    )
    .unwrap();
    let first = value_personal_overlap(&overlap, &valuation()).unwrap();
    let mut reordered = valuation();
    reordered.fund_values = reordered.fund_values.into_iter().rev().collect();
    let same = value_personal_overlap(&overlap, &reordered).unwrap();
    assert_eq!(first, same);

    let mut changed = valuation();
    changed.fund_values.insert(id(10), "101".parse().unwrap());
    let changed = value_personal_overlap(&overlap, &changed).unwrap();
    assert_ne!(first.input_fingerprint, changed.input_fingerprint);

    for variant in 0..6 {
        let mut invalid = valuation();
        match variant {
            0 => invalid.currency = "usd".into(),
            1 => invalid.direct_basket_value = "-1".parse().unwrap(),
            2 => {
                invalid.fund_values.remove(&id(11));
            }
            3 => {
                invalid
                    .fund_values
                    .insert(id(12), "1".parse().unwrap());
            }
            4 => invalid.source_id = "bad".into(),
            _ => invalid.source_fingerprint = "C".repeat(64),
        }
        assert!(value_personal_overlap(&overlap, &invalid).is_err(), "{variant}");
    }
}

#[test]
fn fund_identity_catalog_is_distinct_from_component_security_catalog() {
    let legacy_disclosure = disclosure(102, 10, 100);
    let legacy_bytes = serde_json::to_vec(&legacy_disclosure).unwrap();
    assert!(!String::from_utf8_lossy(&legacy_bytes).contains("fund_catalog"));
    assert_eq!(
        serde_json::from_slice::<FundHoldingDisclosure>(&legacy_bytes).unwrap(),
        legacy_disclosure
    );
    let legacy_request = request();
    let legacy_bytes = serde_json::to_vec(&legacy_request).unwrap();
    assert!(!String::from_utf8_lossy(&legacy_bytes).contains("fund_catalog"));
    assert_eq!(
        serde_json::from_slice::<OverlapRequest>(&legacy_bytes).unwrap(),
        legacy_request
    );

    let mut request = request();
    request.fund_catalog = Some(id(90));
    let mut first = disclosure(100, 10, 100);
    first.fund_catalog = Some(id(90));
    let mut second = disclosure(101, 11, 100);
    second.fund_catalog = Some(id(90));

    let report = analyze(
        &request,
        &identities(),
        &[first.clone(), second.clone()],
        &[direct()],
    )
    .unwrap();
    assert_eq!(report.status, OverlapStatus::Comparable);
    assert_eq!(report.funds.len(), 2);

    second.fund_catalog = Some(id(91));
    let report = analyze(&request, &identities(), &[first, second], &[direct()]).unwrap();
    assert_eq!(report.status, OverlapStatus::Unknown);
    assert!(report
        .issues
        .iter()
        .any(|issue| issue.kind == OverlapIssueKind::MissingDisclosure));
}

#[test]
fn allocation_expansion_reuses_recursive_identity_weights_and_never_counts_parent_funds() {
 let mut parent=disclosure(100,10,100);
 parent.components=vec![FundComponent{instrument:id(11),nav_weight:Some("0.4".parse().unwrap()),nested_fund:Some(NestedFundIdentity{catalog:id(1),fund:id(11)})},FundComponent{instrument:id(20),nav_weight:Some("0.6".parse().unwrap()),nested_fund:None}];
 let mut child=disclosure(101,11,100);child.components=vec![FundComponent{instrument:id(20),nav_weight:Some("0.5".parse().unwrap()),nested_fund:None},FundComponent{instrument:id(21),nav_weight:Some("0.5".parse().unwrap()),nested_fund:None}];
 let expanded=expand_disclosure(&parent,&identities(),&[parent.clone(),child.clone()],200).unwrap();
 assert_eq!(expanded.components.len(),2);
 assert_eq!(expanded.components.iter().find(|c|c.instrument==id(20)).unwrap().weight.unwrap().to_string(),"0.8");
 assert_eq!(expanded.components.iter().find(|c|c.instrument==id(21)).unwrap().weight.unwrap().to_string(),"0.2");
 assert_eq!(expanded.disclosure_ids.len(),2);assert!(expanded.issues.is_empty());
 let incomplete=expand_disclosure(&parent,&identities(),&[parent.clone()],200).unwrap();
 assert_eq!(incomplete.components[0].weight.unwrap().to_string(),"0.6");assert!(!incomplete.issues.is_empty());
 child.evidence.recorded_ms=250;
 let late=expand_disclosure(&parent,&identities(),&[parent.clone(),child],200).unwrap();
 assert_eq!(late.components[0].weight.unwrap().to_string(),"0.6");assert!(!late.issues.is_empty());
}
