use cosmwasm_std::{testing::MockApi, to_json_binary, Addr, Binary, Empty};
use cw_multi_test::{App, AppBuilder, ContractWrapper, Executor};
use ipi_nft::{
    contract::{execute, instantiate, query},
    error::ContractError,
    msg::{ActionAuthorization, ExecuteMsg, InstantiateMsg},
    proof::{binding_hash, mint_nonce, proof_hash},
    state::Issuance,
};
use p256::ecdsa::{signature::hazmat::PrehashSigner, Signature, SigningKey};
use serde_json::{json, Value};

struct Fixture {
    app: App,
    collection: Addr,
    issuer: Addr,
    owner: Addr,
    other: Addr,
}
impl Fixture {
    fn new() -> Self {
        let mut app = AppBuilder::new()
            .with_api(MockApi::default().with_prefix("ipi"))
            .build(|_, _, _| {});
        app.update_block(|b| b.chain_id = "ipi-testnet-1".into());
        let issuer = app.api().addr_make("issuer");
        let owner = app.api().addr_make("owner");
        let other = app.api().addr_make("other");
        let code = app.store_code(Box::new(ContractWrapper::new(execute, instantiate, query)));
        let collection = app
            .instantiate_contract(
                code,
                issuer.clone(),
                &InstantiateMsg {
                    name: "IPI Objects".into(),
                    symbol: "ITEM".into(),
                    minter: issuer.to_string(),
                    expected_chain_id: "ipi-testnet-1".into(),
                },
                &[],
                "IPI",
                None,
            )
            .unwrap();
        Self {
            app,
            collection,
            issuer,
            owner,
            other,
        }
    }
    fn mint_msg(&self, id: &str, seed: u8) -> ExecuteMsg {
        let key = SigningKey::from_slice(&[seed; 32]).unwrap();
        let hash = binding_hash(
            "ipi-testnet-1",
            self.collection.as_str(),
            id,
            "ipfs://example",
            &[3; 32],
        );
        let signature: Signature = key
            .sign_prehash(&proof_hash(
                &hash,
                &mint_nonce(self.issuer.as_str(), self.owner.as_str()),
            ))
            .unwrap();
        ExecuteMsg::Mint {
            token_id: id.into(),
            owner: self.owner.to_string(),
            token_uri: "ipfs://example".into(),
            metadata_sha256: vec![3; 32].into(),
            chip_public_key: key.verifying_key().to_encoded_point(true).as_bytes().into(),
            chip_proof: signature
                .normalize_s()
                .unwrap_or(signature)
                .to_bytes()
                .to_vec()
                .into(),
        }
    }
    fn authorization(
        &self,
        id: &str,
        action: &str,
        target: &str,
        payload: &[u8],
    ) -> ActionAuthorization {
        self.authorization_at_height(
            id,
            action,
            target,
            payload,
            self.app.block_info().height + 100,
        )
    }
    fn authorization_at_height(
        &self,
        id: &str,
        action: &str,
        target: &str,
        payload: &[u8],
        expiry: u64,
    ) -> ActionAuthorization {
        let record: Issuance =
            serde_json::from_value(self.query(json!({"issuance":{"token_id":id}}))).unwrap();
        let digest = ipi_nft::proof::action_hash(
            record.extension.binding_sha256.as_slice(),
            action,
            &self.owner(id),
            target,
            payload,
            record.action_sequence.u64(),
            expiry,
        );
        let key = SigningKey::from_slice(&[7; 32]).unwrap();
        let sig: Signature = key.sign_prehash(&digest).unwrap();
        ActionAuthorization {
            sequence: record.action_sequence,
            expires_height: expiry.into(),
            signature: sig.normalize_s().unwrap_or(sig).to_bytes().to_vec().into(),
        }
    }
    fn mint(&mut self, id: &str, seed: u8) {
        self.app
            .execute_contract(
                self.issuer.clone(),
                self.collection.clone(),
                &self.mint_msg(id, seed),
                &[],
            )
            .unwrap();
    }
    fn query(&self, msg: Value) -> Value {
        self.app
            .wrap()
            .query_wasm_smart(&self.collection, &msg)
            .unwrap()
    }
    fn owner(&self, id: &str) -> String {
        self.query(json!({"owner_of":{"token_id":id}}))["owner"]
            .as_str()
            .unwrap()
            .into()
    }
}

