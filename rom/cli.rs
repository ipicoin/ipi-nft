use rom::{Action, Builder, Input, Resource};
use std::collections::BTreeMap;

#[derive(Clone, Resource)]
#[resource(name = "nft-commands")]
struct Command {
    options: Vec<String>,
    fields: BTreeMap<String, String>,
    error: Option<String>,
}

const PLAN: Action<Command, String> = Action::new("plan", |plan, command| {
    let names = match command.as_str() {
        "metadata" => "image name description out",
        "collection-message" => "name symbol issuer chain-id out",
        "mint-request" => "rom-db binding issuer owner out",
        "mint-message" | "action-message" => "rom-db request public-key signature format out",
        "action-request" => "rom-db intent out",
        "pokedex-deployment" => "chain-id rest collection code-id issuer out",
        "verify-deployment" => "deployment",
        "token" => "deployment token-id",
        "verify-metadata" => "metadata sha256",
        "transaction" => "rom-db rest chain-id tx-hash",
        _ => {
            plan.error = Some(format!("Unknown command: {command}"));
            return Ok(vec![]);
        }
    };
    plan.options = names.split_whitespace().map(String::from).collect();
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Artwork {
    mime: String,
    token_uri: String,
    metadata: String,
    image_uri: String,
    image: String,
}

const METADATA: Action<Command, Artwork> = Action::new("metadata", |plan, item| {
    let extension = match item.mime.as_str() {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        _ => return Err(rom::Error::Denied),
    };
    if !crate::sha256_hex(&item.metadata) || !crate::sha256_hex(&item.image) {
        return Err(rom::Error::Denied);
    }
    plan.fields = BTreeMap::from([
        ("extension".into(), extension.into()),
        ("tokenUri".into(), item.token_uri),
        ("metadataSha256".into(), item.metadata),
        ("imageUri".into(), item.image_uri),
        ("imageSha256".into(), item.image),
    ]);
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Collection {
    name: String,
    symbol: String,
    issuer: String,
    chain: String,
}

const COLLECTION: Action<Command, Collection> = Action::new("collection", |plan, item| {
    plan.fields = BTreeMap::from([
        ("name".into(), item.name),
        ("symbol".into(), item.symbol),
        ("minter".into(), item.issuer),
        ("expected_chain_id".into(), item.chain),
    ]);
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Proof {
    mint: bool,
    expected: String,
    actual: String,
    format: String,
    length: u64,
}

const PROOF: Action<Command, Proof> = Action::new("proof", |plan, p| {
    if !crate::sha256_hex(&p.expected) || p.expected != p.actual {
        plan.error = Some(
            if p.mint {
                "Issuance request was altered"
            } else {
                "Action request was altered"
            }
            .into(),
        );
    } else if !matches!(p.format.as_str(), "compact" | "der") {
        plan.error = Some("Signature format must be der or compact".into());
    } else if !(16..=144).contains(&p.length) || !p.length.is_multiple_of(2) {
        plan.error = Some("Invalid signature length".into());
    } else {
        plan.fields.insert("format".into(), p.format);
    }
    Ok(vec![])
});

#[derive(Clone, Input)]
struct Chain {
    chain: String,
    network: Option<String>,
    ntag: bool,
}

const CHAIN: Action<Command, Chain> = Action::new("chain", |plan, c| {
    if c.ntag && !super::reader::ntag_chain(&c.chain) {
        plan.error = Some("Pokédex NTAG requires a chain ID of 1–50 ASCII letters, digits, dots, underscores or hyphens".into());
    } else if !c.ntag && c.network.as_ref() != Some(&c.chain) {
        plan.error = Some("Node chain ID mismatch".into());
    }
    Ok(vec![])
});

pub fn register(builder: Builder) -> Builder {
    builder.resource(
        crate::resource::<Command>()
            .action(PLAN)
            .action(METADATA)
            .action(COLLECTION)
            .action(PROOF)
            .action(CHAIN),
    )
}
