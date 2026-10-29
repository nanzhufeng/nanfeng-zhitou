//! Explicit human UTC offset for a source-local Flex cash timestamp; no UTC default.
pub fn utc_ms(text:&str,offset_minutes:i32)->Result<i64,String>{
 if !(-840..=840).contains(&offset_minutes){return Err("BROKER_ECONOMIC_TIME_INVALID".into())}
 let parts:Vec<_>=text.split(';').collect();if parts.len()!=2||parts[0].len()!=8||parts[1].len()!=6||!parts[0].bytes().chain(parts[1].bytes()).all(|b|b.is_ascii_digit()){return Err("BROKER_ECONOMIC_TIME_INVALID".into())}
 let civil=format!("{}-{}-{}T{}:{}:{}",&parts[0][..4],&parts[0][4..6],&parts[0][6..],&parts[1][..2],&parts[1][2..4],&parts[1][4..]);
 let parsed:civil::DateTime=civil.parse().map_err(|_|"BROKER_ECONOMIC_TIME_INVALID")?;
 let zone=jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(offset_minutes*60).map_err(|_|"BROKER_ECONOMIC_TIME_INVALID")?);
 Ok(parsed.to_zoned(zone).map_err(|_|"BROKER_ECONOMIC_TIME_INVALID")?.timestamp().as_millisecond())
}
use jiff::civil;
