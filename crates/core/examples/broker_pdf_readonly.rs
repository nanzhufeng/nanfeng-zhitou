//! Independent local read-only inspection. No identity store or financial writes.
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return Err("usage: broker_pdf_readonly INPUT.pdf PERIOD PRIVATE_OUTPUT.json".into());
    }
    let raw = fs::read(&args[1])?;
    // Deliberately unbound: this CLI must never assert the user's real account.
    let result = nanfeng_core::broker_pdf::inspect(&raw, "UNBOUND_LOCAL", &args[2])?;
    fs::write(&args[3], serde_json::to_vec_pretty(&result)?)?;
    println!("pages={} classification={:?} authenticated={}", result.page_count, result.classification, result.authenticity_verified);
    Ok(())
}
