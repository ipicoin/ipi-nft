use cosmwasm_schema::serde::de::DeserializeOwned;
use cosmwasm_std::{
    coin, testing::MockApi, to_json_binary, Addr, Api, BankMsg, BankQuery, Binary, BlockInfo, Coin,
    CustomMsg, CustomQuery, Deps, DepsMut, Empty, Env, MessageInfo, Querier, Response, StdError,
    StdResult, Storage,
};
use cw_multi_test::{
    error::{bail, AnyResult},
    App, AppBuilder, AppResponse, Bank, BankKeeper, BankSudo, ContractWrapper, CosmosRouter,
    Executor, Module,
};
use ipi_digital::{execute, instantiate, query};
use serde_json::{json, Value};

const CHAIN: &str = "ipi-digital-fixture-1";
const ID: &str = "item-2";

fn wallet(label: &str) -> Addr {
    MockApi::default().with_prefix("ipi").addr_make(label)
}

// Let the buyer fund the contract normally. Reject only the final payout
// to one synthetic seller, after the contract has updated its own storage.
#[derive(Default)]
struct TestBank(BankKeeper);
impl Bank for TestBank {}
impl Module for TestBank {
    type ExecT = BankMsg;
    type QueryT = BankQuery;
    type SudoT = BankSudo;

    fn execute<C, Q>(
        &self,
        api: &dyn Api,
        storage: &mut dyn Storage,
        router: &dyn CosmosRouter<ExecC = C, QueryC = Q>,
        block: &BlockInfo,
        sender: Addr,
        msg: BankMsg,
    ) -> AnyResult<AppResponse>
    where
        C: CustomMsg + DeserializeOwned + 'static,
        Q: CustomQuery + DeserializeOwned + 'static,
    {
        if matches!(&msg, BankMsg::Send { to_address, .. } if to_address == wallet("blocked").as_str())
        {
            bail!("seller payout rejected");
        }
        self.0.execute(api, storage, router, block, sender, msg)
    }

    fn query(
        &self,
        api: &dyn Api,
        storage: &dyn Storage,
        querier: &dyn Querier,
        block: &BlockInfo,
        request: BankQuery,
    ) -> AnyResult<Binary> {
        self.0.query(api, storage, querier, block, request)
    }

    fn sudo<C, Q>(
        &self,
        api: &dyn Api,
        storage: &mut dyn Storage,
        router: &dyn CosmosRouter<ExecC = C, QueryC = Q>,
        block: &BlockInfo,
        msg: BankSudo,
    ) -> AnyResult<AppResponse>
    where
        C: CustomMsg + DeserializeOwned + 'static,
        Q: CustomQuery + DeserializeOwned + 'static,
    {
        self.0.sudo(api, storage, router, block, msg)
    }
}

fn init(chain: &str) -> Value {
    json!({"name":"Digital Objects","symbol":"ITEM","minter":wallet("issuer"),"expected_chain_id":chain})
}

fn mint(id: &str, owner: &str) -> Value {
    json!({"mint":{"token_id":id,"owner":wallet(owner),"token_uri":format!("ipfs://art/{id}"),"extension":null}})
}

fn transfer(to: &str) -> Value {
    json!({"transfer_nft":{"token_id":ID,"recipient":wallet(to)}})
}

fn list(price: u128, expiry: u64) -> Value {
    json!({"list":{"token_id":ID,"price":price.to_string(),"expires_height":expiry.to_string()}})
}

fn buy(revision: &str) -> Value {
    json!({"buy":{"token_id":ID,"listing_id":revision}})
}

struct Market {
    app: App<TestBank>,
    collection: Addr,
    code: u64,
}

impl Market {
    fn new() -> Self {
        let mut app = AppBuilder::new()
            .with_api(MockApi::default().with_prefix("ipi"))
            .with_bank(TestBank::default())
            .build(|router, _, storage| {
                for name in ["issuer", "seller", "buyer"] {
                    router
                        .bank
                        .0
                        .init_balance(
                            storage,
                            &wallet(name),
                            vec![coin(1000, "aipi"), coin(500, "other")],
                        )
                        .unwrap();
                }
            });
        app.update_block(|b| b.chain_id = CHAIN.into());
        let code = app.store_code(Box::new(ContractWrapper::new(execute, instantiate, query)));
        let collection = app
            .instantiate_contract(code, wallet("creator"), &init(CHAIN), &[], "digital", None)
            .unwrap();
        Self {
            app,
            collection,
            code,
        }
    }

