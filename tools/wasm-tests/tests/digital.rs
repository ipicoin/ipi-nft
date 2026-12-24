use cosmwasm_std::{coins, from_json, Addr, BankMsg, Coin, Empty, SubMsg};
use cosmwasm_vm::internals::{check_wasm, Logger};
use cosmwasm_vm::testing::{
    execute, instantiate, mock_env, mock_info, query, MockApi, MockQuerier, MockStorage,
};
use cosmwasm_vm::{capabilities_from_csv, Backend, Instance, InstanceOptions, WasmLimits};
use serde_json::{json, Value};

type Vm = Instance<MockApi, MockStorage, MockQuerier>;

#[test]
#[ignore = "requires the independently optimized digital collection"]
fn digital_wasm_pays_the_seller_and_tracks_wallet_ownership() {
    let wasm = std::fs::read("../../digital/artifacts/ipi_digital.wasm")
        .expect("build the optimized digital collection first");
    let capabilities = capabilities_from_csv(concat!(
        "iterator,cosmwasm_1_1,cosmwasm_1_2,cosmwasm_1_3,cosmwasm_1_4,",
        "cosmwasm_2_0,cosmwasm_2_1,cosmwasm_2_2"
    ));
    check_wasm(&wasm, &capabilities, &WasmLimits::default(), Logger::Off).unwrap();
    let api = MockApi::default().with_prefix("ipi");
    let backend = Backend {
        api,
        storage: MockStorage::default(),
        querier: MockQuerier::<Empty>::new(&[]),
    };
    let mut vm = Vm::from_code(
        &wasm,
        backend,
        InstanceOptions {
            gas_limit: 10_000_000_000,
        },
        None,
    )
    .unwrap();
    let mut env = mock_env();
    env.block.chain_id = "ipi-digital-vm-1".into();
    env.block.height = 9_007_199_254_740_993;
    env.contract.address = Addr::unchecked(api.addr_make("collection"));
    let minter = api.addr_make("minter");
    let seller = api.addr_make("seller");
    let buyer = api.addr_make("buyer");
    let recipient = api.addr_make("recipient");
    instantiate::<_, _, _, _, Empty>(
        &mut vm,
        env.clone(),
        mock_info(&minter, &[]),
        json!({
            "name": "IPI Digital", "symbol": "IPID",
            "minter": minter, "expected_chain_id": env.block.chain_id
        }),
    )
    .unwrap();

    let run = |vm: &mut Vm, sender: &str, funds: &[Coin], msg: Value| {
        execute::<_, _, _, _, Empty>(vm, env.clone(), mock_info(sender, funds), msg)
    };
    let read =
        |vm: &mut Vm, msg: Value| from_json::<Value>(query(vm, env.clone(), msg).unwrap()).unwrap();
    let identity = read(&mut vm, json!({"contract_info": {}}));
    assert_eq!(identity["name"], "IPI Digital");
    assert_eq!(identity["symbol"], "IPID");
    let tokens = |vm: &mut Vm, owner: &str| read(vm, json!({"tokens": {"owner": owner}}));
    let id = "ipi-digital-1";
    let uri = "ipfs://bafkreicmdmwf53ta2xenxh6m2bxhfiblhgigy23gelr4pledbbs4kdo3aq";
    let mint = json!({"mint": {
        "token_id": id, "owner": seller, "token_uri": uri, "extension": null
    }});
    let owner = json!({"owner_of": {"token_id": id}});
    let listing = json!({"listing": {"token_id": id}});
    assert!(run(&mut vm, &buyer, &[], mint.clone()).is_err());
    run(&mut vm, &minter, &[], mint.clone()).unwrap();
    assert_eq!(read(&mut vm, owner.clone())["owner"], seller);
    assert_eq!(tokens(&mut vm, &seller)["tokens"], json!([id]));
    let approve = json!({"approve": {"spender": recipient, "token_id": id}});
    run(&mut vm, &seller, &[], approve).unwrap();
    let burn = json!({"burn": {"token_id": id}});
    assert!(run(&mut vm, &recipient, &[], burn.clone()).is_err());

    let expiry = (env.block.height + 100).to_string();
    let offer = json!({"list": {"token_id": id, "price": "123", "expires_height": expiry}});
    run(&mut vm, &seller, &[], offer).unwrap();
    assert_eq!(
        read(&mut vm, listing.clone()),
        json!({"listing": {
            "token_id": id, "seller": seller, "price": "123",
            "expires_height": expiry, "listing_id": "1"
        }})
    );
    let buy = json!({"buy": {"token_id": id, "listing_id": "1"}});
    let price = coins(123, "aipi");
    let wrong_revision = json!({"buy": {"token_id": id, "listing_id": "2"}});
    assert!(run(&mut vm, &buyer, &price, wrong_revision).is_err());
    assert!(run(&mut vm, &buyer, &coins(122, "aipi"), buy.clone()).is_err());
    assert_eq!(read(&mut vm, owner.clone())["owner"], seller);

    // The VM emits the payout. Native transaction tests cover actual bank settlement.
    let sale = run(&mut vm, &buyer, &price, buy.clone()).unwrap();
    assert_eq!(
        sale.messages,
        vec![SubMsg::new(BankMsg::Send {
            to_address: seller.clone(),
            amount: price.clone(),
        })]
    );
    assert_eq!(read(&mut vm, listing), json!({"listing": null}));
    assert!(run(&mut vm, &seller, &price, buy).is_err());
    let purchased = read(&mut vm, owner.clone());
    assert_eq!(purchased["owner"], buyer);
    assert_eq!(purchased["approvals"], json!([]));
    assert_eq!(tokens(&mut vm, &seller)["tokens"], json!([]));
    assert_eq!(tokens(&mut vm, &buyer)["tokens"], json!([id]));

    let transfer = json!({"transfer_nft": {"token_id": id, "recipient": recipient}});
    run(&mut vm, &buyer, &[], transfer).unwrap();
    assert_eq!(read(&mut vm, owner.clone())["owner"], recipient);
    assert_eq!(tokens(&mut vm, &buyer)["tokens"], json!([]));
    assert_eq!(tokens(&mut vm, &recipient)["tokens"], json!([id]));
    let metadata = read(&mut vm, json!({"nft_info": {"token_id": id}}));
    assert_eq!(metadata["token_uri"], uri);
    assert!(run(&mut vm, &buyer, &[], burn.clone()).is_err());
    run(&mut vm, &recipient, &[], burn).unwrap();
    assert_eq!(tokens(&mut vm, &recipient)["tokens"], json!([]));
    assert!(query(&mut vm, env.clone(), owner).is_err());
    assert!(run(&mut vm, &minter, &[], mint).is_err());
}
