use nanfeng_core::broker_pdf::{inspect, Classification};

#[path="../test-support/broker_pdf_fixture.rs"]mod pdf_fixture;
use pdf_fixture::{fixture,fixture_with_label};

#[test]
fn actual_pdf_bytes_recognize_month_but_never_authenticate_origin_or_financial_truth(){
 let raw=fixture("U1234567","September 1, 2026 - September 30, 2026","v1");
 let inspection=inspect(&raw,"U1234567","2026-09").unwrap();
 assert_eq!(inspection.recognized_account.as_deref(),Some("U1234567"));
 assert_eq!(inspection.recognized_period.as_deref(),Some("2026-09"));
 assert_eq!(inspection.classification,Classification::Matched);
 assert!(!inspection.authenticity_verified);
 assert_eq!(inspection.sha256,nanfeng_core::research::bytes_hash(&raw));
 let wrong=inspect(&raw,"U9999999","2026-09").unwrap();assert_eq!(wrong.classification,Classification::AccountMismatch);
 let wrong=inspect(&raw,"U1234567","2026-08").unwrap();assert_eq!(wrong.classification,Classification::PeriodMismatch);
 let unknown=fixture("UNCERTAIN","unknown","quarantine");let result=inspect(&unknown,"U1234567","2026-09").unwrap();assert_eq!(result.classification,Classification::Unrecognized);
 assert!(result.recognized_account.is_none());assert!(result.recognized_period.is_none());
 assert!(inspect(b"not a PDF","U1234567","2026-09").is_err());
 let suffix=fixture("U1234567X","September 1, 2026 - September 30, 2026","suffix");assert!(inspect(&suffix,"U1234567","2026-09").unwrap().recognized_account.is_none());
 let sub=fixture_with_label("SubAccount:","U1234567","September 1, 2026 - September 30, 2026","subaccount");assert!(inspect(&sub,"U1234567","2026-09").unwrap().recognized_account.is_none());
 let body=fixture("U1234567","unknown","Body September 1, 2026 - September 30, 2026");assert!(inspect(&body,"U1234567","2026-09").unwrap().recognized_period.is_none());
}