    fn call(&mut self, sender: &str, msg: Value, funds: &[Coin]) -> AnyResult<AppResponse> {
        self.app
            .execute_contract(wallet(sender), self.collection.clone(), &msg, funds)
    }

    fn query(&self, msg: Value) -> Value {
        self.app
            .wrap()
            .query_wasm_smart(&self.collection, &msg)
            .unwrap()
    }

    fn title(&self) -> Value {
        self.query(json!({"owner_of":{"token_id":ID}}))
    }

    fn offer(&self) -> Value {
        self.query(json!({"listing":{"token_id":ID}}))
            .get("listing")
            .unwrap()
            .clone()
    }

    fn tokens(&self, owner: &Addr) -> Value {
        self.query(json!({"tokens":{"owner":owner}}))["tokens"].clone()
    }

    fn balance(&self, account: &Addr) -> u128 {
        self.app
            .wrap()
            .query_balance(account, "aipi")
            .unwrap()
            .amount
            .u128()
    }

    fn approve(&mut self, seller: &str) {
        self.call(
            seller,
            json!({"approve":{"token_id":ID,"spender":wallet("agent")}}),
            &[],
        )
        .unwrap();
    }

    fn listed(seller: &str) -> Self {
        let mut m = Self::new();
        m.call("issuer", mint(ID, seller), &[]).unwrap();
        m.approve(seller);
        m.call(seller, list(123, m.app.block_info().height + 100), &[])
            .unwrap();
        m
    }
}

#[test]
fn issuance_is_chain_bound_nonpayable_and_minters_cannot_take_items() {
    let mut m = Market::new();
    for (chain, funds) in [("wrong", vec![]), (CHAIN, vec![coin(1, "aipi")])] {
        assert!(m
            .app
            .instantiate_contract(m.code, wallet("issuer"), &init(chain), &funds, "bad", None)
            .is_err());
    }
    let item = mint(ID, "seller");
    let mut invalid_owner = item.clone();
    invalid_owner["mint"]["owner"] = json!(m.collection);
    assert!(m.call("issuer", invalid_owner, &[]).is_err());
    assert!(m.call("creator", item.clone(), &[]).is_err());
    assert!(m.call("issuer", item.clone(), &[coin(1, "aipi")]).is_err());
    m.call("issuer", item.clone(), &[]).unwrap();
    assert!(m
        .call(
            "seller",
            json!({"transfer_nft":{"token_id":ID,"recipient":m.collection}}),
            &[]
        )
        .is_err());
    assert!(m.call("issuer", mint(ID, "buyer"), &[]).is_err());
    assert!(m.call("issuer", transfer("issuer"), &[]).is_err());
    assert!(m
        .call("seller", transfer("buyer"), &[coin(1, "aipi")])
        .is_err());
    assert!(m
        .call(
            "issuer",
            json!({"update_nft_info":{"token_id":ID,"token_uri":"ipfs://other"}}),
            &[]
        )
        .is_err());
    assert_eq!(
        m.query(json!({"nft_info":{"token_id":ID}}))["token_uri"],
        "ipfs://art/item-2"
    );
    m.approve("seller");
    let burn = json!({"burn":{"token_id":ID}});
    for caller in ["agent", "issuer"] {
        assert!(m.call(caller, burn.clone(), &[]).is_err());
    }
    m.call("seller", list(123, m.app.block_info().height + 5), &[])
        .unwrap();
    m.call("seller", burn, &[]).unwrap();
    assert_eq!(m.tokens(&wallet("seller")), json!([]));
    assert_eq!(m.query(json!({"num_tokens":{}}))["count"], 0);
    assert!(m.offer().is_null());
    assert!(m.call("issuer", item, &[]).is_err());
    assert!(m.call("buyer", buy("1"), &[coin(123, "aipi")]).is_err());
    m.app.update_block(|b| b.chain_id = "other-chain".into());
    assert!(m.call("issuer", mint("new", "buyer"), &[]).is_err());
}

