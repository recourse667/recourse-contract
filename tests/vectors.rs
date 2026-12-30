//! Encoding vectors shared with `recourse-middleware` (`test/vectors.json` there is a copy of
//! `tests/fixtures/vectors.json`). They pin the XDR of the stored escrow value and of its
//! storage key, which off-chain readers decode directly from `getLedgerEntries`.
use recourse_contract::{DataKey, Escrow, Status};
use soroban_sdk::{xdr::ToXdr, Address, Bytes, BytesN, Env, String};

const VECTORS: &str = include_str!("fixtures/vectors.json");

const PAYER: &str = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";
const SELLER: &str = "GBRPYHIL2CI3FNQ4BXLFMNDLFJUNPU2HY3ZMFSHONUCEOASW7QC7OX2H";
const ASSET: &str = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";

fn hex(bytes: Bytes) -> std::string::String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn address(env: &Env, strkey: &str) -> Address {
    Address::from_string(&String::from_str(env, strkey))
}

#[test]
fn escrow_value_and_key_encodings_match_the_shared_vectors() {
    let env = Env::default();
    let request_id = BytesN::from_array(&env, &[7; 32]);
    let mut encoded = std::vec::Vec::new();
    for (name, status) in [
        ("funded", Status::Funded),
        ("released", Status::Released),
        ("refunded", Status::Refunded),
    ] {
        let escrow = Escrow {
            request_id: request_id.clone(),
            payer: address(&env, PAYER),
            seller: address(&env, SELLER),
            asset: address(&env, ASSET),
            amount: 5_000_000,
            deadline: 1_800_000_000,
            status,
        };
        encoded.push(format!("  \"{name}\": \"{}\"", hex(escrow.to_xdr(&env))));
    }
    encoded.push(format!(
        "  \"key\": \"{}\"",
        hex(DataKey::Escrow(request_id).to_xdr(&env))
    ));
    let expected = format!("{{\n{}\n}}\n", encoded.join(",\n"));
    if std::env::var("UPDATE_VECTORS").ok().as_deref() == Some("1") {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/vectors.json");
        std::fs::write(&path, &expected).expect("write vectors.json");
        eprintln!("updated {}", path.display());
        return;
    }
    assert_eq!(
        VECTORS.replace("\r\n", "\n"),
        expected,
        "tests/fixtures/vectors.json is out of date; run UPDATE_VECTORS=1 cargo test --test vectors"
    );
}
