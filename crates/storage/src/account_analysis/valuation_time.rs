//! Analysis dates are normalized calendar keys; valuations and cash facts are
//! instants. V5 binds their conversion to the frozen account-day offset. Listing
//! session dates/offsets remain owned by the named-IANA market-session resolver.
use crate::financial_summary::Query;
const DAY:i64=86_400_000;
fn offset(query:&Query)->i64{
    if query.valuation_policy.session_at_instant(){i64::from(query.market_offset)*60_000}else{0}
}
pub(super) fn start(query:&Query,date:i64)->i64{date-offset(query)}
pub(super) fn end(query:&Query,date:i64,limit:i64)->i64{(start(query,date)+DAY-1).min(limit)}
pub(super) fn key(query:&Query,instant:i64)->i64{(instant+offset(query)).div_euclid(DAY)*DAY}