#[test]
fn purchase_requires_exact_funds_and_removes_approvals_and_offer() {
    let mut m = Market::listed("seller");
    let listing = m.offer();
    assert_eq!(listing["seller"], wallet("seller").as_str());
    assert_eq!(listing["price"], "123");
    assert_eq!(listing["listing_id"], "1");
    assert_eq!(
        listing["expires_height"],
        (m.app.block_info().height + 100).to_string()
    );
    let title = m.title();
    assert_eq!(title["approvals"][0]["spender"], wallet("agent").as_str());
    assert!(m.call("seller", buy("1"), &[coin(123, "aipi")]).is_err());
    for funds in [
        vec![],
        vec![coin(122, "aipi")],
        vec![coin(124, "aipi")],
        vec![coin(123, "other")],
        vec![coin(123, "aipi"), coin(1, "other")],
    ] {
        assert!(m.call("buyer", buy("1"), &funds).is_err());
        assert_eq!(m.offer(), listing);
        assert_eq!(m.title(), title);
        assert_eq!(m.balance(&wallet("buyer")), 1000);
        assert_eq!(m.balance(&wallet("seller")), 1000);
        assert_eq!(m.balance(&m.collection), 0);
    }
    assert_eq!(
        m.app
            .wrap()
            .query_balance(wallet("buyer"), "other")
            .unwrap(),
        coin(500, "other")
    );
    m.call("buyer", buy("1"), &[coin(123, "aipi")]).unwrap();
    assert!(m.offer().is_null());
    assert_eq!(m.title()["owner"], wallet("buyer").as_str());
    assert_eq!(m.title()["approvals"], json!([]));
    assert_eq!(m.tokens(&wallet("seller")), json!([]));
    assert_eq!(m.tokens(&wallet("buyer")), json!([ID]));
    assert!(m.call("agent", transfer("agent"), &[]).is_err());
    assert!(m.call("buyer", buy("1"), &[coin(123, "aipi")]).is_err());
    assert_eq!(m.balance(&wallet("buyer")), 877);
    assert_eq!(m.balance(&wallet("seller")), 1123);
    assert_eq!(m.balance(&m.collection), 0);
}

#[test]
fn bank_rejection_restores_funds_title_indexes_approvals_and_offer() {
    let mut m = Market::listed("blocked");
    let (title, offer) = (m.title(), m.offer());
    let error = m.call("buyer", buy("1"), &[coin(123, "aipi")]).unwrap_err();
    assert_eq!(error.root_cause().to_string(), "seller payout rejected");
    assert_eq!(m.title(), title);
    assert_eq!(m.offer(), offer);
    assert_eq!(m.tokens(&wallet("blocked")), json!([ID]));
    assert_eq!(m.tokens(&wallet("buyer")), json!([]));
    assert_eq!(m.balance(&wallet("buyer")), 1000);
    assert_eq!(m.balance(&wallet("blocked")), 0);
    assert_eq!(m.balance(&m.collection), 0);
}

#[test]
fn only_owner_can_manage_offers_and_old_revisions_never_settle() {
    let mut m = Market::new();
    m.call("issuer", mint(ID, "seller"), &[]).unwrap();
    m.approve("seller");
    let h = m.app.block_info().height;
    let offer = list(123, h + 10);
    let cancel = json!({"cancel":{"token_id":ID}});
    let payment = [coin(123, "aipi")];
    for invalid in [list(0, h + 1), list(123, h), list(123, h - 1)] {
        assert!(m.call("seller", invalid, &[]).is_err());
    }
    assert!(m.call("agent", offer.clone(), &[]).is_err());
    assert!(m.call("seller", offer.clone(), &payment).is_err());
    m.call("seller", offer.clone(), &[]).unwrap();
    assert!(m.call("agent", cancel.clone(), &[]).is_err());
    assert!(m.call("seller", cancel.clone(), &payment).is_err());
    m.call("seller", cancel, &[]).unwrap();
    assert!(m.offer().is_null());
    assert!(m.call("buyer", buy("1"), &payment).is_err());
    m.call("seller", offer.clone(), &[]).unwrap();
    assert_eq!(m.offer()["listing_id"], "2");
    assert!(m.call("buyer", buy("1"), &payment).is_err());
    m.call("seller", offer, &[]).unwrap();
    assert_eq!(m.offer()["listing_id"], "3");
    assert!(m.call("buyer", buy("2"), &payment).is_err());
    m.app.update_block(|b| b.height = h + 10);
    assert!(m.offer().is_null());
    assert!(m.call("buyer", buy("3"), &payment).is_err());
    assert_eq!(m.title()["owner"], wallet("seller").as_str());
    assert_eq!(m.balance(&wallet("buyer")), 1000);
    assert_eq!(m.balance(&wallet("seller")), 1000);
}

