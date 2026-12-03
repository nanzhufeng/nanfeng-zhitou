// Literal local source-review DTOs, independently specified from public Rust/TS contracts.
// No original Native fixture is reconstructed or represented by these examples.
export const sourceAccount='3'.repeat(32),sourceProfile='4'.repeat(32),sourceOwner='6'.repeat(32);
const hash='98dbd195cf5c43ded7ebfc72383d137026e4cfcbec975f36d1ee0e4894476d9f',now='1767657600000',cutoff='1767571200000';
const common={profile_id:sourceProfile,account:sourceAccount,account_reference:sourceAccount,original_id:'5'.repeat(32),original_sha256:hash,currency:'CNY',cutoff_ms:cutoff,locator:'本地合成原件第1行',mapping_reason:'本地合成来源对应，仅用于隔离回归'};
const boundary={facts:'4',orders:'2',confirmations:'1',terminations:'0'};
export const sourceFundView={accounts:[{account:{id:sourceAccount,platform:'southern',label:'局部来源合成账户',created_ms:1},profile:{id:sourceProfile,account_reference:sourceAccount,capabilities:['manual_confirmation'],enabled:true,recorded_ms:1,source_summary:'本地合成配置'}}],platforms:[],files:[]};
export const sourceOriginal={id:common.original_id,scope:{owner:sourceOwner,platform:'southern',account_reference:sourceAccount,profile_id:sourceProfile},canonical_source:{archive:'local-source.txt'},published_ms:1767571200000,collected_ms:1767571200000,document:Array.from(new TextEncoder().encode('本地合成申购与赎回来源：申购申请1200.125元，赎回申请12.125份，实际现金98.25元；三种口径独立。')),document_sha256:hash};
export function sourceItem(kind,index=1){
 const id=index.toString(16).padStart(32,'0'),owner=sourceOwner,reviewed_ms=now,profile_fingerprint=hash,facts_fingerprint=hash;
 if(kind==='pending'){
  const draft={...common,amount:'1200.125',basis:'pending_subscribe_requested_amount'},comparison={basis:draft.basis,algorithm:'fund-pending-subscribe-source-v1',cutoff_ms:cutoff,known_ms:now,knowledge_end:'4',pending_order_ids:['7'.repeat(32)],input_fingerprint:hash,comparison:{status:'difference',derived:'1250.125',stated:'1200.125',difference:'50'}};
  const frozen={id,owner,draft,reviewed_ms,boundary:{...boundary},facts_fingerprint,profile_fingerprint,comparison};
  return {receipt:{id,source:'fund-pending-subscribe-reviewed-source-v1',recorded_ms:'1767657600001',frozen},current:structuredClone(comparison),current_agreement:{status:'consistent',account:sourceAccount,currency:'CNY',basis:draft.basis,cutoff_ms:cutoff,known_ms:now,source_count:1,missing_amount_count:0,amount_count:1,amounts:[{amount:'1200.125',source_count:1,profile_id:sourceProfile,receipt_id:id,original_id:common.original_id,original_sha256:hash}],omitted_amount_count:0,input_fingerprint:hash}};
 }
 if(kind==='redemption'){
  const draft={...common,statement_id:'8'.repeat(32),shares:'12.125',basis:'pending_redeem_requested_shares',unit:'fund_shares'},comparison={algorithm:'fund-pending-redeem-shares-source-v1',basis:draft.basis,unit:draft.unit,catalog:'9'.repeat(32),fund:'a'.repeat(32),currency:'CNY',cutoff_ms:cutoff,known_ms:now,knowledge_end:'4',pending_order_ids:['7'.repeat(32)],input_fingerprint:hash,comparison:{status:'difference',derived:'13.125',stated:'12.125',difference:'1'}};
  const frozen={id,owner,draft,reviewed_ms,boundary:{...boundary},facts_fingerprint,profile_fingerprint,statement_fingerprint:hash,comparison};
  return {receipt:{id,source:'fund-pending-redeem-reviewed-source-v1',recorded_ms:'1767657600001',frozen},current:structuredClone(comparison)};
 }
 if(kind==='actual'){
  const draft={...common,cash_account:'b'.repeat(32),cash_event_id:'c'.repeat(32),basis:'actual_settled_cash_movement',amount:'98.25'},comparison={basis:draft.basis,algorithm:'fund-actual-settlement-source-v1',currency:'CNY',cash_event_id:draft.cash_event_id,cutoff_ms:cutoff,known_ms:now,knowledge_end:'1',settlement_ids:['d'.repeat(32)],amounts:[{confirmed_amount:'100',actual_amount:'98.25',cash_amount:'98.25',fee_amount:'1.75',difference_from_confirmation:'-1.75',unexplained_difference:'0',settlement_ms:cutoff,confirmation_ms:'1767484800000'}],input_fingerprint:hash,comparison:{status:'matched',derived:'98.25'}};
  const frozen={id,owner,draft,reviewed_ms,boundary:{orders:{...boundary},settlements:'1',cash_records:'1',aliases:'0'},profile_fingerprint,facts_fingerprint,comparison};
  return {receipt:{id,source:'fund-actual-settlement-reviewed-source-v1',recorded_ms:'1767657600001',frozen},current:structuredClone(comparison)};
 }
 throw Error('Unknown local source example');
}