#[test]
fn mint_exposes_standard_cw721_metadata_and_enumeration() {
    let mut f = Fixture::new();
    f.mint("item-9007199254740993", 7);
    assert_eq!(f.owner("item-9007199254740993"), f.owner.as_str());
    let info = f.query(json!({"nft_info":{"token_id":"item-9007199254740993"}}));
    assert_eq!(info["extension"]["protocol"], "ipi-nft-chip-v2");
    assert_eq!(info["token_uri"], "ipfs://example");
    assert_eq!(f.query(json!({"num_tokens":{}}))["count"], 1);
    assert_eq!(
        f.query(json!({"tokens":{"owner":f.owner}}))["tokens"][0],
        "item-9007199254740993"
    );
    assert_eq!(f.query(json!({"contract_info":{}}))["name"], "IPI Objects");
    assert_eq!(
        f.query(json!({"all_nft_info":{"token_id":"item-9007199254740993"}}))["access"]["owner"],
        f.owner.as_str()
    );
}
#[test]
fn wallet_pages_follow_transfer_and_burn_while_issuance_survives() {
    let mut f = Fixture::new();
    f.mint("item-2", 7);
    f.mint("item-3", 8);
    f.mint("item-10", 9);
    let page = |f: &Fixture, owner: &Addr, after: Option<&str>| {
        f.query(json!({"tokens":{"owner":owner,"start_after":after,"limit":2}}))["tokens"].clone()
    };
    assert_eq!(page(&f, &f.owner, None), json!(["item-10", "item-2"]));
    assert_eq!(page(&f, &f.owner, Some("item-2")), json!(["item-3"]));
    assert_eq!(page(&f, &f.other, None), json!([]));

    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::TransferNft {
                recipient: f.other.to_string(),
                token_id: "item-2".into(),
                authorization: f.authorization("item-2", "transfer", f.other.as_str(), &[]),
            },
            &[],
        )
        .unwrap();
    assert_eq!(page(&f, &f.owner, None), json!(["item-10", "item-3"]));
    assert_eq!(page(&f, &f.other, None), json!(["item-2"]));
    assert_eq!(f.query(json!({"num_tokens":{}}))["count"], 3);

    f.app
        .execute_contract(
            f.other.clone(),
            f.collection.clone(),
            &ExecuteMsg::Burn {
                token_id: "item-2".into(),
                authorization: f.authorization("item-2", "burn", "", &[]),
            },
            &[],
        )
        .unwrap();
    assert_eq!(page(&f, &f.other, None), json!([]));
    assert_eq!(
        f.query(json!({"all_tokens":{}}))["tokens"],
        json!(["item-10", "item-3"])
    );
    assert_eq!(f.query(json!({"num_tokens":{}}))["count"], 2);
    let record = f.query(json!({"issuance":{"token_id":"item-2"}}));
    assert_eq!(record["burned"], true);
    assert_eq!(record["action_sequence"], "2");
    assert_eq!(record["initial_owner"], f.owner.as_str());
}