#[test]
fn offer_pagination_advances_even_when_the_first_page_expired() {
    let mut m = Market::listed("seller");
    m.call("issuer", mint("item-1", "seller"), &[]).unwrap();
    let expiry = m.app.block_info().height + 1;
    m.call(
        "seller",
        json!({"list":{"token_id":"item-1","price":"45","expires_height":expiry.to_string()}}),
        &[],
    )
    .unwrap();
    m.app.update_block(|b| b.height = expiry);
    let first = m.query(json!({"listings":{"limit":1}}));
    assert_eq!(first["listings"], json!([]));
    assert_eq!(first["next_start_after"], "item-1");
    let second = m.query(json!({"listings":{"limit":1,"start_after":first["next_start_after"]}}));
    assert_eq!(second["listings"], json!([m.offer()]));
    assert!(second["next_start_after"].is_null());
}

#[test]
fn delegated_transfer_reindexes_pages_and_clears_the_offer() {
    let mut m = Market::listed("seller");
    for id in ["item-3", "item-10"] {
        m.call("issuer", mint(id, "seller"), &[]).unwrap();
    }
    let seller = wallet("seller");
    assert_eq!(
        m.query(json!({"tokens":{"owner":seller,"limit":2}}))["tokens"],
        json!(["item-10", ID])
    );
    assert_eq!(
        m.query(json!({"tokens":{"owner":seller,"start_after":ID,"limit":2}}))["tokens"],
        json!(["item-3"])
    );
    assert!(m.call("buyer", transfer("buyer"), &[]).is_err());
    assert_eq!(m.offer()["listing_id"], "1");
    assert_eq!(m.title()["owner"], seller.as_str());
    m.call("agent", transfer("issuer"), &[]).unwrap();
    assert_eq!(m.tokens(&seller), json!(["item-10", "item-3"]));
    assert_eq!(m.tokens(&wallet("issuer")), json!([ID]));
    assert_eq!(m.title()["owner"], wallet("issuer").as_str());
    assert_eq!(m.title()["approvals"], json!([]));
    assert!(m.offer().is_null());
    assert!(m.call("buyer", buy("1"), &[coin(123, "aipi")]).is_err());
    assert_eq!(m.balance(&wallet("buyer")), 1000);
    assert_eq!(m.balance(&seller), 1000);
}

#[test]
fn item_and_operator_permissions_honor_revocation_and_expiry() {
    let mut m = Market::new();
    m.call("issuer", mint(ID, "seller"), &[]).unwrap();
    let agent = wallet("agent");
    m.approve("seller");
    m.call(
        "seller",
        json!({"revoke":{"token_id":ID,"spender":agent}}),
        &[],
    )
    .unwrap();
    assert!(m.call("agent", transfer("buyer"), &[]).is_err());
    let expiry = m.app.block_info().height + 1;
    m.call(
        "seller",
        json!({"approve":{"token_id":ID,"spender":agent,"expires":{"at_height":expiry}}}),
        &[],
    )
    .unwrap();
    m.app.update_block(|b| b.height = expiry);
    assert!(m.call("agent", transfer("buyer"), &[]).is_err());
    assert_eq!(m.title()["approvals"], json!([]));
    let approve_all = json!({"approve_all":{"operator":agent}});
    m.call("seller", approve_all.clone(), &[]).unwrap();
    m.call("seller", json!({"revoke_all":{"operator":agent}}), &[])
        .unwrap();
    assert!(m.call("agent", transfer("buyer"), &[]).is_err());
    m.call("seller", approve_all, &[]).unwrap();
    assert!(m
        .call("agent", json!({"burn":{"token_id":ID}}), &[])
        .is_err());
    m.call("agent", transfer("buyer"), &[]).unwrap();
    assert_eq!(m.title()["owner"], wallet("buyer").as_str());
    assert!(m.call("agent", transfer("agent"), &[]).is_err());
}

