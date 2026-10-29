# 29｜数据库 Schema 参考（非最终 Migration）

> 目的：把关键实体、精度、时间和版本要求表达清楚。正式 SQL 需在 Decimal/加密/SQLite 方案 ADR 后生成。

## 1. 货币和 Instrument

```sql
CREATE TABLE currencies (
  id TEXT PRIMARY KEY,
  code TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  symbol TEXT,
  minor_unit INTEGER NOT NULL,
  is_active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE instruments (
  id TEXT PRIMARY KEY,
  instrument_type TEXT NOT NULL,
  legal_name TEXT NOT NULL,
  issuer_company_id TEXT,
  isin TEXT,
  figi TEXT,
  status TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE listings (
  id TEXT PRIMARY KEY,
  instrument_id TEXT NOT NULL REFERENCES instruments(id),
  exchange_mic TEXT NOT NULL,
  symbol TEXT NOT NULL,
  trading_currency_id TEXT NOT NULL REFERENCES currencies(id),
  timezone TEXT NOT NULL,
  valid_from TEXT NOT NULL,
  valid_to TEXT
);
```

## 2. 价格和汇率

```sql
CREATE TABLE price_observations (
  id TEXT PRIMARY KEY,
  listing_id TEXT NOT NULL REFERENCES listings(id),
  interval TEXT NOT NULL,
  effective_at TEXT NOT NULL,
  recorded_at TEXT NOT NULL,
  open_decimal TEXT,
  high_decimal TEXT,
  low_decimal TEXT,
  close_decimal TEXT NOT NULL,
  volume_decimal TEXT,
  source_id TEXT NOT NULL,
  quality_status TEXT NOT NULL,
  adjustment_version TEXT
);

CREATE TABLE fx_rate_observations (
  id TEXT PRIMARY KEY,
  base_currency_id TEXT NOT NULL REFERENCES currencies(id),
  quote_currency_id TEXT NOT NULL REFERENCES currencies(id),
  rate_decimal TEXT NOT NULL,
  effective_at TEXT NOT NULL,
  recorded_at TEXT NOT NULL,
  source_id TEXT NOT NULL,
  quality_status TEXT NOT NULL
);
```

## 3. 账户和交易

```sql
CREATE TABLE accounts (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL,
  institution_id TEXT NOT NULL,
  name TEXT NOT NULL,
  account_type TEXT NOT NULL,
  base_currency_id TEXT NOT NULL REFERENCES currencies(id),
  status TEXT NOT NULL,
  sync_method TEXT NOT NULL,
  cost_basis_method TEXT NOT NULL,
  opened_at TEXT,
  closed_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE ledger_transactions (
  id TEXT PRIMARY KEY,
  account_id TEXT NOT NULL REFERENCES accounts(id),
  instrument_id TEXT REFERENCES instruments(id),
  transaction_type TEXT NOT NULL,
  quantity_decimal TEXT,
  unit_price_decimal TEXT,
  gross_amount_decimal TEXT,
  fee_amount_decimal TEXT,
  tax_amount_decimal TEXT,
  net_amount_decimal TEXT NOT NULL,
  currency_id TEXT NOT NULL REFERENCES currencies(id),
  trade_at TEXT,
  settlement_at TEXT,
  effective_at TEXT NOT NULL,
  recorded_at TEXT NOT NULL,
  source_id TEXT NOT NULL,
  import_batch_id TEXT,
  external_id TEXT,
  dedupe_hash TEXT NOT NULL,
  reverses_transaction_id TEXT REFERENCES ledger_transactions(id),
  provenance TEXT NOT NULL,
  created_by TEXT NOT NULL
);
```

## 4. Position Projection 和快照

```sql
CREATE TABLE position_projections (
  account_id TEXT NOT NULL REFERENCES accounts(id),
  instrument_id TEXT NOT NULL REFERENCES instruments(id),
  settled_quantity_decimal TEXT NOT NULL,
  unsettled_quantity_decimal TEXT NOT NULL,
  book_cost_decimal TEXT NOT NULL,
  average_cost_decimal TEXT,
  cost_currency_id TEXT NOT NULL REFERENCES currencies(id),
  derived_event_seq INTEGER NOT NULL,
  calculated_at TEXT NOT NULL,
  PRIMARY KEY(account_id, instrument_id)
);

CREATE TABLE account_snapshots (
  id TEXT PRIMARY KEY,
  account_id TEXT NOT NULL REFERENCES accounts(id),
  as_of TEXT NOT NULL,
  recorded_at TEXT NOT NULL,
  status TEXT NOT NULL,
  original_value_decimal TEXT NOT NULL,
  original_currency_id TEXT NOT NULL,
  reporting_value_decimal TEXT NOT NULL,
  reporting_currency_id TEXT NOT NULL,
  price_set_version TEXT,
  fx_set_version TEXT,
  calculation_version TEXT NOT NULL,
  confidence_score_decimal TEXT,
  source_summary_json TEXT NOT NULL
);
```

## 5. 研究版本

```sql
CREATE TABLE thesis_versions (
  id TEXT PRIMARY KEY,
  company_id TEXT NOT NULL,
  branch_id TEXT,
  title TEXT NOT NULL,
  content TEXT NOT NULL,
  status TEXT NOT NULL,
  confidence_level TEXT,
  invalidation_conditions_json TEXT,
  previous_version_id TEXT REFERENCES thesis_versions(id),
  provenance TEXT NOT NULL,
  author_id TEXT NOT NULL,
  effective_at TEXT NOT NULL,
  recorded_at TEXT NOT NULL
);

CREATE TABLE evidence_items (
  id TEXT PRIMARY KEY,
  source_id TEXT NOT NULL,
  source_locator_json TEXT NOT NULL,
  excerpt TEXT,
  evidence_role TEXT NOT NULL,
  reliability_level TEXT NOT NULL,
  verified INTEGER NOT NULL,
  recorded_at TEXT NOT NULL
);
```

## 6. 估值版本

```sql
CREATE TABLE valuation_versions (
  id TEXT PRIMARY KEY,
  company_id TEXT NOT NULL,
  instrument_id TEXT,
  model_type TEXT NOT NULL,
  formula_version TEXT NOT NULL,
  as_of TEXT NOT NULL,
  status TEXT NOT NULL,
  input_snapshot_json TEXT NOT NULL,
  result_snapshot_json TEXT NOT NULL,
  current_price_ref TEXT,
  previous_version_id TEXT REFERENCES valuation_versions(id),
  provenance TEXT NOT NULL,
  confirmed_by TEXT,
  confirmed_at TEXT,
  recorded_at TEXT NOT NULL
);
```

## 7. 导入和原始文件

```sql
CREATE TABLE raw_artifacts (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL,
  account_id TEXT,
  source_id TEXT NOT NULL,
  encrypted_path TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  mime_type TEXT,
  fetched_at TEXT NOT NULL,
  business_as_of TEXT,
  connector_version TEXT NOT NULL,
  parser_version TEXT,
  sensitivity_level TEXT NOT NULL
);
```

## 8. 约束说明

- Decimal 暂以 TEXT 示意，最终由 ADR 决定。
- 所有时间存 ISO 8601 UTC，同时保留市场/原始时区元数据。
- JSON 字段用于变化快/嵌套快照，不替代可查询的一等字段。
- 索引应围绕 user/account/instrument/effective_at/source/dedupe 创建。
- 外键和 CHECK 约束在 SQLite 实际启用并测试。