#[test]
fn mint_rejects_unauthorized_sender_and_every_changed_commitment() {
    let mut f = Fixture::new();
    let good = f.mint_msg("item-1", 7);
    assert!(f
        .app
        .execute_contract(f.other.clone(), f.collection.clone(), &good, &[])
        .is_err());
    for field in [
        "token_id",
        "owner",
        "token_uri",
        "metadata_sha256",
        "chip_public_key",
        "chip_proof",
    ] {
        let mut bad: Value = serde_json::from_slice(&to_json_binary(&good).unwrap()).unwrap();
        bad["mint"][field] = match field {
            "token_id" => json!("item-2"),
            "owner" => json!(f.other),
            "token_uri" => json!("ipfs://changed"),
            "metadata_sha256" => json!("04".repeat(32)),
            "chip_public_key" => json!(Binary::from(
                SigningKey::from_slice(&[8; 32])
                    .unwrap()
                    .verifying_key()
                    .to_encoded_point(true)
                    .as_bytes()
            )),
            _ => json!(Binary::from(vec![0; 64])),
        };
        assert!(
            f.app
                .execute_contract(f.issuer.clone(), f.collection.clone(), &bad, &[])
                .is_err(),
            "accepted {field}"
        );
        assert_eq!(f.query(json!({"num_tokens":{}}))["count"], 0);
    }
    f.app
        .execute_contract(f.issuer.clone(), f.collection.clone(), &good, &[])
        .unwrap();
}
#[test]
fn proof_cannot_move_to_another_chain_or_contract() {
    let mut f = Fixture::new();
    let msg = f.mint_msg("item-1", 7);
    let code = f
        .app
        .store_code(Box::new(ContractWrapper::new(execute, instantiate, query)));
    let second = f
        .app
        .instantiate_contract(
            code,
            f.issuer.clone(),
            &InstantiateMsg {
                name: "Second".into(),
                symbol: "S".into(),
                minter: f.issuer.to_string(),
                expected_chain_id: "ipi-testnet-1".into(),
            },
            &[],
            "second",
            None,
        )
        .unwrap();
    assert!(f
        .app
        .execute_contract(f.issuer.clone(), second, &msg, &[])
        .is_err());
    f.app.update_block(|b| b.chain_id = "another-chain".into());
    assert!(f
        .app
        .execute_contract(f.issuer.clone(), f.collection.clone(), &msg, &[])
        .is_err());
}
#[test]
fn token_and_chip_identities_survive_burn_and_cannot_be_reissued() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    assert!(f
        .app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &f.mint_msg("item-1", 8),
            &[]
        )
        .is_err());
    assert!(f
        .app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &f.mint_msg("item-2", 7),
            &[]
        )
        .is_err());
    assert!(f
        .app
        .execute_contract(
            f.other.clone(),
            f.collection.clone(),
            &ExecuteMsg::Burn {
                token_id: "item-1".into(),
                authorization: f.authorization("item-1", "burn", "", &[])
            },
            &[]
        )
        .is_err());
    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::Burn {
                token_id: "item-1".into(),
                authorization: f.authorization("item-1", "burn", "", &[]),
            },
            &[],
        )
        .unwrap();
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["burned"],
        true
    );
    let key = SigningKey::from_slice(&[7; 32])
        .unwrap()
        .verifying_key()
        .to_encoded_point(true);
    assert_eq!(
        f.query(json!({"token_by_chip":{"chip_public_key":Binary::from(key.as_bytes())}}))
            ["burned"],
        true
    );
    assert_eq!(f.query(json!({"num_tokens":{}}))["count"], 0);
    assert!(f
        .app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &f.mint_msg("item-1", 8),
            &[]
        )
        .is_err());
    assert!(f
        .app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &f.mint_msg("item-2", 7),
            &[]
        )
        .is_err());
}
#[test]
fn approvals_cannot_bypass_current_owner_and_chip() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    let transfer = ExecuteMsg::TransferNft {
        token_id: "item-1".into(),
        recipient: f.other.to_string(),
        authorization: f.authorization("item-1", "transfer", f.other.as_str(), &[]),
    };
    assert!(f
        .app
        .execute_contract(f.other.clone(), f.collection.clone(), &transfer, &[])
        .is_err());
    let approve = ExecuteMsg::Approve {
        spender: f.other.to_string(),
        token_id: "item-1".into(),
        expires: None,
    };
    f.app
        .execute_contract(f.owner.clone(), f.collection.clone(), &approve, &[])
        .unwrap();
    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::Revoke {
                spender: f.other.to_string(),
                token_id: "item-1".into(),
            },
            &[],
        )
        .unwrap();
    assert!(f
        .app
        .execute_contract(f.other.clone(), f.collection.clone(), &transfer, &[])
        .is_err());
    f.app
        .execute_contract(f.owner.clone(), f.collection.clone(), &approve, &[])
        .unwrap();
    assert!(f
        .app
        .execute_contract(f.other.clone(), f.collection.clone(), &transfer, &[])
        .is_err());
    let before = f.query(json!({"nft_info":{"token_id":"item-1"}}));
    f.app
        .execute_contract(f.owner.clone(), f.collection.clone(), &transfer, &[])
        .unwrap();
    assert_eq!(f.owner("item-1"), f.other.as_str());
    assert_eq!(
        f.query(json!({"owner_of":{"token_id":"item-1"}}))["approvals"],
        json!([])
    );
    assert_eq!(f.query(json!({"nft_info":{"token_id":"item-1"}})), before);
}
#[test]
fn expired_approvals_and_revoked_operators_cannot_transfer() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    let height = f.app.block_info().height + 1;
    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::Approve {
                spender: f.other.to_string(),
                token_id: "item-1".into(),
                expires: Some(cw_utils::Expiration::AtHeight(height)),
            },
            &[],
        )
        .unwrap();
    f.app.update_block(|b| b.height = height);
    let transfer = ExecuteMsg::TransferNft {
        token_id: "item-1".into(),
        recipient: f.other.to_string(),
        authorization: f.authorization("item-1", "transfer", f.other.as_str(), &[]),
    };
    assert!(f
        .app
        .execute_contract(f.other.clone(), f.collection.clone(), &transfer, &[])
        .is_err());
    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::ApproveAll {
                operator: f.other.to_string(),
                expires: None,
            },
            &[],
        )
        .unwrap();
    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::RevokeAll {
                operator: f.other.to_string(),
            },
            &[],
        )
        .unwrap();
    assert!(f
        .app
        .execute_contract(f.other.clone(), f.collection.clone(), &transfer, &[])
        .is_err());
}
#[test]
fn chip_verification_rejects_changed_nonce_and_burned_tokens() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    let issuance: Issuance =
        serde_json::from_value(f.query(json!({"issuance":{"token_id":"item-1"}}))).unwrap();
    let key = SigningKey::from_slice(&[7; 32]).unwrap();
    let sig: Signature = key
        .sign_prehash(&proof_hash(
            issuance.extension.binding_sha256.as_slice(),
            &[9; 32],
        ))
        .unwrap();
    let request = json!({"verify_chip":{"token_id":"item-1","nonce":"09".repeat(32),"signature":Binary::from(sig.normalize_s().unwrap_or(sig).to_bytes().to_vec())}});
    assert_eq!(f.query(request.clone())["valid"], true);
    let mut bad = request.clone();
    bad["verify_chip"]["nonce"] = json!("08".repeat(32));
    assert_eq!(f.query(bad)["valid"], false);
    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::Burn {
                token_id: "item-1".into(),
                authorization: f.authorization("item-1", "burn", "", &[]),
            },
            &[],
        )
        .unwrap();
    assert_eq!(f.query(request)["valid"], false);
}
#[test]
fn immutable_metadata_has_no_update_backdoor() {
    for value in [
        json!({"update_nft_info":{"token_id":"item-1","token_uri":"https://evil.example","extension":null}}),
        json!({"update_extension":{"msg":{}}}),
        json!({"update_collection_info":{"collection_info":{}}}),
    ] {
        assert!(cosmwasm_std::from_json::<ExecuteMsg>(to_json_binary(&value).unwrap()).is_err());
    }
}
#[test]
fn minter_rotation_requires_acceptance_and_can_be_renounced() {
    let mut f = Fixture::new();
    f.app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &ExecuteMsg::UpdateMinterOwnership(cw_ownable::Action::TransferOwnership {
                new_owner: f.other.to_string(),
                expiry: None,
            }),
            &[],
        )
        .unwrap();
    assert!(f
        .app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::UpdateMinterOwnership(cw_ownable::Action::AcceptOwnership),
            &[]
        )
        .is_err());
    f.app
        .execute_contract(
            f.other.clone(),
            f.collection.clone(),
            &ExecuteMsg::UpdateMinterOwnership(cw_ownable::Action::AcceptOwnership),
            &[],
        )
        .unwrap();
    assert!(f
        .app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &f.mint_msg("item-1", 7),
            &[]
        )
        .is_err());
    f.issuer = f.other.clone();
    f.mint("item-1", 7);
    f.app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &ExecuteMsg::UpdateMinterOwnership(cw_ownable::Action::RenounceOwnership),
            &[],
        )
        .unwrap();
    assert!(f
        .app
        .execute_contract(
            f.issuer.clone(),
            f.collection.clone(),
            &f.mint_msg("item-2", 8),
            &[]
        )
        .is_err());
}
#[test]
fn wrong_chain_instantiation_and_funds_are_rejected() {
    let mut f = Fixture::new();
    let code = f
        .app
        .store_code(Box::new(ContractWrapper::new(execute, instantiate, query)));
    assert!(f
        .app
        .instantiate_contract(
            code,
            f.issuer.clone(),
            &InstantiateMsg {
                name: "bad".into(),
                symbol: "B".into(),
                minter: f.issuer.to_string(),
                expected_chain_id: "wrong".into()
            },
            &[],
            "bad",
            None
        )
        .is_err());
    let mut deps = cosmwasm_std::testing::mock_dependencies();
    let info = cosmwasm_std::testing::message_info(&f.issuer, &[cosmwasm_std::coin(1, "aipi")]);
    assert!(execute(
        deps.as_mut(),
        cosmwasm_std::testing::mock_env(),
        info,
        ExecuteMsg::Burn {
            token_id: "x".into(),
            authorization: ActionAuthorization {
                sequence: 0u64.into(),
                expires_height: 1u64.into(),
                signature: Binary::default()
            }
        }
    )
    .unwrap_err()
    .to_string()
    .contains("funds"));
}
#[test]
fn receiver_failure_rolls_back_send() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    let receiver = ContractWrapper::new(
        |_d: cosmwasm_std::DepsMut,
         _e: cosmwasm_std::Env,
         _i: cosmwasm_std::MessageInfo,
         _m: Value|
         -> Result<cosmwasm_std::Response, cosmwasm_std::StdError> {
            Err(cosmwasm_std::StdError::generic_err("receiver rejects"))
        },
        |_d: cosmwasm_std::DepsMut,
         _e: cosmwasm_std::Env,
         _i: cosmwasm_std::MessageInfo,
         _m: Empty|
         -> Result<cosmwasm_std::Response, cosmwasm_std::StdError> {
            Ok(cosmwasm_std::Response::new())
        },
        |_d: cosmwasm_std::Deps,
         _e: cosmwasm_std::Env,
         _m: Empty|
         -> Result<Binary, cosmwasm_std::StdError> { to_json_binary(&Empty {}) },
    );
    let code = f.app.store_code(Box::new(receiver));
    let target = f
        .app
        .instantiate_contract(code, f.owner.clone(), &Empty {}, &[], "receiver", None)
        .unwrap();
    assert!(f
        .app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::SendNft {
                contract: target.to_string(),
                token_id: "item-1".into(),
                msg: Binary::default(),
                authorization: f.authorization("item-1", "send", target.as_str(), &[])
            },
            &[]
        )
        .is_err());
    assert_eq!(f.owner("item-1"), f.owner.as_str());
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["action_sequence"],
        "0"
    );
}

