//! Isolated process contract: production clock, original Runtime/Ledger callbacks.
use super::*;
use crate::broker_flex_http::{self as http, Clock, MonthJournal};
use crate::mobile_identity::broker_month::{LockedJournal, Operation};
use crate::ledger::Request as F;
use nanfeng_storage::{identity_workspace::IdentityCache, ledger_workflow::{Input, Ledger}};
use chrono::Datelike;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn finance(runtime: &mut Runtime<Keys>, access: &str, operation: F, service: &mut Service) -> crate::identity_protocol::Response {
    let reply = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.into(), operation: Box::new(operation) }, service).unwrap();
    assert!(reply.error.is_none(), "public finance request rejected");
    reply
}
fn model(runtime: &mut Runtime<Keys>, access: &str, account: &str, service: &mut Service) -> Value {
    let snapshot = finance(runtime, access, F::Read { account: account.into() }, service).finance.unwrap().snapshot.unwrap();
    assert_eq!(snapshot.view.cash.to_string(), "1000.25");
    assert!(snapshot.trades.is_empty() && snapshot.cash_events.is_empty());
    let mut value = serde_json::to_value(snapshot).unwrap();
    assert!(value["as_of_ms"].as_i64().is_some());
    value.as_object_mut().unwrap().remove("as_of_ms");
    value
}
struct Wire {
    state: Arc<Mutex<Runtime<Keys>>>, from: String, to: String, raw: Vec<u8>,
    calls: Vec<&'static str>, fail_get: bool, lock_after_get: bool, fault: &'static str,
    send_started: Option<Arc<std::sync::atomic::AtomicBool>>,
}
impl http::Transport for Wire {
    fn get(&mut self, request: http::Request<'_>, credential: &http::Credentials, _: Duration) -> Result<http::Response, http::Failure> {
        assert!(self.state.try_lock().is_ok(), "Runtime must release its lock for provider I/O");
        match request {
            http::Request::Send { query, from, to } => {
                assert_eq!(query, "900001"); assert_eq!(from, self.from); assert_eq!(to, self.to);
                self.calls.push("send");
                if let Some(signal) = &self.send_started { signal.store(true, std::sync::atomic::Ordering::Release); }
                if self.fault == "send-network" { return Err(http::Failure::NetworkUnknown); }
                let rejected = match self.fault {
                    "authentication" => Some((401, vec![])), "rate" => Some((429, vec![])),
                    "unavailable" => Some((503, vec![])), "redirect" => Some((302, vec![])),
                    "query" => Some((200, b"<FlexStatementResponse><Status>Fail</Status><ErrorCode>1014</ErrorCode></FlexStatementResponse>".to_vec())),
                    "ip" => Some((200, b"<FlexStatementResponse><Status>Fail</Status><ErrorCode>1013</ErrorCode></FlexStatementResponse>".to_vec())),
                    "protocol" => Some((200, b"<invalid/>".to_vec())), _ => None,
                };
                if let Some((status, body)) = rejected { return Ok(http::Response { status, body: Zeroizing::new(body) }); }
                Ok(http::Response { status: 200, body: Zeroizing::new(b"<FlexStatementResponse><Status>Success</Status><ReferenceCode>123456789</ReferenceCode></FlexStatementResponse>".to_vec()) })
            }
            http::Request::Get { reference } => {
                assert_eq!(reference, "123456789"); self.calls.push("get");
                if self.fail_get { return Err(http::Failure::NetworkUnknown); }
                if self.fault == "pending" { return Ok(http::Response { status: 200, body: Zeroizing::new(b"<FlexStatementResponse><Status>Fail</Status><ErrorCode>1001</ErrorCode></FlexStatementResponse>".to_vec()) }); }
                if self.fault == "reference" { return Ok(http::Response { status: 200, body: Zeroizing::new(b"<FlexStatementResponse><Status>Fail</Status><ErrorCode>1017</ErrorCode></FlexStatementResponse>".to_vec()) }); }
                if self.fault == "echo" { return Ok(http::Response { status: 200, body: Zeroizing::new(credential.secret.as_bytes().to_vec()) }); }
                if matches!(self.fault, "wrong-account" | "wrong-month" | "schema") {
                    let text = String::from_utf8(self.raw.clone()).unwrap();
                    let body = match self.fault {
                        "wrong-account" => text.replace("U_SYN_CLOCK", "U_WRONG_CLOCK"),
                        "wrong-month" => text.replace(&self.from, "19990101").replace(&self.to, "19990131"),
                        _ => text.replace("<CashTransactions/>", ""),
                    };
                    return Ok(http::Response { status: 200, body: Zeroizing::new(body.into_bytes()) });
                }
                if self.lock_after_get { self.state.lock().unwrap().lock(); }
                Ok(http::Response { status: 200, body: Zeroizing::new(self.raw.clone()) })
            }
        }
    }
}
pub(super) fn production_system_clock_month_original_ledger_contract() {
    std::thread::Builder::new().name("production-clock-month-contract".into()).stack_size(8 * 1024 * 1024).spawn(|| {
        // Independently obtain wall time via SystemTime and calendar arithmetic;
        // no TestClock, fixed month, or production month_dates expectation helper.
        let actual_ms: i64 = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis().try_into().unwrap();
        let wall = chrono::DateTime::from_timestamp_millis(actual_ms).unwrap();
        let first = chrono::NaiveDate::from_ymd_opt(wall.year(), wall.month(), 1).unwrap();
        let last_previous = first.pred_opt().unwrap();
        let previous_first = chrono::NaiveDate::from_ymd_opt(last_previous.year(), last_previous.month(), 1).unwrap();
        let current = format!("{:04}-{:02}", wall.year(), wall.month());
        let previous = format!("{:04}-{:02}", last_previous.year(), last_previous.month());
        let (year, month) = if wall.month() == 12 { (wall.year() + 1, 1) } else { (wall.year(), wall.month() + 1) };
        let future = format!("{year:04}-{month:02}");
        let from = previous_first.format("%Y%m%d").to_string();
        let to = last_previous.format("%Y%m%d").to_string();
        assert_eq!(http::SystemClock::new().utc_month(), current, "wall month changed; do not silently reuse stale month expectations");
        let root = tempfile::tempdir().unwrap(); let base = root.path().join("identity"); let keys = Arc::new(Keys::default());
        let mut runtime = Runtime::open(base.clone(), keys.clone()).unwrap(); let mut service = Service { mismatch: false, offline: false };
        let access = runtime.dispatch(login(), &mut service).unwrap().access_id; let key = profile().key();
        let preview = finance(&mut runtime, &access, F::Preview { input: Input::Account { label: "Isolated production-clock sentinel".into(), opening: "1000.25".parse().unwrap(), opening_ms: 1, evidence: "Synthetic Native only; never original AVD".into() }, currency: Some("USD".into()), listing: None }, &mut service).finance.unwrap().preview.unwrap();
        let account = finance(&mut runtime, &access, F::Confirm { token: preview.token }, &mut service).finance.unwrap().snapshot.unwrap().account.id;
        let scope_preview = finance(&mut runtime, &access, F::SummaryScopePrepare { draft: nanfeng_storage::fund_portfolio::Draft { label: "Original sentinel cash".into(), cash_accounts: vec![account.clone()], groups: vec![], reason: "Original isolated account only".into() } }, &mut service).finance.unwrap().summary_scope_preview.unwrap();
        let scope = finance(&mut runtime, &access, F::SummaryScopeFinish { token: scope_preview.id, publish: true, confirmed: true }, &mut service).finance.unwrap().summary_scope.unwrap();
        let frozen_preview = finance(&mut runtime, &access, F::PortfolioReturnPrepare { draft: Box::new(nanfeng_storage::portfolio_returns::scoped::Draft { query: nanfeng_storage::portfolio_returns::scoped::Query { summary: nanfeng_storage::financial_summary::Query { currency: "USD".into(), at_ms: actual_ms, known_ms: actual_ms, market_offset: 0, market_max_age: 300_000, fx_max_age: 300_000, valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3, fund_scope: Some(nanfeng_storage::financial_summary::FundScopeQuery { id: scope.id, nav_max_age_ms: 300_000 }) }, from_ms: 2 }, choices: vec![], points: vec![], reviewed: true, approximate_requested: false, reason: "Freeze prior money before source-only month archive".into() }) }, &mut service).finance.unwrap().portfolio_return_preview.unwrap();
        let frozen = finance(&mut runtime, &access, F::PortfolioReturnFinish { token: frozen_preview.id, publish: true, confirmed: true, period_coverage: None }, &mut service).finance.unwrap().portfolio_return_frozen.unwrap();
        let frozen_bytes = serde_json::to_vec(&frozen).unwrap(); let original = model(&mut runtime, &access, &account, &mut service);
        let platform = Platform::default(); let reference = BrokerCredentialRef { owner: profile().user_id, id: "a".repeat(32), version: 1 };
        runtime.broker_credentials(&key, &access, Command::Set { reference: reference.clone(), secret: SecretInput::new(Zeroizing::new("SYNTHETIC_SYSTEM_CLOCK_NOT_REAL".into())), confirmed: true }, &platform, &mut service).unwrap();
        let secrets = nanfeng_storage::broker_credentials::ScopedSecrets::new(reference.owner.clone(), &platform).unwrap();
        let credential = || http::Credentials::from_broker_store(&secrets, reference.clone()).unwrap();
        let request = |id: char, period: &str| months::Request { id: id.to_string().repeat(32), account: "U_SYN_CLOCK".into(), period: period.into(), query_id: "900001".into(), credential: reference.clone(), requested_ms: actual_ms };
        let source = runtime.broker_month_view(&key, &access).unwrap().source;
        let raw = format!("<FlexQueryResponse queryName=\"SYNTHETIC CLOCK ONLY\" type=\"AF\"><FlexStatements count=\"1\"><FlexStatement accountId=\"U_SYN_CLOCK\" fromDate=\"{from}\" toDate=\"{to}\"><AccountInformation/><ChangeInNAV/><CashReport/><Trades/><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>").into_bytes();
        let state = Arc::new(Mutex::new(runtime));
        let wire = |fail_get| Wire { state: state.clone(), from: from.clone(), to: to.clone(), raw: raw.clone(), calls: vec![], fail_get, lock_after_get: false, fault: "", send_started: None };
        for (id, period) in [('b', current.as_str()), ('c', future.as_str())] {
            let lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, request(id, period), &source, true).unwrap();
            let before = state.lock().unwrap().broker_month_view(&key, &access).unwrap();
            let mut journal = LockedJournal::new(|operation| state.lock().unwrap().broker_month_callback(&lease, operation));
            let mut rejected = wire(false);
            assert!(matches!(http::single_month_journal(&mut rejected, &mut http::SystemClock::new(), credential(), "900001", period, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&lease, Operation::Load).is_ok(), &mut journal), Err(http::Failure::Configuration)));
            assert!(rejected.calls.is_empty()); let after = state.lock().unwrap().broker_month_view(&key, &access).unwrap();
            assert_eq!(after.jobs, before.jobs); assert_eq!(after.raw, before.raw);
            assert_eq!(journal.load().unwrap().state, months::State::Prepared);
            assert_eq!(model(&mut state.lock().unwrap(), &access, &account, &mut service), original);
        }
        let original_request = request('d', &previous);
        let lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, original_request.clone(), &source, true).unwrap();
        let mut journal = LockedJournal::new(|operation| state.lock().unwrap().broker_month_callback(&lease, operation));
        let mut provider = wire(false);
        let result = http::single_month_journal(&mut provider, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&lease, Operation::Load).is_ok(), &mut journal).unwrap_or_else(|_| panic!("production clock prior full month rejected"));
        assert!(result.inspection.is_ok()); assert_eq!(provider.calls, vec!["send", "get"]); assert_eq!(*result.raw, raw);
        let expected_hash = nanfeng_core::research::bytes_hash(&raw); assert_eq!(result.sha256, expected_hash);
        let archived = state.lock().unwrap().broker_month_view(&key, &access).unwrap(); assert_eq!(archived.raw.len(), 1);
        let metadata = archived.raw[0].clone(); assert_eq!(metadata.sha256, expected_hash); assert_eq!(metadata.period, previous); assert_eq!(metadata.version, 1);
        assert!(metadata.downloaded_ms >= actual_ms && metadata.downloaded_ms <= chrono::Utc::now().timestamp_millis());
        let completed = journal.load().unwrap(); assert_eq!(completed.state, months::State::Downloaded); assert_eq!(completed.request.credential.owner, profile().user_id);
        assert!(matches!(http::single_month_journal(&mut provider, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || true, &mut journal), Err(http::Failure::AlreadyArchived)));
        assert_eq!(provider.calls, vec!["send", "get"]); assert_eq!(journal.load().unwrap(), completed);
        // A newly downloaded immutable source version never edits the old one
        // or incorporates source-only facts into money or an already Frozen result.
        let changed_raw = String::from_utf8(raw.clone()).unwrap().replace("SYNTHETIC CLOCK ONLY", "SYNTHETIC CLOCK VERSION TWO").into_bytes();
        let changed_request = request('1', &previous);
        let changed_lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, changed_request, &source, true).unwrap();
        let mut changed_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&changed_lease, op));
        let mut changed_wire = wire(false); changed_wire.raw = changed_raw.clone();
        let changed_result = http::single_month_journal(&mut changed_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&changed_lease, Operation::Load).is_ok(), &mut changed_journal).unwrap_or_else(|_| panic!("new source version rejected"));
        assert!(changed_result.inspection.is_ok()); assert_eq!(changed_wire.calls, vec!["send", "get"]);
        let changed_hash = nanfeng_core::research::bytes_hash(&changed_raw); assert_ne!(changed_hash, expected_hash); assert_eq!(changed_result.sha256, changed_hash);
        let versions = state.lock().unwrap().broker_month_view(&key, &access).unwrap(); assert_eq!(versions.raw.len(), 2);
        assert_eq!(versions.raw.iter().find(|m| m.id == metadata.id).unwrap(), &metadata);
        let metadata2 = versions.raw.iter().find(|m| m.sha256 == changed_hash).unwrap().clone(); assert_eq!(metadata2.version, 2); assert!(metadata2.source_changed);
        assert_eq!(model(&mut state.lock().unwrap(), &access, &account, &mut service), original);
        assert_eq!(serde_json::to_vec(&finance(&mut state.lock().unwrap(), &access, F::PortfolioReturnById { id: frozen.id.clone() }, &mut service).finance.unwrap().portfolio_return_frozen.unwrap()).unwrap(), frozen_bytes);
        // Provider faults are injected only at Transport; production timing,
        // classification and original encrypted journal callbacks stay unchanged.
        use months::KnownFailure as K;
        for (index, (fault, expected)) in [("authentication", K::Authentication), ("rate", K::RateLimited), ("unavailable", K::Unavailable), ("redirect", K::RedirectRefused), ("query", K::InvalidQuery), ("protocol", K::InvalidResponse), ("echo", K::CredentialEcho), ("ip", K::IpRestricted), ("reference", K::InvalidReference)].into_iter().enumerate() {
            let rejected_request = months::Request { id: format!("{:032x}", 100 + index), ..request('2', &previous) };
            let rejected_lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, rejected_request, &source, true).unwrap();
            let mut rejected_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&rejected_lease, op));
            let mut rejected_wire = wire(false); rejected_wire.fault = fault;
            assert!(http::single_month_journal(&mut rejected_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&rejected_lease, Operation::Load).is_ok(), &mut rejected_journal).is_err());
            // Failed jobs cannot be loaded through a live lease; inspect their
            // public status view rather than bypassing the authority callback.
            let rejected_view = state.lock().unwrap().broker_month_view(&key, &access).unwrap();
            let failed_job = rejected_view.jobs.iter().find(|j| j.request.id == format!("{:032x}", 100 + index)).unwrap();
            assert_eq!(failed_job.state, months::State::Failed); assert_eq!(failed_job.failure.as_ref(), Some(&expected)); assert!(failed_job.raw_id.is_none());
            assert_eq!(rejected_view.raw, versions.raw);
            assert_eq!(rejected_wire.calls, if matches!(fault, "echo" | "reference") { vec!["send", "get"] } else { vec!["send"] });
            assert_eq!(model(&mut state.lock().unwrap(), &access, &account, &mut service), original);
        }
        let send_unknown_lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, request('2', &previous), &source, true).unwrap();
        let mut send_unknown_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&send_unknown_lease, op));
        let mut send_unknown_wire = wire(false); send_unknown_wire.fault = "send-network";
        assert!(matches!(http::single_month_journal(&mut send_unknown_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&send_unknown_lease, Operation::Load).is_ok(), &mut send_unknown_journal), Err(http::Failure::NetworkUnknown)));
        let send_unknown = send_unknown_journal.load().unwrap(); assert_eq!(send_unknown.state, months::State::RequestUnknown); assert!(send_unknown.reference.is_none() && send_unknown.raw_id.is_none());
        assert!(matches!(http::single_month_journal(&mut send_unknown_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&send_unknown_lease, Operation::Load).is_ok(), &mut send_unknown_journal), Err(http::Failure::SendOutcomeUnknown)));
        assert_eq!(send_unknown_wire.calls, vec!["send"]); assert_eq!(send_unknown_journal.load().unwrap(), send_unknown);
        drop(send_unknown_journal); drop(send_unknown_wire);
        // Cancel through the actual Runtime while production SystemClock is in
        // its real first two-second backoff. The callback must acquire the lock
        // before the wait finishes; cancellation must suppress the first Get.
        let cancel_request = request('3', &previous);
        let cancel_lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, cancel_request.clone(), &source, true).unwrap();
        let signal = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut cancel_wire = wire(false); cancel_wire.send_started = Some(signal.clone());
        let mut cancel_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&cancel_lease, op));
        std::thread::scope(|scope| {
            let waiter_state = state.clone(); let borrowed_lease = &cancel_lease;
            let observer = scope.spawn(move || {
                let started = std::time::Instant::now();
                while !signal.load(std::sync::atomic::Ordering::Acquire) { assert!(started.elapsed() < Duration::from_secs(3)); std::thread::sleep(Duration::from_millis(5)); }
                std::thread::sleep(Duration::from_millis(200));
                let mut runtime = waiter_state.lock().unwrap();
                let job = match runtime.broker_month_callback(borrowed_lease, Operation::Load).unwrap() { crate::mobile_identity::broker_month::ResultValue::Job(job) => job, _ => panic!("cancel observer requires original job") };
                assert_eq!(job.state, months::State::Generating);
                runtime.broker_month_callback(borrowed_lease, Operation::Cancel).unwrap();
                started.elapsed()
            });
            let started = std::time::Instant::now();
            assert!(matches!(http::single_month_journal(&mut cancel_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&cancel_lease, Operation::Load).is_ok(), &mut cancel_journal), Err(http::Failure::CancelledOrStale)));
            assert!(started.elapsed() >= Duration::from_secs(2), "production backoff was not exercised");
            assert!(observer.join().unwrap() < Duration::from_millis(1500), "Runtime lock retained across production wait");
        });
        assert_eq!(cancel_wire.calls, vec!["send"]);
        let cancelled = state.lock().unwrap().broker_month_view(&key, &access).unwrap();
        let cancelled_job = cancelled.jobs.iter().find(|j| j.request.id == cancel_request.id).unwrap(); assert_eq!(cancelled_job.state, months::State::Cancelled); assert!(cancelled_job.raw_id.is_none()); assert_eq!(cancelled.raw, versions.raw);
        assert_eq!(model(&mut state.lock().unwrap(), &access, &account, &mut service), original);
        drop(cancel_journal); drop(cancel_wire);
        let polling_budget = std::env::args().any(|arg| arg == "--polling-budget");
        if polling_budget {
            let polling_lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, request('7', &previous), &source, true).unwrap();
            let mut polling_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&polling_lease, op));
            let mut polling_wire = wire(false); polling_wire.fault = "pending"; let mut actual_clock = http::SystemClock::new();
            assert!(matches!(http::single_month_journal(&mut polling_wire, &mut actual_clock, credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&polling_lease, Operation::Load).is_ok(), &mut polling_journal), Err(http::Failure::TimeoutUnknown)));
            assert!(actual_clock.elapsed() >= Duration::from_secs(77), "production polling pauses were not exercised");
            assert_eq!(polling_wire.calls, vec!["send", "get", "get", "get", "get", "get"]);
            let timed_out = polling_journal.load().unwrap(); assert_eq!(timed_out.state, months::State::GetUnknown); assert_eq!(timed_out.reference.as_deref(), Some("123456789")); assert!(timed_out.raw_id.is_none());
            assert_eq!(state.lock().unwrap().broker_month_view(&key, &access).unwrap().raw, versions.raw);
            assert_eq!(model(&mut state.lock().unwrap(), &access, &account, &mut service), original);
        }
        // Network loss after known Reference persists GetUnknown; recovery must Get only.
        let interrupted_request = request('e', &previous);
        let interrupted = state.lock().unwrap().broker_month_begin_bound(&key, &access, interrupted_request.clone(), &source, true).unwrap();
        let mut pending = LockedJournal::new(|operation| state.lock().unwrap().broker_month_callback(&interrupted, operation)); let mut failure = wire(true);
        assert!(matches!(http::single_month_journal(&mut failure, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&interrupted, Operation::Load).is_ok(), &mut pending), Err(http::Failure::NetworkUnknown)));
        assert_eq!(pending.load().unwrap().state, months::State::GetUnknown); assert_eq!(failure.calls, vec!["send", "get"]);
        let race_request = request('f', &previous);
        let race_lease = state.lock().unwrap().broker_month_begin_bound(&key, &access, race_request.clone(), &source, true).unwrap();
        let mut race_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&race_lease, op));
        let mut race_wire = wire(false); race_wire.lock_after_get = true;
        assert!(matches!(http::single_month_journal(&mut race_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&race_lease, Operation::Load).is_ok(), &mut race_journal), Err(http::Failure::CancelledOrStale)));
        assert_eq!(race_wire.calls, vec!["send", "get"]);
        state.lock().unwrap().lock();
        assert!(journal.load().is_err()); assert!(pending.archive(&raw).is_err());
        drop(pending); drop(journal); drop(provider); drop(failure); drop(changed_journal); drop(changed_wire); drop(race_journal); drop(race_wire);
        // Close and reopen the original encrypted vault with its original OS fixture keys.
        drop(state.lock().unwrap()); drop(state);
        let mut cache = IdentityCache::open(&base.join("cache"), keys.clone()).unwrap(); let grant = cache.offline(&key).unwrap(); drop(cache);
        let mut ledger = Ledger::open_identity(&base.join("finance"), keys.clone(), &grant).unwrap();
        assert_eq!(*ledger.broker_month_raw(&metadata.id).unwrap(), raw);
        assert_eq!(ledger.broker_month_metadata(&metadata.id).unwrap().unwrap(), metadata);
        assert_eq!(*ledger.broker_month_raw(&metadata2.id).unwrap(), changed_raw);
        assert_eq!(ledger.broker_month_metadata(&metadata2.id).unwrap().unwrap(), metadata2);
        let unarchived = ledger.broker_month_load(&race_request.id).unwrap().unwrap(); assert_eq!(unarchived.state, months::State::Generating); assert!(unarchived.raw_id.is_none()); drop(ledger);
        let mut runtime = Runtime::open(base.clone(), keys.clone()).unwrap(); service.offline = true;
        let fresh = runtime.dispatch(Request::Offline { key: key.clone() }, &mut service).unwrap().access_id; assert_ne!(fresh, access);
        let fresh_source = runtime.broker_month_view(&key, &fresh).unwrap().source; assert_ne!(fresh_source, source);
        let before = runtime.broker_month_view(&key, &fresh).unwrap();
        assert!(matches!(runtime.broker_month_begin_bound(&key, &fresh, interrupted_request.clone(), &source, false), Err(http::Failure::CancelledOrStale)));
        let other_owner_key = format!("{}-{}", profile().authority, "4".repeat(32));
        assert!(matches!(runtime.broker_month_begin_bound(&other_owner_key, &fresh, interrupted_request.clone(), &fresh_source, false), Err(http::Failure::CancelledOrStale)));
        assert!(matches!(runtime.broker_month_begin_bound(&key, &access, interrupted_request.clone(), &fresh_source, false), Err(http::Failure::CancelledOrStale)));
        let after = runtime.broker_month_view(&key, &fresh).unwrap(); assert_eq!(after.jobs, before.jobs); assert_eq!(after.raw, before.raw);
        assert_eq!(model(&mut runtime, &fresh, &account, &mut service), original);
        assert_eq!(serde_json::to_vec(&finance(&mut runtime, &fresh, F::PortfolioReturnById { id: frozen.id.clone() }, &mut service).finance.unwrap().portfolio_return_frozen.unwrap()).unwrap(), frozen_bytes);
        let resumed = runtime.broker_month_begin_bound(&key, &fresh, interrupted_request, &fresh_source, false).unwrap();
        let state = Arc::new(Mutex::new(runtime)); let mut resumed_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&resumed, op));
        let mut resumed_wire = Wire { state: state.clone(), from, to, raw: raw.clone(), calls: vec![], fail_get: false, lock_after_get: false, fault: "", send_started: None };
        let replay = http::single_month_journal(&mut resumed_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&resumed, Operation::Load).is_ok(), &mut resumed_journal).unwrap_or_else(|_| panic!("production-clock known-reference recovery rejected"));
        assert!(replay.inspection.is_ok()); assert_eq!(resumed_wire.calls, vec!["get"]);
        let mut restored = state.lock().unwrap().broker_month_view(&key, &fresh).unwrap(); restored.raw.sort_by_key(|m| m.version); assert_eq!(restored.raw, vec![metadata, metadata2]);
        assert_eq!(model(&mut state.lock().unwrap(), &fresh, &account, &mut service), original);
        assert_eq!(serde_json::to_vec(&finance(&mut state.lock().unwrap(), &fresh, F::PortfolioReturnById { id: frozen.id.clone() }, &mut service).finance.unwrap().portfolio_return_frozen.unwrap()).unwrap(), frozen_bytes);
        drop(resumed_journal); drop(resumed_wire);
        // Invalid report evidence remains immutable and quarantined. Neither the
        // current clock nor a source-bound rebuild may turn it into formal facts.
        let mut active_access = fresh.clone();
        for (id, fault) in [('4', "wrong-account"), ('5', "wrong-month"), ('6', "schema")] {
            let current_source = state.lock().unwrap().broker_month_view(&key, &active_access).unwrap().source;
            let bad_request = request(id, &previous);
            let bad_lease = state.lock().unwrap().broker_month_begin_bound(&key, &active_access, bad_request.clone(), &current_source, true).unwrap();
            let mut bad_journal = LockedJournal::new(|op| state.lock().unwrap().broker_month_callback(&bad_lease, op));
            let mut bad_wire = Wire { state: state.clone(), from: previous_first.format("%Y%m%d").to_string(), to: last_previous.format("%Y%m%d").to_string(), raw: raw.clone(), calls: vec![], fail_get: false, lock_after_get: false, fault, send_started: None };
            let downloaded = http::single_month_journal(&mut bad_wire, &mut http::SystemClock::new(), credential(), "900001", &previous, "U_SYN_CLOCK", || state.lock().unwrap().broker_month_callback(&bad_lease, Operation::Load).is_ok(), &mut bad_journal).unwrap_or_else(|_| panic!("invalid evidence must remain quarantined original Raw"));
            assert!(downloaded.inspection.is_err()); assert_eq!(bad_wire.calls, vec!["send", "get"]);
            let bad_job = bad_journal.load().unwrap(); assert_eq!(bad_job.state, months::State::Quarantined);
            let view = state.lock().unwrap().broker_month_view(&key, &active_access).unwrap();
            let bad_meta = view.raw.iter().find(|m| Some(&m.id) == bad_job.raw_id.as_ref()).unwrap();
            assert!(!bad_meta.envelope_accepted); assert_eq!(bad_meta.sha256, nanfeng_core::research::bytes_hash(&downloaded.raw));
            for old in &restored.raw { assert_eq!(view.raw.iter().find(|m| m.id == old.id).unwrap(), old); }
            let rejected = state.lock().unwrap().dispatch(Request::Finance { key: key.clone(), access_id: active_access.clone(), operation: Box::new(F::BrokerMonthParsedRebuild { raw_id: bad_meta.id.clone(), source: view.source, confirmed: true }) }, &mut service).unwrap();
            assert!(rejected.error.as_deref().is_some_and(|e| e.contains("BROKER_MONTH_RAW_QUARANTINED"))); assert!(rejected.finance.is_none());
            active_access = state.lock().unwrap().dispatch(Request::Offline { key: key.clone() }, &mut service).unwrap().access_id;
            assert_eq!(model(&mut state.lock().unwrap(), &active_access, &account, &mut service), original);
            assert_eq!(serde_json::to_vec(&finance(&mut state.lock().unwrap(), &active_access, F::PortfolioReturnById { id: frozen.id.clone() }, &mut service).finance.unwrap().portfolio_return_frozen.unwrap()).unwrap(), frozen_bytes);
        }
        assert_eq!(http::SystemClock::new().utc_month(), current, "month rollover requires fresh independent expectations");
        println!("{}", json!({"contract":"production-system-clock-original-runtime-ledger","observedUtcMs":actual_ms,"currentMonth":current,"futureMonth":future,"previousMonth":previous,"currentFutureConfigurationNoHttpRawFinancialWrite":true,"knownReferenceColdResumeGetOnly":true,"sameRawDeduplicated":true,"immutableCrossRawVersions":true,"inflightLockNoArchive":true,"knownFailureCases":9,"knownFailureNoRawFinancialWrite":true,"sendOutcomeUnknownNoResend":true,"actualBackoffCancellationSuppressesGet":true,"runtimeLockAvailableDuringActualWait":true,"quarantineCases":3,"quarantineCannotRebuildParsed":true,"productionPollingBudgetExercised":polling_budget,"originalOwnerHashFinanceFrozenExact":true,"staleSourceOwnerAccessDenied":true,"syntheticTransportOnly":true,"actualIbkrVerified":false}));
    }).unwrap().join().unwrap();
}
