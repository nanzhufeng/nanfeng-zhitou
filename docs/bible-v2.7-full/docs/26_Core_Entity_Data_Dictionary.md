# 26｜核心实体数据字典（设计级，不直接等同最终 SQL）

> 最终字段类型、索引和约束由 ADR、PoC 和 Migration 固定。本字典用于防止 Codex 漏掉关键语义。

## Identity

### User

- id
- email/username
- display_name
- status
- reporting_currency_id
- created_at/updated_at

### Device

- id, user_id
- device_name, platform
- public_key/device_key_ref
- last_seen/last_sync
- status/revoked_at

### Portfolio / Membership

- portfolio_id, owner_user_id
- name, strategy, reporting_currency
- future family_group/membership/role

## Market Master

### Currency

- id, code, name, symbol, minor_unit, active

### FXRateObservation

- base_currency, quote_currency, rate
- effective_at, recorded_at
- source_id, quality_status

### Instrument

- id, type, legal_name
- issuer/company_id
- isin/figi/fund_code 等可选标识
- status

### Listing

- id, instrument_id
- exchange/MIC, symbol, currency, timezone
- valid_from/valid_to

### PriceObservation

- listing/instrument
- interval, OHLCV
- currency, effective_at, recorded_at
- source_id
- raw_unadjusted, adjustment_version
- quality_status

### CorporateAction

- instrument_id, type
- ex/effective/pay dates
- ratio/cash amount/currency
- source_id, raw_ref, status

## Accounts and Ledger

### Institution

- id, name, type, region
- supported_connector_types

### Account

- id, user_id, institution_id
- name, account_type, base_currency
- status, opened_at, closed_at
- sync_method, cost_basis_method
- privacy_level

### Transaction/LedgerEvent

- id, account_id, instrument_id
- type, quantity, unit_price
- gross/fee/tax/net amounts
- currency
- trade_at, settlement_at, effective_at, recorded_at
- source/import_batch/external_id
- reversal/correction reference
- provenance, version

### PositionProjection

- account_id, instrument_id, as_of
- settled/unsettled quantity
- book_cost, average_cost
- price_ref/fx_ref
- derived_event_seq, calculated_at
- confidence/status

### AccountSnapshot

- account_id, as_of
- confirmed/estimated
- original/reporting currency values
- cash/securities/funds/liabilities
- calculation_version, source set
- confidence

### Liability

- id, account/institution
- type, balance, currency
- interest rate, due date, statement date
- minimum payment, confirmed/estimated

### ReconciliationRun/Item

- account_id, comparison_as_of
- external_snapshot_ref/local_snapshot_ref
- status, total_difference
- item category, expected/actual/difference
- resolution action and resulting event

## Funds

### FundProfile

- instrument_id
- manager, category, benchmark
- management/custody/sales fees
- QDII flag, settlement rules

### FundNAVObservation

- fund_id, nav, accumulated_nav
- nav_date, recorded_at, source
- confirmed/estimated, quality

### FundAccountState

- account_id
- confirmed shares/cash/pending
- confirmed_at
- estimated value/as_of
- confidence

## Research

### Company

- id, name, industry, description
- related instruments

### ResearchBranch

- id, company/topic
- bull/base/bear/custom type
- parent/version/status

### ThesisVersion

- id, company/branch
- title/content/status/confidence
- effective_at/recorded_at
- previous_version_id
- provenance/author

### AssumptionVersion

- thesis_id
- description, metric
- target/operator/deadline
- status, validation cadence
- previous_version

### AssumptionValidation

- assumption_id, as_of
- actual value, source/evidence
- result, comment

### RiskVersion

- company/thesis
- category, probability_level, impact_level
- monitor rule, status
- previous_version

### Evidence

- source_id/document ref
- quote/structured field/page/position
- support/counter/neutral
- reliability, verified
- linked entity/version

### ContentProvenance

- HUMAN/AI_GENERATED/IMPORTED/SYSTEM_GENERATED
- creator/provider/model/prompt
- source references

## Valuation and Opportunity

### ValuationVersion

- company/instrument
- model/formula version
- as_of/status
- financial data snapshot
- price/fx/share count references
- bear/base/bull assumptions/results
- confirmed_by/confirmed_at
- previous_version

### ValuationAssumption

- name, value, unit
- source/provenance
- scenario

### OpportunityRule

- instrument/company
- rule type/operator/value
- dependency rules
- cooldown, status
- created/updated/version

### DisciplineRule

- user/portfolio scope
- condition, severity
- effective dates and version

## Journal

### DecisionVersion

- company/instrument
- action, date
- price/quantity/amount/weight
- reason, assumptions, risks, invalidation
- snapshot refs
- provenance and version

### Review

- decision/ref
- type: buy/sell/market/investment/system
- review date/period
- result, lessons, rule change candidate
- evidence and benchmark

## AI

### AIProviderConfig

- provider, base_url, keychain_ref
- enabled, privacy, timeout, retry

### ModelRegistry

- provider/model/version/release date/source
- license name/version
- commercial, thresholds, SaaS resale
- privacy/storage
- capabilities/context/pricing
- status and evaluation

### AIRequestTrace

- trace_id/task/model_alias
- candidates/attempts/fallback
- actual model/version
- usage/cost/latency
- input hash/prompt version
- privacy and final status

### AICandidate

- task/entity ref
- raw/structured output
- evidence links
- validation status
- provisional/confirmed/rejected

## Import/Connector/Sync

### DataSourceRegistry

- source/provider/type/coverage
- freshness, reliability, cost
- license/ToS, status

### ConnectorInstance

- type/account/source
- config metadata, secret refs
- health/last success

### RawArtifact

- batch/source/account
- local encrypted path/object ref
- hash/MIME/size
- fetched_at/as_of
- connector/parser version

### ImportTask/Item/Commit

- task status and raw ref
- candidate fields/confidence/validation
- user correction
- resulting event IDs

### SyncEvent

- event/user/device/entity
- operation/base/new version
- encrypted payload/idempotency
- effective/recorded timestamps

### AuditLog

- actor/device/action/target
- before/after summary
- reason, trace/import/reconciliation refs
- timestamp