#[test]
fn malformed_or_oversized_mint_fields_are_rejected_before_storage() {
    let mut f = Fixture::new();
    let original: Value = serde_json::to_value(f.mint_msg("item-1", 7)).unwrap();
    for (field, value) in [
        ("token_id", json!("")),
        ("token_id", json!("x".repeat(129))),
        ("token_id", json!("x/y")),
        ("token_uri", json!("javascript:alert(1)")),
        ("token_uri", json!("ipfs://")),
        ("token_uri", json!(format!("https://{}", "x".repeat(505)))),
        ("metadata_sha256", json!("03".repeat(31))),
        ("chip_public_key", json!(Binary::from(vec![2; 32]))),
        ("chip_public_key", json!(Binary::from(vec![4; 33]))),
        ("chip_proof", json!(Binary::from(vec![1; 63]))),
        ("chip_proof", json!(Binary::from(vec![0xff; 64]))),
        ("owner", json!("invalid")),
    ] {
        let mut bad = original.clone();
        bad["mint"][field] = value;
        assert!(
            f.app
                .execute_contract(f.issuer.clone(), f.collection.clone(), &bad, &[])
                .is_err(),
            "accepted {field}"
        );
    }
    assert_eq!(f.query(json!({"num_tokens":{}}))["count"], 0);
    f.mint("item-1", 7); // Rejected messages did not reserve the ID or key.
}

