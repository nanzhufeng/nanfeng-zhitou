import {sameFundDraft} from "./fundDraftReceipt";
import type {MarketQuotePreview,MarketQuoteSnapshot} from "./MarketQuotePanel";

export function matchesMarketQuoteReceipt(saved:MarketQuoteSnapshot|undefined,p:MarketQuotePreview):saved is MarketQuoteSnapshot {
 if(!saved||saved.command.id!==p.token||saved.command.id!==p.command.id||!Number.isSafeInteger(saved.command.confirmed_ms)||saved.command.confirmed_ms<p.prepared_ms)return false;
 const {confirmed_ms:_savedTime,...actual}=saved.command;
 const {confirmed_ms:_preparedTime,...expected}=p.command;
 return sameFundDraft(actual,expected)&&sameFundDraft(saved.view,p.view);
}
