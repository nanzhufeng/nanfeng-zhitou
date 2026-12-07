/** Display requests and independent market observations preserve the open
 * workspace. Financial commands keep their original feedback and write lifecycle. */
const displayReads=new Set(['fund_view','fund_originals','fund_original_candidate','fund_original','summary_scope_view','portfolio_return_history_page','market_insight_list','investment_review_view','typed_decision_view','sell_followup_view','meeting_view','watch_view','fund_settlement_view','market_tool_notes','read','accounts']);
const accountAnalysisReads = new Set([
 'broker_account_analysis', 'broker_month_statement_read',
 'broker_activity_sources', 'broker_activity_analysis',
 'broker_daily_sources', 'broker_daily_read', 'broker_daily_analysis',
 'broker_flex_daily_sources', 'broker_flex_daily_analysis',
 'broker_holding_close_sources', 'broker_holding_day_record', 'broker_holding_days', 'broker_local_analysis_summary',
 'broker_asset_snapshot_read', 'ibkr_screenshot_read',
 'fund_account_analysis', 'fund_ledger_account_analysis', 'ledger_security_account_analysis',
]);
export function isAccountAnalysisRead(action: unknown) {
 return typeof action === 'string' && accountAnalysisReads.has(action);
}
export function isIdentityDisplayRead(request: Record<string, unknown>) {
 if (request.action !== 'finance' || !request.operation || typeof request.operation !== 'object') return false;
 const action = (request.operation as Record<string, unknown>).action;
 return isAccountAnalysisRead(action) || displayReads.has(String(action));
}
type Session={profile:unknown;mode:string;access_id:string;error:string|null;preferences?:unknown;google_account?:boolean;google_avatar?:string|null;profiles:unknown[];devices:unknown[];finance?:{unlocked:boolean;readonly:boolean;location:string}|null};
/** Panel data stays with its panel; identity and permission changes still publish
 * through the normal root path before any new private content can be accepted. */
export function retainsDisplaySession(previous:Session|null,next:Session){
 if(!previous||next.error||!next.profile||!next.access_id||!next.finance?.unlocked||!previous.finance?.unlocked||next.finance.readonly!==previous.finance.readonly||next.finance.location!==previous.finance.location)return false;
 const metadata=(s:Session)=>[s.profile,s.mode,s.access_id,s.preferences??null,s.google_account??false,s.google_avatar??null,s.profiles,s.devices];
 return JSON.stringify(metadata(previous))===JSON.stringify(metadata(next));
}