#[test]
fn receiver_rejection_rolls_back_title_and_sale_then_success_clears_both_permissions() {
    let mut m = Market::listed("seller");
    let receiver = ContractWrapper::new(
        |_: DepsMut, _: Env, info: MessageInfo, msg: Value| -> StdResult<Response> {
            assert!(info.funds.is_empty());
            assert_eq!(msg["receive_nft"]["token_id"], ID);
            assert_eq!(msg["receive_nft"]["sender"], wallet("agent").as_str());
            if msg["receive_nft"]["msg"] != Binary::from(b"accept".as_slice()).to_base64() {
                return Err(StdError::generic_err("receiver rejected"));
            }
            Ok(Response::new())
        },
        |_: DepsMut, _: Env, _: MessageInfo, _: Empty| -> StdResult<Response> {
            Ok(Response::new())
        },
        |_: Deps, _: Env, _: Empty| -> StdResult<Binary> { to_json_binary(&Empty {}) },
    );
    let code = m.app.store_code(Box::new(receiver));
    let target = m
        .app
        .instantiate_contract(code, wallet("creator"), &Empty {}, &[], "receiver", None)
        .unwrap();
    let send = |payload: &[u8]| json!({"send_nft":{"token_id":ID,"contract":target,"msg":Binary::from(payload)}});
    let (title, offer) = (m.title(), m.offer());
    let err = m.call("agent", send(b"reject"), &[]).unwrap_err();
    assert!(err.root_cause().to_string().contains("receiver rejected"));
    assert_eq!(m.title(), title);
    assert_eq!(m.offer(), offer);
    assert_eq!(m.tokens(&wallet("seller")), json!([ID]));
    assert_eq!(m.tokens(&target), json!([]));
    m.call("agent", send(b"accept"), &[]).unwrap();
    assert_eq!(m.title()["owner"], target.as_str());
    assert_eq!(m.title()["approvals"], json!([]));
    assert_eq!(m.tokens(&wallet("seller")), json!([]));
    assert_eq!(m.tokens(&target), json!([ID]));
    assert!(m.offer().is_null());
}

#[test]
fn minter_handoff_needs_acceptance_and_cannot_recover_after_renunciation() {
    let mut m = Market::new();
    let offer =
        |to: &Addr| json!({"update_minter_ownership":{"transfer_ownership":{"new_owner":to}}});
    let accept = json!({"update_minter_ownership":"accept_ownership"});
    let renounce = json!({"update_minter_ownership":"renounce_ownership"});
    assert!(m.call("creator", offer(&wallet("buyer")), &[]).is_err());
    assert!(m.call("issuer", offer(&m.collection.clone()), &[]).is_err());
    m.call("issuer", offer(&wallet("buyer")), &[]).unwrap();
    assert!(m.call("buyer", mint(ID, "seller"), &[]).is_err());
    assert!(m.call("seller", accept.clone(), &[]).is_err());
    m.call("buyer", accept, &[]).unwrap();
    assert!(m.call("issuer", mint(ID, "seller"), &[]).is_err());
    m.call("buyer", mint(ID, "seller"), &[]).unwrap();
    m.call("buyer", renounce, &[]).unwrap();
    assert!(m.call("buyer", mint("next", "seller"), &[]).is_err());
    assert!(m.call("creator", offer(&wallet("buyer")), &[]).is_err());
    m.call("seller", transfer("issuer"), &[]).unwrap();
}

#[test]
fn approval_cap_allows_replacement_revocation_and_transfer() {
    let mut m = Market::new();
    m.call("issuer", mint(ID, "seller"), &[]).unwrap();
    let approve = |i| json!({"approve":{"token_id":ID,"spender":wallet(&format!("spender-{i}"))}});
    for i in 0..32 {
        m.call("seller", approve(i), &[]).unwrap();
    }
    assert!(m.call("seller", approve(32), &[]).is_err());
    m.call("seller", approve(0), &[]).unwrap();
    assert_eq!(m.title()["approvals"].as_array().unwrap().len(), 32);
    m.call(
        "seller",
        json!({"revoke":{"token_id":ID,"spender":wallet("spender-0")}}),
        &[],
    )
    .unwrap();
    m.call("seller", approve(32), &[]).unwrap();
    assert!(m.call("spender-0", transfer("buyer"), &[]).is_err());
    m.call("spender-32", transfer("buyer"), &[]).unwrap();
    assert_eq!(m.title()["approvals"], json!([]));
}
