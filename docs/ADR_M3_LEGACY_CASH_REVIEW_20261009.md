# M3 legacy dividend and mixed cash source review

## Scope and owner

MC-12/13/14/16, within the existing IBKR monthly source review and immutable financial Journal. This increment does not change financial ownership, cash arithmetic, source dates, or corporate-action entitlement rules.

## Verified problem

The explicit cash-order review entry decoded every same-clock event as a generic economic Provenance. A valid old dividend event instead carries its complete broker dividend Receipt. The independently constructed synthetic v1 wire passes the original SDK dividend receipt reader, generic receipt reader, account read, and immutable source checks before review fails with `unknown field token`.

The fixture uses the public immutable Journal, original dividend association, and source-binding APIs in a newly owned temporary vault. It never edits existing events or an actual user's vault. The mixed case declares a shared legacy Journal order domain and must pass both original SDK receipt readers. It is not evidence that every historical producer generated this precise synthetic combination.

## Decision

Validate each existing row through its original generic or dividend SDK receipt reader, including complete source-first dividend cash-record matching. Keep the complete same-clock set, owner, external account, currency, effective time, financial prefix, source-binding prefix, explicit reason, confirmation, expiry, and competition checks.

Use only the set's existing common recognized legacy order domain: `ibkr-flex-economic-event-v1` or `ibkr-flex-dividend-receipt-v1`. This preserves the old financial interpretation. Reject foreign or inconsistent domains; never infer an order between incompatible domains or rewrite old facts. The reviewed new event and immutable proof retain this exact domain. Existing generic proofs remain compatible.

The frontend consumer accepts these two domain declarations and requires every supplied row to match the preview domain. It verifies original serialized bytes/proof binding and performs no financial calculation or write authorization.

## Evidence and remaining layers

Current public SDK contracts cover old dividend and mixed dividend/generic complete sets, independent cash expectations 807.25 / 807, unchanged old events/trades/Raw, original income Sources, and whole Sources/receipts after real SDK close/reopen. The frontend contract consumes actual SDK serde DTOs stored only in private service files; it is not a Native Runtime or device bridge proof.

The original Native Runtime public wire now validates both synthetic legacy sets: explicit source review and separate fee confirmation, independent cash 807.25 / 807, entire first confirm reply discarded, pre-confirm expected whole Receipt read with the original token and a fresh source stamp after Runtime drop/reopen, unchanged old facts/trades, original dividend and generic receipts, and whole income Sources across cold. Raw whole bytes are additionally checked through the original storage reader while Runtime financial ownership is closed. No Native production fix was necessary; the first two failures were probe compilation errors.

The original BrokerMonthEconomicSource and Ledger DOM contracts consume complete actual Native preview/proof/receipt and ParsedSource objects: 15 contracts for each case, 30 total. The UI transport and financial snapshot scaffolds remain mocks; this is not actual App IPC or device proof. One stale component assertion incorrectly prohibited receipt-only lookup after current Raw revision. It was replaced with separate wrong-owner refusal and same-owner new-source/original-token read assertions, retaining zero old-token re-confirm and whole-receipt qualification. Current types and the two public feature-review contracts pass. Evidence: `.runtime/android-identity-qa/m3-native-legacy-handoff-01a11d22.json`.

ARM after the preceding SDK Rust change, actual app foreground/background/lock/cold, and device UI remain separate acceptance layers. The protected adf18de6 QA APK was built before that SDK increment and does not contain it. This stage did not build or install another APK.

Rollback uses source history and the protected prior QA package. Do not roll back or rewrite financial data, schemas, or old frozen evidence.

After a future real vault records a reviewed proof in the newly supported dividend domain, an older reader that only recognizes the generic domain may fail closed. The protected pre-increment QA package is not proof of readable downgrade compatibility. No actual user vault was given such a new record in this stage.
