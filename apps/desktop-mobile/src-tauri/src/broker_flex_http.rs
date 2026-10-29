//! Bounded single-month provider transport with an independent durable journal.
//! No IPC or formal Ledger confirmation; archive writes belong to the caller journal.
//! Token travels only to the fixed HTTPS origin; errors never include URLs/bodies.
use nanfeng_core::broker_flex_month::{self,FlexReply,MonthEnvelope};
use nanfeng_storage::broker_credentials::{BrokerCredentialRef,BrokerSecretStore};
use zeroize::Zeroizing;
use std::{io::Read,time::{Duration,Instant},sync::{Mutex,OnceLock},collections::{BTreeMap,VecDeque}};
pub(crate) const BASE:&str="https://ndcdyn.interactivebrokers.com/AccountManagement/FlexWebService";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Failure { Configuration, Credential, CredentialEcho, CancelledOrStale, TimeoutUnknown, NetworkUnknown, RateLimited, Authentication, IpRestricted, InvalidQuery, InvalidReference, InvalidCursor, Unavailable, InvalidResponse, RedirectRefused, TooLarge, JournalUnknown, SendOutcomeUnknown, AlreadyArchived }
pub(crate) struct Credentials {pub reference:BrokerCredentialRef,pub secret:Zeroizing<String>}
impl Credentials {pub fn from_broker_store(store:&impl BrokerSecretStore,reference:BrokerCredentialRef)->Result<Self,Failure>{let secret=store.get(&reference).map_err(|_|Failure::Credential)?.into_zeroizing();Ok(Self{reference,secret})}}
pub(crate) enum Request<'a>{Send{query:&'a str,from:&'a str,to:&'a str},Get{reference:&'a str}}
pub(crate) struct Response{pub status:u16,pub body:Zeroizing<Vec<u8>>}
pub(crate) trait Transport {fn get(&mut self,request:Request<'_>,credential:&Credentials,remaining:Duration)->Result<Response,Failure>;}
pub(crate) trait Clock {fn elapsed(&self)->Duration;fn wait(&mut self,duration:Duration);fn utc_month(&self)->String;}
/// Downloaded report is retained even when quarantined. Only Ok(inspection) may
/// proceed to the independent parser/candidate gate; neither result writes a ledger.
pub(crate) struct RawMonth{pub inspection:Result<MonthEnvelope,broker_flex_month::Error>,pub raw:Zeroizing<Vec<u8>>,pub sha256:String}
pub(crate) struct DatabaseJournal<'a>{pub db:&'a mut nanfeng_storage::vault::EncryptedDatabase,pub owner:String,pub id:String}
/// Runtime implementations take a short authority/lease/source lock per callback,
/// then release it. Neither the transport nor its waits borrow a Runtime session.
pub(crate) trait MonthJournal {
 fn load(&mut self)->Result<nanfeng_storage::broker_months::Job,Failure>;
 fn start_send(&mut self)->Result<(),Failure>;
 fn save_reference(&mut self,reference:&str)->Result<(),Failure>;
 fn archive(&mut self,raw:&[u8])->Result<(),Failure>;
 fn unknown(&mut self)->Result<(),Failure>;
 fn failed(&mut self,failure:nanfeng_storage::broker_months::KnownFailure)->Result<(),Failure>;
}
impl MonthJournal for DatabaseJournal<'_>{
 fn load(&mut self)->Result<nanfeng_storage::broker_months::Job,Failure>{nanfeng_storage::broker_months::load(self.db,&self.owner,&self.id).map_err(|_|Failure::JournalUnknown)?.ok_or(Failure::JournalUnknown)}
 fn start_send(&mut self)->Result<(),Failure>{nanfeng_storage::broker_months::start_send(self.db,&self.owner,&self.id).map(|_|()).map_err(|_|Failure::JournalUnknown)}
 fn save_reference(&mut self,reference:&str)->Result<(),Failure>{nanfeng_storage::broker_months::save_reference(self.db,&self.owner,&self.id,reference).map(|_|()).map_err(|_|Failure::JournalUnknown)}
 fn archive(&mut self,raw:&[u8])->Result<(),Failure>{nanfeng_storage::broker_months::archive_download(self.db,&self.owner,&self.id,raw,chrono::Utc::now().timestamp_millis()).map(|_|()).map_err(|_|Failure::JournalUnknown)}
 fn unknown(&mut self)->Result<(),Failure>{let job=self.load()?;if matches!(job.state,nanfeng_storage::broker_months::State::Requesting|nanfeng_storage::broker_months::State::Generating){nanfeng_storage::broker_months::mark_unknown(self.db,&self.owner,&self.id).map_err(|_|Failure::JournalUnknown)?;}Ok(())}
 fn failed(&mut self,failure:nanfeng_storage::broker_months::KnownFailure)->Result<(),Failure>{nanfeng_storage::broker_months::fail_known(self.db,&self.owner,&self.id,failure).map(|_|()).map_err(|_|Failure::JournalUnknown)}
}
pub(crate) fn single_month_journal(transport:&mut impl Transport,clock:&mut impl Clock,credentials:Credentials,
 query:&str,month:&str,account:&str,mut current:impl FnMut()->bool,journal:&mut impl MonthJournal)->Result<RawMonth,Failure>{
 let result=single_month_impl(transport,clock,credentials,query,month,account,&mut current,Some(journal));
 if matches!(result,Err(Failure::NetworkUnknown|Failure::TimeoutUnknown|Failure::JournalUnknown))&&current(){journal.unknown()?;}
 if let Err(failure)=&result {use nanfeng_storage::broker_months::KnownFailure as K;let known=match failure{Failure::Authentication=>Some(K::Authentication),Failure::IpRestricted=>Some(K::IpRestricted),Failure::InvalidQuery=>Some(K::InvalidQuery),Failure::InvalidReference=>Some(K::InvalidReference),Failure::RateLimited=>Some(K::RateLimited),Failure::Unavailable=>Some(K::Unavailable),Failure::InvalidResponse=>Some(K::InvalidResponse),Failure::RedirectRefused=>Some(K::RedirectRefused),Failure::TooLarge=>Some(K::TooLarge),Failure::CredentialEcho=>Some(K::CredentialEcho),_=>None};if let Some(known)=known{if current(){journal.failed(known)?;}}}
 result
}
/// Guard must recheck owner, source, access lease, credential revision and cancellation
/// under the original caller's short lock before and after each I/O. Nothing writes here.
pub(crate) fn single_month(transport:&mut impl Transport,clock:&mut impl Clock,credentials:Credentials,
 query:&str,month:&str,account:&str,mut current:impl FnMut()->bool)->Result<RawMonth,Failure>{
 single_month_impl(transport,clock,credentials,query,month,account,&mut current,None)
}
fn single_month_impl(transport:&mut impl Transport,clock:&mut impl Clock,credentials:Credentials,
 query:&str,month:&str,account:&str,current:&mut dyn FnMut()->bool,mut journal:Option<&mut dyn MonthJournal>)->Result<RawMonth,Failure>{
 if !nanfeng_core::identity::valid_id(&credentials.reference.owner)||!nanfeng_core::identity::valid_id(&credentials.reference.id)||credentials.reference.version==0
  ||!nanfeng_storage::provider_credentials::valid_secret(&credentials.secret){return Err(Failure::Credential)}
 if query.is_empty()||query.len()>64||!query.bytes().all(|b|b.is_ascii_digit()){return Err(Failure::Configuration)}
 let (from,to)=broker_flex_month::month_dates(month).map_err(|_|Failure::Configuration)?;
 let current_month=clock.utc_month();broker_flex_month::month_dates(&current_month).map_err(|_|Failure::Configuration)?;
 if month>=current_month.as_str(){return Err(Failure::Configuration)}
 if account.is_empty()||account.len()>128||!account.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'){return Err(Failure::Configuration)}
 let limit=Duration::from_secs(90);
 if clock.elapsed()>=limit{return Err(Failure::TimeoutUnknown)}
 if !current(){return Err(Failure::CancelledOrStale)}
 let recovered=if let Some(j)=journal.as_deref_mut(){let job=j.load()?;
  if job.request.credential!=credentials.reference||job.request.query_id!=query||job.request.period!=month||job.request.account!=account{return Err(Failure::Configuration)}
  use nanfeng_storage::broker_months::State;
  match job.state{State::Prepared=>None,State::Generating|State::GetUnknown=>Some(job.reference.ok_or(Failure::JournalUnknown)?),State::Requesting|State::RequestUnknown=>return Err(Failure::SendOutcomeUnknown),State::Downloaded|State::Quarantined=>return Err(Failure::AlreadyArchived),State::Cancelled|State::Failed=>return Err(Failure::CancelledOrStale)}
 }else{None};
 let reference=if let Some(reference)=recovered{reference}else{
  if let Some(j)=journal.as_deref_mut(){j.start_send()?;}
  if !current(){return Err(Failure::CancelledOrStale)}
  let generated=transport.get(Request::Send{query,from:&from,to:&to},&credentials,limit.saturating_sub(clock.elapsed()))?;
  if !current(){return Err(Failure::CancelledOrStale)}http_status(generated.status)?;
  let reference=match broker_flex_month::flex_reply(&generated.body).map_err(|_|Failure::InvalidResponse)?{FlexReply::Reference(r)=>r,FlexReply::Failure(c)=>return Err(service_failure(c))};
  if let Some(j)=journal.as_deref_mut(){j.save_reference(&reference)?;}reference
 };
 for delay in [2,5,10,20,40]{
  if !current(){return Err(Failure::CancelledOrStale)}
  let pause=Duration::from_secs(delay);if clock.elapsed().saturating_add(pause)>=limit{return Err(Failure::TimeoutUnknown)}clock.wait(pause);
  if !current(){return Err(Failure::CancelledOrStale)}
  let response=transport.get(Request::Get{reference:&reference},&credentials,limit.saturating_sub(clock.elapsed()))?;
  if !current(){return Err(Failure::CancelledOrStale)}http_status(response.status)?;
  // A credential echoed into a purported report cannot enter any raw archive/backup.
  if response.body.windows(credentials.secret.len()).any(|w|w==credentials.secret.as_bytes()){return Err(Failure::CredentialEcho)}
  if let Ok(reply)=broker_flex_month::flex_reply(&response.body){match reply{FlexReply::Failure(c) if [1001,1004,1005,1006,1007,1008,1009,1019,1021].contains(&c)=>continue,FlexReply::Failure(c)=>return Err(service_failure(c)),_=>return Err(Failure::InvalidResponse)}}
  // Do not archive malformed protocol error documents that could echo a Token.
  if response.body.windows(b"<FlexStatementResponse".len()).any(|w|w==b"<FlexStatementResponse"){return Err(Failure::InvalidResponse)}
  let inspection=broker_flex_month::inspect(&response.body,month,account);
  use sha2::{Digest,Sha256};let sha256=format!("{:x}",Sha256::digest(response.body.as_slice()));
  if !current(){return Err(Failure::CancelledOrStale)}
  if let Some(j)=journal.as_deref_mut(){j.archive(&response.body)?;}
  if !current(){return Err(Failure::CancelledOrStale)}return Ok(RawMonth{inspection,raw:response.body,sha256})
 }
 Err(Failure::TimeoutUnknown)
}
fn service_failure(code:u16)->Failure{match code{1011|1012|1015=>Failure::Authentication,1013=>Failure::IpRestricted,1010|1014|1016|1020=>Failure::InvalidQuery,1017=>Failure::InvalidReference,1018=>Failure::RateLimited,_=>Failure::Unavailable}}
fn http_status(status:u16)->Result<(),Failure>{match status{200=>Ok(()),300..=399=>Err(Failure::RedirectRefused),401|403=>Err(Failure::Authentication),429=>Err(Failure::RateLimited),_=>Err(Failure::Unavailable)}}
pub(crate) struct SystemClock(Instant);
impl SystemClock{pub fn new()->Self{Self(Instant::now())}}
impl Clock for SystemClock{fn elapsed(&self)->Duration{self.0.elapsed()}fn wait(&mut self,d:Duration){std::thread::sleep(d)}fn utc_month(&self)->String{chrono::Utc::now().format("%Y-%m").to_string()}}
#[cfg(target_os="windows")]
pub(crate) struct OfficialHttp{client:reqwest::blocking::Client}
#[cfg(target_os="windows")]
impl OfficialHttp{pub fn new()->Result<Self,Failure>{let client=reqwest::blocking::Client::builder().https_only(true).connection_verbose(false).retry(reqwest::retry::never()).redirect(reqwest::redirect::Policy::none()).user_agent(concat!("NanfengZhitou/",env!("CARGO_PKG_VERSION"))).connect_timeout(Duration::from_secs(10)).build().map_err(|_|Failure::NetworkUnknown)?;Ok(Self{client})}}
#[derive(Default)]pub(crate) struct Pacer{per_token:BTreeMap<[u8;32],VecDeque<Instant>>}
impl Pacer{
 pub fn allow(&mut self,token:&str,now:Instant)->Result<(),Failure>{
  use sha2::{Digest,Sha256};let tag:[u8;32]=Sha256::digest(token.as_bytes()).into();
  self.per_token.retain(|_,history|history.back().is_some_and(|t|now.duration_since(*t)<Duration::from_secs(60)));
  if !self.per_token.contains_key(&tag)&&self.per_token.len()>=128{return Err(Failure::RateLimited)}
  let history=self.per_token.entry(tag).or_default();while history.front().is_some_and(|t|now.duration_since(*t)>=Duration::from_secs(60)){history.pop_front();}
  if history.len()>=10||history.back().is_some_and(|t|now.duration_since(*t)<Duration::from_secs(1)){return Err(Failure::RateLimited)}history.push_back(now);Ok(())
 }
}
#[cfg(target_os="windows")]
impl Transport for OfficialHttp{
 fn get(&mut self,request:Request<'_>,credential:&Credentials,remaining:Duration)->Result<Response,Failure>{
  if remaining.is_zero(){return Err(Failure::TimeoutUnknown)}
  // Same actual Token shares pacing across references. Tags stay in process memory,
  // expire after 60s and are never returned, logged, serialized or persisted.
  static PACING:OnceLock<Mutex<Pacer>>=OnceLock::new();
  PACING.get_or_init(Default::default).lock().map_err(|_|Failure::Unavailable)?.allow(&credential.secret,Instant::now())?;
  let url=match request{Request::Send{..}=>format!("{BASE}/SendRequest"),Request::Get{..}=>format!("{BASE}/GetStatement")};
  let mut params=vec![("t",credential.secret.as_str()),("v","3")];match request{Request::Send{query,from,to}=>params.extend([("q",query),("fd",from),("td",to)]),Request::Get{reference}=>params.push(("q",reference))};
  let mut url=reqwest::Url::parse(&url).map_err(|_|Failure::Configuration)?;url.query_pairs_mut().extend_pairs(params);
  let response=self.client.get(url).timeout(remaining.min(Duration::from_secs(30))).send().map_err(|error|if error.is_timeout(){Failure::TimeoutUnknown}else{Failure::NetworkUnknown})?;
  let status=response.status().as_u16();http_status(status)?;let mut raw=Zeroizing::new(Vec::new());response.take(2*1024*1024+1).read_to_end(&mut raw).map_err(|_|Failure::NetworkUnknown)?;
  if raw.len()>2*1024*1024{return Err(Failure::TooLarge)}Ok(Response{status,body:raw})
 }
}
#[cfg(test)]
#[path="broker_flex_http_tests.rs"]mod tests;
