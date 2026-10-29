import assert from "node:assert/strict";
import {
  updatePairCounterparty,
  serializePairForPreview,
} from "./portfolioReturnsTransferDraft.ts";

const usdDebit = { id: "usd-debit", amount: "-105", currency: "USD" };
const eurCredit = { id: "eur-credit", amount: "90", currency: "EUR" };
const enteredOnCredit = {
  other: "",
  zero_fees_confirmed: false,
  fee_tax_draft: {
    currency: "EUR",
    principal: "100",
    fee: "2",
    tax: "3",
    evidence: "synthetic direct USD/EUR bank statement",
  },
};

const paired = updatePairCounterparty(
  enteredOnCredit,
  eurCredit,
  [usdDebit, eurCredit],
  usdDebit.id,
);
assert.equal(paired.fee_tax_draft.currency, "USD");
assert.deepEqual(serializePairForPreview(paired), {
  other: usdDebit.id,
  zero_fees_confirmed: false,
  fee_tax: {
    currency: "USD",
    principal: "100",
    fee: "2",
    tax: "3",
    evidence: "synthetic direct USD/EUR bank statement",
  },
});
console.log("portfolio returns cross-currency fee-tax draft contract: pass");
