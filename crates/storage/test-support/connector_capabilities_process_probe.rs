use nanfeng_core::connector_capabilities::{
    Authorization, CONNECTOR_CAPABILITY_VERSION, ConnectorCapability, ConnectorKind, Field, Format,
    Market, Operation, UpdateFrequency, VerificationStatus,
};
use nanfeng_storage::{
    connector_capabilities::{read, save},
    vault::*,
};

fn capability() -> ConnectorCapability {
    ConnectorCapability {
        version: CONNECTOR_CAPABILITY_VERSION.into(),
        kind: ConnectorKind::EastmoneyFile,
        markets: vec![Market::Cn],
        formats: vec![Format::Csv],
        fields: vec![Field::Position],
        time_coverage: "file_declared".into(),
        update_frequency: UpdateFrequency::OnDemandFile,
        authorization: Authorization::UserSelectedLocalFile,
        allowed_operations: vec![Operation::ImportFile],
        verification_status: VerificationStatus::Declared,
        raw_response_fingerprint: None,
    }
}
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[1]),
        Some(&DatabaseKey::from_bytes([5; 32])),
    )?;
    let id = "00000000000000000000000000000001";
    match mode {
        "before" => db.write(|tx| {
            tx.execute(
                "INSERT INTO connector_capability_facts VALUES(?1,X'7B7D',?2,1)",
                [id, &"0".repeat(64)],
            )?;
            std::process::exit(121)
        })?,
        "after" => {
            save(&mut db, id, &capability(), 1)?;
            std::process::exit(122)
        }
        "read" => println!("{:?}", read(&db, id)?.authorize(Operation::ImportFile)),
        "count" => println!(
            "{}",
            db.read(|cn| {
                cn.query_row("SELECT count(*) FROM connector_capability_facts", [], |r| {
                    r.get::<_, i64>(0)
                })
            })?
        ),
        _ => return Err("mode".into()),
    };
    Ok(())
}
