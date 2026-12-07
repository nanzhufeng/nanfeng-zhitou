//! Fixture process for replaying App IPC against the Android-linked Runtime.
use super::{login, profile, Keys, Request, Runtime, Service};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::sync::Arc;

pub fn run() {
    std::thread::Builder::new()
        .stack_size(12 * 1024 * 1024)
        .spawn(serve)
        .unwrap()
        .join()
        .unwrap();
}

fn serve() {
    let home = tempfile::tempdir().unwrap();
    let base = home.path().join("identity");
    let keys = Arc::new(Keys::default());
    let mut service = Service {
        mismatch: false,
        offline: false,
    };
    let now: i64 = 1_796_418_060_000;
    let mut runtime = Runtime::open(base.clone(), keys.clone()).unwrap();
    let mut access = runtime.dispatch(login(), &mut service).unwrap().access_id;
    let granted = |access: &str, operation: Value| json!({"action":"finance", "key":profile().key(), "access_id":access, "operation":operation});
    for account in ["U1000001", "U1000002"] {
        let seed = json!({
            "action":"ibkr_screenshot_save", "confirmed":true, "snapshot":{
                "version":1, "broker":"ibkr", "account":account, "currency":"USD",
                "captured_ms":now-3_600_000, "source_date":"2026-12-04", "source_time":"08:00",
                "source_hashes":["a".repeat(64)], "securities_value":"200", "holding_profit":"20",
                "principal":{"opening":"100", "net_inflows":"80", "amount":"180"},
                "positions":[{"symbol":"MSFT", "name":"Fixture", "quantity":"2", "market_value":"200",
                  "price":"100", "average_cost":"90", "profit":"20", "profit_percent":"11.11"}]
            }
        });
        let op = serde_json::from_value(granted(&access, seed)).unwrap();
        let reply = runtime
            .dispatch_with_finance_clock(op, &mut service, || Ok(now))
            .unwrap();
        assert!(reply.error.is_none(), "{:?}", reply.error);
    }
    let mut seed_account = |operation| {
        let request = serde_json::from_value(granted(&access, operation)).unwrap();
        let reply = runtime
            .dispatch_with_finance_clock(request, &mut service, || Ok(now))
            .unwrap();
        assert!(reply.error.is_none(), "{:?}", reply.error);
        serde_json::to_value(reply.finance.unwrap()).unwrap()
    };
    let opening = seed_account(json!({
        "action":"preview", "currency":"USD", "input":{
            "kind":"account", "label":"Isolated verified cash", "opening":"100",
            "opening_ms":1_790_000_001_000i64, "evidence":"independently confirmed synthetic opening"
        }
    }));
    let account = seed_account(json!({"action":"confirm", "token":opening["preview"]["token"]}))
        ["snapshot"]["account"]["id"]
        .clone();
    let activity = concat!(
        "Statement,Header,Field,Value\n",
        "Statement,Data,Period,\"九月 1, 2026 - 九月 27, 2026\"\n",
        "账户信息,Header,域名称,域值\n账户信息,Data,账户,U1000003\n",
        "交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n",
        "存款和取款,Header,货币,结算日期,描述,金额\n",
        "存款和取款,Data,USD,2026-09-27,Synthetic deposit,10\n存款和取款,Data,总计,,,10\n",
        "现金报告,Header,货币总结,货币,总数,证券,期货,\n现金报告,Data,期末已结算现金,USD,110,110,0,\n"
    );
    let archived = seed_account(
        json!({"action":"file_archive_activity", "name":"fixture-activity.csv", "raw":activity.as_bytes()}),
    );
    let cash = seed_account(json!({
        "action":"activity_cash_import_preview", "file_id":archived["file"]["id"], "source_line":8,
        "account":account, "effective_ms":1_790_503_200_000i64, "offset_minutes":0,
        "mapping_evidence":"isolation: account U1000003 and USD cash receipt"
    }));
    seed_account(json!({
        "action":"activity_cash_import_confirm", "token":cash["activity_cash_import_preview"]["token"],
        "distinct_reason":""
    }));

    let security = seed_account(json!({
        "action":"define_security", "symbol":"SYNCL", "venue":"XNAS", "currency":"USD",
        "kind":"stock","name":"Synthetic USD security","timezone":"America/New_York",
        "from_ms":1, "evidence":"independently confirmed instrument"
    }));
    let listing = security["securities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["symbol"] == "SYNCL")
        .unwrap()["listing"]
        .clone();
    let day = 86_400_000;
    let close = now - 60_000;
    let purchase = seed_account(json!({
        "action":"preview","currency":"USD","listing":listing,
        "input":{
            "kind":"trade","account":account,"side":"buy","quantity":"2","price":"20",
            "fee":"1","tax":"0.25","trade_ms":close-2*day-3_600_000,
            "settlement_ms":close-day-3_600_000,"evidence":"confirmed synthetic local execution"
        }
    }));
    seed_account(json!({"action":"confirm","token":purchase["preview"]["token"]}));
    for (label, at, price) in [
        ("2026-12-03", close - day, "24"),
        ("2026-12-04", close, "25"),
    ] {
        let source = |kind: &str| {
            json!({
                "name":"synthetic confirmed market source","version":"v1","kind":kind,
                "permission":"local_use_declared","allows_cache":true,"allows_display":true,
                "coverage":"complete","from_ms":at-60_000,"to_ms":at+60_000,"delay_ms":0
            })
        };
        for (kind, raw) in [
            (
                "quote",
                json!({"kind":"quote","effective_ms":at,"price":price,"status":"derived_estimate","interval":"tick"}),
            ),
            (
                "session",
                json!({"kind":"session","effective_ms":at,"status":"trading"}),
            ),
        ] {
            let market = seed_account(json!({
                "action":"market_file","listing":listing,"offset":-300,"market_date":label,
                "source":source(kind),"raw":serde_json::to_vec(&raw).unwrap()
            }));
            assert!(
                market["market_record"]["observation"].is_object(),
                "{market:?}"
            );
        }
    }

    let portfolio = seed_account(json!({
        "action":"summary_scope_prepare","draft":{
            "label":"Synthetic verified brokerage account","cash_accounts":[account],"groups":[],
            "reason":"Only this account and its confirmed facts"
        }
    }));
    let portfolio = seed_account(json!({
        "action":"summary_scope_finish","token":portfolio["summary_scope_preview"]["id"],
        "publish":true,"confirmed":true
    }));
    seed_account(json!({
        "action":"account_principal_record", "id":"4".repeat(32),
        "scope_id":portfolio["summary_scope"]["id"],"currency":"USD","confirmed":true,
        "history":{"start_date":"2026-12-01","through_date":"2026-12-04","opening":"110","flows":[]},
        "evidence":"verified synthetic opening and prior deposit"
    }));

    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let input: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let request = match input.get("fixture").and_then(Value::as_str) {
            Some("cold_reopen") => {
                drop(runtime);
                runtime = Runtime::open(base.clone(), keys.clone()).unwrap();
                access = runtime.dispatch(login(), &mut service).unwrap().access_id;
                granted(&access, json!({"action":"open", "create":false}))
            }
            Some("boot") => granted(&access, json!({"action":"open", "create":false})),
            _ => input,
        };
        let result = serde_json::from_value::<Request>(request)
            .map_err(|e| e.to_string())
            .and_then(|op| runtime.dispatch_with_finance_clock(op, &mut service, || Ok(now)))
            .and_then(|reply| serde_json::to_value(reply).map_err(|e| e.to_string()));
        let result = result.unwrap_or_else(|error| json!({"error":error}));
        writeln!(stdout, "{result}").unwrap();
        stdout.flush().unwrap();
    }
}
