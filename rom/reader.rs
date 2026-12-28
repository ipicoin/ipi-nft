//! Evidence from the trusted REST transport. No challenge or signature crosses this boundary.
use rom::{Action, Builder, Input, Resource};

#[derive(Clone, Resource)]
#[resource(name = "nft-readers")]
struct Reader {
    error: Option<String>,
}

#[derive(Clone, Input)]
struct Deployment {
    chain: String,
    collection: String,
    code: String,
    contract: String,
    version: String,
    protocol: String,
    network: Option<String>,
    address: Option<String>,
    code_id: String,
    admin: Option<String>,
    name: Option<String>,
    release: Option<String>,
    chain_id: Option<String>,
    proof: Option<String>,
}

const DEPLOYMENT: Action<Reader, Deployment> = Action::new("deployment", |r, d| {
    r.error = if d.network.as_ref() != Some(&d.chain) {
        Some("Node chain ID mismatch")
    } else if d.address.as_ref() != Some(&d.collection) || d.code_id != d.code {
        Some("Collection/code ID mismatch")
    } else if d.admin.is_some_and(|s| !s.is_empty()) {
        Some("Collection must have no upgrade administrator")
    } else if d.name.as_ref() != Some(&d.contract)
        || d.release.as_ref() != Some(&d.version)
        || d.chain_id.as_ref() != Some(&d.chain)
        || d.proof.as_ref() != Some(&d.protocol)
    {
        Some("Unsupported NFT contract/protocol")
    } else {
        None
    }
    .map(String::from);
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Code {
    code: String,
    code_id: String,
    wasm: String,
    checksum: String,
    digest: Option<String>,
}

const CODE: Action<Reader, Code> = Action::new("code", |r, c| {
    r.error = if c.code_id != c.code || !crate::sha256_hex(&c.wasm) || c.checksum != c.wasm {
        Some("Wasm checksum mismatch".into())
    } else if c.digest.as_ref() != Some(&c.wasm) {
        Some("Downloaded Wasm checksum mismatch".into())
    } else {
        None
    };
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Minter {
    expected: String,
    actual: String,
}

const MINTER: Action<Reader, Minter> = Action::new("minter", |r, m| {
    r.error = (m.expected != m.actual)
        .then(|| "Collection minter does not match the expected issuer".into());
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Exchange {
    burned: bool,
    identity: String,
    prior: Option<String>,
}

const EXCHANGE: Action<Reader, Exchange> = Action::new("exchange", |r, e| {
    r.error = match e.prior {
        Some(prior) if e.burned || e.identity != prior => {
            Some("NFT changed during authentication".into())
        }
        None if e.burned => Some("NFT was burned".into()),
        _ => None,
    };
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Receipt {
    expected: String,
    hash: Option<String>,
    height: Option<String>,
    code: String,
    mint: bool,
}

const TRANSACTION: Action<Reader, Receipt> = Action::new("transaction", |r, tx| {
    let matches = tx
        .hash
        .is_some_and(|h| h.eq_ignore_ascii_case(&tx.expected));
    let included = tx
        .height
        .is_some_and(|s| s.parse::<u64>().is_ok_and(|n| n > 0 && n.to_string() == s));
    r.error = match (tx.mint, matches, included, tx.code.as_str()) {
        (_, true, true, "0") => None,
        (true, false, _, _) => Some("IPI returned a different transaction".into()),
        (true, _, false, "0") => Some("IPI did not return a valid mint transaction height".into()),
        (true, ..) => Some("The mint transaction failed on IPI".into()),
        (false, true, true, code) => Some(format!("Transaction failed with code {code}")),
        _ => Some("Transaction is not confirmed".into()),
    };
    Ok(vec![])
});

pub(super) fn ntag_chain(chain: &str) -> bool {
    (1..=50).contains(&chain.len())
        && chain
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || b"._-".contains(&v))
}

#[derive(Clone, Input)]
struct Manifest {
    chain: String,
    wasm: String,
    fields: std::collections::BTreeMap<String, String>,
}

const MANIFEST: Action<Reader, Manifest> = Action::new("manifest", |r, m| {
    let profile: serde_json::Value =
        serde_json::from_str(include_str!("../protocol/ntag-x-dna-v2.json"))
            .map_err(|_| rom::Error::Denied)?;
    let fields = profile.as_object().ok_or(rom::Error::Denied)?;
    let versioned = m.fields.contains_key("profile") || m.fields.contains_key("schemaVersion");
    if !ntag_chain(&m.chain) || profile["wasmSha256"] != m.wasm {
        r.error = Some("Expected the NTAG P-256 v2 Wasm hash and a valid IPI chain ID".into());
    } else if fields.iter().any(|(key, value)| {
        key != "wasmSha256"
            && (versioned || m.fields.contains_key(key))
            && m.fields.get(key) != Some(&value.to_string())
    }) {
        r.error = Some("Deployment manifest does not match the supported NTAG v2 profile".into());
    }
    Ok(vec![])
});

pub fn register(builder: Builder) -> Builder {
    builder.resource(
        crate::resource::<Reader>()
            .action(DEPLOYMENT)
            .action(MANIFEST)
            .action(CODE)
            .action(MINTER)
            .action(EXCHANGE)
            .action(TRANSACTION),
    )
}