#[test]
fn send_delivers_callback_and_custody_release_requires_the_receiver_and_chip() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    let receiver = ContractWrapper::new(
        |d: cosmwasm_std::DepsMut,
         _e: cosmwasm_std::Env,
         info: cosmwasm_std::MessageInfo,
         msg: Value|
         -> Result<cosmwasm_std::Response, cosmwasm_std::StdError> {
            let expected = cw_storage_plus::Item::<Value>::new("expected").load(d.storage)?;
            if let Some(release) = msg.get("release") {
                if expected["sender"] != info.sender.as_str() {
                    return Err(cosmwasm_std::StdError::generic_err(
                        "unauthorized custody release",
                    ));
                }
                let transfer = json!({"transfer_nft": {
                    "token_id": "item-1",
                    "recipient": release["recipient"],
                    "authorization": release["authorization"],
                }});
                return Ok(cosmwasm_std::Response::new().add_message(
                    cosmwasm_std::WasmMsg::Execute {
                        contract_addr: expected["collection"].as_str().unwrap().into(),
                        msg: to_json_binary(&transfer)?,
                        funds: vec![],
                    },
                ));
            }
            assert_eq!(
                info.sender.as_str(),
                expected["collection"].as_str().unwrap()
            );
            assert_eq!(msg["receive_nft"]["sender"], expected["sender"]);
            assert_eq!(msg["receive_nft"]["token_id"], "item-1");
            assert_eq!(
                msg["receive_nft"]["msg"],
                Binary::from(b"payload".as_slice()).to_base64()
            );
            Ok(cosmwasm_std::Response::new())
        },
        |d: cosmwasm_std::DepsMut,
         _e: cosmwasm_std::Env,
         _i: cosmwasm_std::MessageInfo,
         m: Value|
         -> Result<cosmwasm_std::Response, cosmwasm_std::StdError> {
            cw_storage_plus::Item::<Value>::new("expected").save(d.storage, &m)?;
            Ok(cosmwasm_std::Response::new())
        },
        |_d: cosmwasm_std::Deps,
         _e: cosmwasm_std::Env,
         _m: Empty|
         -> Result<Binary, cosmwasm_std::StdError> { to_json_binary(&Empty {}) },
    );
    let code = f.app.store_code(Box::new(receiver));
    let target = f
        .app
        .instantiate_contract(
            code,
            f.owner.clone(),
            &json!({"collection":f.collection,"sender":f.owner}),
            &[],
            "receiver",
            None,
        )
        .unwrap();
    let authorization = f.authorization("item-1", "send", target.as_str(), b"payload");
    let error = f
        .app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::SendNft {
                contract: target.to_string(),
                token_id: "item-1".into(),
                msg: Binary::from(b"changed".as_slice()),
                authorization: authorization.clone(),
            },
            &[],
        )
        .unwrap_err();
    assert!(matches!(
        error.downcast_ref::<ContractError>(),
        Some(ContractError::InvalidProof)
    ));
    assert_eq!(f.owner("item-1"), f.owner.as_str());
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["action_sequence"],
        "0"
    );

    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::SendNft {
                contract: target.to_string(),
                token_id: "item-1".into(),
                msg: Binary::from(b"payload".as_slice()),
                authorization,
            },
            &[],
        )
        .unwrap();
    assert_eq!(f.owner("item-1"), target.as_str());
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["initial_owner"],
        f.owner.as_str()
    );

    let authorization = f.authorization("item-1", "transfer", f.other.as_str(), &[]);
    let release = json!({"release": {"recipient": f.other, "authorization": authorization}});
    let mut invalid_release = release.clone();
    invalid_release["release"]["authorization"]["signature"] = json!("");
    for (caller, message) in [(&f.other, &release), (&f.owner, &invalid_release)] {
        assert!(f
            .app
            .execute_contract(caller.clone(), target.clone(), message, &[])
            .is_err());
    }
    assert_eq!(f.owner("item-1"), target.as_str());
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["action_sequence"],
        "1"
    );

    f.app
        .execute_contract(f.owner.clone(), target, &release, &[])
        .unwrap();
    assert_eq!(f.owner("item-1"), f.other.as_str());
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["action_sequence"],
        "2"
    );
}

