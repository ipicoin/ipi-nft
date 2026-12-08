#![cfg(feature = "lookup-preview")]

use cosmwasm_std::{
    from_json,
    testing::{mock_dependencies, mock_env, MockApi},
    Addr, Binary, Deps, HexBinary, MessageInfo,
};
use ipi_nft::{
    contract::{execute, instantiate, query},
    lookup::PREVIEW_VERSION,
    msg::QueryMsg,
    state::CHIP_TOKENS,
};
use serde_json::{json, Value};

#[test]
fn lookup_reports_absent_active_and_burned_by_both_locators() {
    let vector: Value =
        serde_json::from_str(include_str!("../../../protocol/vectors.json")).unwrap();
    let binding = &vector["binding"];
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let bytes = |name| Binary::from(HexBinary::from_hex(&text(&vector[name])).unwrap());
    let chip_key = bytes("publicKey");
    let mut deps = mock_dependencies();
    deps.api = MockApi::default().with_prefix("ipi");
    let mut env = mock_env();
    env.block.height = text(&vector["lifecycle"]["height"]).parse().unwrap();
    env.block.chain_id = text(&binding["chainId"]);
    env.contract.address = Addr::unchecked(text(&binding["collection"]));
    let issuer = MessageInfo {
        sender: Addr::unchecked(text(&vector["issuer"])),
        funds: vec![],
    };
    let owner = MessageInfo {
        sender: Addr::unchecked(text(&vector["owner"])),
        funds: vec![],
    };
    let typed = |msg: Value| from_json::<QueryMsg>(msg.to_string()).unwrap();
    instantiate(
        deps.as_mut(),
        env.clone(),
        issuer.clone(),
        from_json(
            json!({
                "name": "IPI Objects",
                "symbol": "IPINFT",
                "minter": vector["issuer"],
                "expected_chain_id": binding["chainId"]
            })
            .to_string(),
        )
        .unwrap(),
    )
    .unwrap();

    let by_id = json!({"lookup_issuance": {"token_id": binding["tokenId"]}});
    let by_chip = json!({"lookup_token_by_chip": {"chip_public_key": chip_key}});
    let issuance = json!({"issuance": {"token_id": binding["tokenId"]}});
    let read = |deps: Deps<'_>, msg| -> Value {
        from_json(query(deps, env.clone(), typed(msg)).unwrap()).unwrap()
    };
    for lookup in [&by_id, &by_chip] {
        assert_eq!(
            read(deps.as_ref(), lookup.clone()),
            json!({"status": "absent"})
        );
    }
    let protocol = read(deps.as_ref(), json!({"protocol": {}}));
    assert_eq!(protocol["version"], PREVIEW_VERSION);
    assert_eq!(protocol["proof_protocol"], vector["protocol"]);

    execute(
        deps.as_mut(),
        env.clone(),
        issuer.clone(),
        from_json(
            json!({"mint": {
                "token_id": binding["tokenId"], "token_uri": binding["tokenUri"],
                "owner": vector["owner"], "metadata_sha256": binding["metadataSha256"],
                "chip_public_key": chip_key, "chip_proof": bytes("signatureCompact")
            }})
            .to_string(),
        )
        .unwrap(),
    )
    .unwrap();
    let active = json!({"status": "active", "issuance": read(deps.as_ref(), issuance.clone())});
    for lookup in [&by_id, &by_chip] {
        assert_eq!(read(deps.as_ref(), lookup.clone()), active);
    }

    for (signer, message) in [
        (
            owner,
            json!({"transfer_nft": {
                "token_id": binding["tokenId"], "recipient": vector["issuer"],
                "authorization": vector["lifecycle"]["transfer"]
            }}),
        ),
        (
            issuer,
            json!({"burn": {
                "token_id": binding["tokenId"], "authorization": vector["lifecycle"]["burn"]
            }}),
        ),
    ] {
        execute(
            deps.as_mut(),
            env.clone(),
            signer,
            from_json(message.to_string()).unwrap(),
        )
        .unwrap();
    }

    let burned = json!({"status": "burned", "issuance": read(deps.as_ref(), issuance)});
    assert_eq!(burned["issuance"]["action_sequence"], "2");
    assert_eq!(burned["issuance"]["burned"], true);
    for lookup in [&by_id, &by_chip] {
        assert_eq!(read(deps.as_ref(), lookup.clone()), burned);
    }

    let mut invalid_key = vec![0xff; 33];
    invalid_key[0] = 2;
    for invalid in [
        json!({"lookup_issuance": {"token_id": "invalid token"}}),
        json!({"lookup_token_by_chip": {"chip_public_key": Binary::default()}}),
        json!({"lookup_token_by_chip": {"chip_public_key": Binary::from(invalid_key)}}),
    ] {
        assert!(query(deps.as_ref(), env.clone(), typed(invalid)).is_err());
    }
    CHIP_TOKENS
        .save(
            deps.as_mut().storage,
            chip_key.as_slice(),
            &"missing-token".into(),
        )
        .unwrap();
    assert!(query(deps.as_ref(), env, typed(by_chip)).is_err());
}