#[test]
fn action_authorizations_are_bound_expiring_and_never_revive() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    let auth = f.authorization("item-1", "transfer", f.other.as_str(), &[]);
    let transfer = ExecuteMsg::TransferNft {
        token_id: "item-1".into(),
        recipient: f.other.to_string(),
        authorization: auth.clone(),
    };
    let good = serde_json::to_value(&transfer).unwrap();
    for (field, value) in [
        ("sequence", json!("1")),
        (
            "expires_height",
            json!(f.app.block_info().height.to_string()),
        ),
        ("signature", json!(Binary::from(vec![0; 64]))),
    ] {
        let mut bad = good.clone();
        bad["transfer_nft"]["authorization"][field] = value;
        assert!(f
            .app
            .execute_contract(f.owner.clone(), f.collection.clone(), &bad, &[])
            .is_err());
    }
    let mut bad = good.clone();
    bad["transfer_nft"]["recipient"] = json!(f.issuer);
    assert!(f
        .app
        .execute_contract(f.owner.clone(), f.collection.clone(), &bad, &[])
        .is_err());
    let wrong_action = ExecuteMsg::Burn {
        token_id: "item-1".into(),
        authorization: auth.clone(),
    };
    assert!(f
        .app
        .execute_contract(f.owner.clone(), f.collection.clone(), &wrong_action, &[])
        .is_err());
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["action_sequence"],
        "0"
    );
    f.app
        .execute_contract(f.owner.clone(), f.collection.clone(), &transfer, &[])
        .unwrap();
    let back = ExecuteMsg::TransferNft {
        token_id: "item-1".into(),
        recipient: f.owner.to_string(),
        authorization: f.authorization("item-1", "transfer", f.owner.as_str(), &[]),
    };
    f.app
        .execute_contract(f.other.clone(), f.collection.clone(), &back, &[])
        .unwrap();
    assert!(f
        .app
        .execute_contract(f.owner.clone(), f.collection.clone(), &transfer, &[])
        .is_err());
    assert_eq!(f.owner("item-1"), f.owner.as_str());
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["action_sequence"],
        "2"
    );
    let expired = ExecuteMsg::Burn {
        token_id: "item-1".into(),
        authorization: f.authorization("item-1", "burn", "", &[]),
    };
    f.app.update_block(|b| b.height += 100);
    assert!(f
        .app
        .execute_contract(f.owner.clone(), f.collection.clone(), &expired, &[])
        .is_err());
}

#[test]
fn signed_actions_require_one_to_one_thousand_remaining_blocks() {
    for remaining in [0, 1, 1000, 1001] {
        let mut f = Fixture::new();
        f.mint("item-1", 7);
        let expiry = f.app.block_info().height + remaining;
        let authorization = f.authorization_at_height("item-1", "burn", "", &[], expiry);
        let result = f.app.execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::Burn {
                token_id: "item-1".into(),
                authorization,
            },
            &[],
        );
        let record = f.query(json!({"issuance":{"token_id":"item-1"}}));
        if remaining == 1 || remaining == 1000 {
            result.unwrap();
            assert_eq!(record["burned"], true);
            assert_eq!(record["action_sequence"], "1");
        } else {
            assert!(matches!(
                result.unwrap_err().downcast_ref::<ContractError>(),
                Some(ContractError::Invalid("action sequence or expiry"))
            ));
            assert_eq!(record["burned"], false);
            assert_eq!(record["action_sequence"], "0");
            assert_eq!(f.owner("item-1"), f.owner.as_str());
        }
    }
}

#[test]
fn reader_proofs_and_missing_chip_do_not_authorize_owner_or_operator() {
    let mut f = Fixture::new();
    f.mint("item-1", 7);
    let mut auth = f.authorization("item-1", "burn", "", &[]);
    if let ExecuteMsg::Mint { chip_proof, .. } = f.mint_msg("item-1", 7) {
        auth.signature = chip_proof;
    }
    assert!(f
        .app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::Burn {
                token_id: "item-1".into(),
                authorization: auth
            },
            &[]
        )
        .is_err());
    for route in [
        json!({"burn":{"token_id":"item-1"}}),
        json!({"transfer_nft":{"token_id":"item-1","recipient":f.other}}),
        json!({"send_nft":{"token_id":"item-1","contract":f.other,"msg":""}}),
    ] {
        assert!(f
            .app
            .execute_contract(f.owner.clone(), f.collection.clone(), &route, &[])
            .is_err());
    }
    f.app
        .execute_contract(
            f.owner.clone(),
            f.collection.clone(),
            &ExecuteMsg::ApproveAll {
                operator: f.other.to_string(),
                expires: None,
            },
            &[],
        )
        .unwrap();
    let burn = ExecuteMsg::Burn {
        token_id: "item-1".into(),
        authorization: f.authorization("item-1", "burn", "", &[]),
    };
    assert!(f
        .app
        .execute_contract(f.other.clone(), f.collection.clone(), &burn, &[])
        .is_err());
    f.app
        .execute_contract(f.owner.clone(), f.collection.clone(), &burn, &[])
        .unwrap();
    assert_eq!(
        f.query(json!({"issuance":{"token_id":"item-1"}}))["action_sequence"],
        "1"
    );
}
