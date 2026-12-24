//! IPI Digital. This contract never controls a physical chip or an NTAG collection.
use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::{
    entry_point, to_json_binary, Addr, BankMsg, Binary, Coin, Deps, DepsMut, Empty, Env,
    MessageInfo, Order, Response, StdError, Uint128, Uint64,
};
use cw721::{
    error::Cw721ContractError as Error,
    extension::Cw721EmptyExtensions as Base,
    msg::{Cw721ExecuteMsg as BaseMsg, Cw721InstantiateMsg, Cw721QueryMsg},
    state::MINTER,
    traits::{Cw721Execute, Cw721Query},
    Action, Expiration,
};
use cw_storage_plus::{Bound, Item, Map};

const NETWORK: Item<String> = Item::new("digital_chain");
const ISSUED: Map<&str, ()> = Map::new("digital_issued");
const LAST_ID: Item<Uint64> = Item::new("digital_last_id");
const OFFERS: Map<&str, Listing> = Map::new("digital_offers");
const DENOM: &str = "aipi";
const MAX_APPROVALS: usize = 32;

#[cw_serde]
pub struct InstantiateMsg {
    pub name: String,
    pub symbol: String,
    pub minter: String,
    pub expected_chain_id: String,
}

#[cw_serde]
pub enum ExecuteMsg {
    Mint {
        token_id: String,
        owner: String,
        token_uri: String,
        extension: Option<Empty>,
    },
    TransferNft {
        recipient: String,
        token_id: String,
    },
    SendNft {
        contract: String,
        token_id: String,
        msg: Binary,
    },
    Approve {
        spender: String,
        token_id: String,
        expires: Option<Expiration>,
    },
    Revoke {
        spender: String,
        token_id: String,
    },
    ApproveAll {
        operator: String,
        expires: Option<Expiration>,
    },
    RevokeAll {
        operator: String,
    },
    UpdateMinterOwnership(Action),
    Burn {
        token_id: String,
    },
    List {
        token_id: String,
        price: Uint128,
        expires_height: Uint64,
    },
    Cancel {
        token_id: String,
    },
    Buy {
        token_id: String,
        listing_id: Uint64,
    },
}

#[cw_serde]
pub struct Listing {
    pub token_id: String,
    pub seller: Addr,
    pub price: Uint128,
    pub expires_height: Uint64,
    pub listing_id: Uint64,
}

#[cw_serde]
pub struct ListingResponse {
    pub listing: Option<Listing>,
}

#[cw_serde]
pub struct ListingsResponse {
    pub listings: Vec<Listing>,
    pub next_start_after: Option<String>,
}

#[cw_serde]
#[derive(QueryResponses)]
pub enum MarketQuery {
    #[returns(ListingResponse)]
    Listing { token_id: String },
    #[returns(ListingsResponse)]
    Listings {
        start_after: Option<String>,
        limit: Option<u32>,
    },
}

#[cw_serde]
#[derive(QueryResponses)]
#[serde(untagged)]
#[query_responses(nested)]
pub enum QueryMsg {
    Market(MarketQuery),
    Nft(Cw721QueryMsg<Option<Empty>, Option<Empty>, Empty>),
}

fn invalid(message: &str) -> Error {
    StdError::generic_err(message).into()
}

fn destination(deps: Deps, env: &Env, address: &str) -> Result<(), Error> {
    if deps.api.addr_validate(address)? == env.contract.address {
        return Err(invalid("Cannot assign custody to this collection"));
    }
    Ok(())
}

#[entry_point]
pub fn instantiate(
    mut deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, Error> {
    if !info.funds.is_empty() || msg.expected_chain_id != env.block.chain_id {
        return Err(invalid("Unexpected funds or chain"));
    }
    for (field, max) in [
        (&msg.name, 128),
        (&msg.symbol, 32),
        (&msg.expected_chain_id, 128),
    ] {
        if field.trim().is_empty() || field.len() > max || field.chars().any(char::is_control) {
            return Err(invalid("Invalid collection identity"));
        }
    }
    destination(deps.as_ref(), &env, &msg.minter)?;
    let result = Base::default().instantiate_with_version(
        deps.branch(),
        &env,
        &info,
        Cw721InstantiateMsg {
            name: msg.name,
            symbol: msg.symbol,
            minter: Some(msg.minter),
            creator: Some(info.sender.to_string()),
            collection_info_extension: None,
            withdraw_address: None,
        },
        "crates.io:ipi-digital",
        env!("CARGO_PKG_VERSION"),
    )?;
    NETWORK.save(deps.storage, &env.block.chain_id)?;
    LAST_ID.save(deps.storage, &Uint64::zero())?;
    Ok(result)
}

fn require_owner(deps: Deps, token_id: &str, sender: &Addr) -> Result<(), Error> {
    if Base::default()
        .config
        .nft_info
        .load(deps.storage, token_id)?
        .owner
        != *sender
    {
        return Err(invalid("Only the current token owner can do this"));
    }
    Ok(())
}

#[entry_point]
pub fn execute(
    mut deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, Error> {
    if NETWORK.load(deps.storage)? != env.block.chain_id {
        return Err(invalid("Unexpected chain"));
    }
    if !matches!(msg, ExecuteMsg::Buy { .. }) && !info.funds.is_empty() {
        return Err(invalid("Only a purchase accepts funds"));
    }
    let base = Base::default();
    let command = match msg {
        ExecuteMsg::Mint {
            token_id,
            owner,
            token_uri,
            extension,
        } => {
            MINTER.assert_owner(deps.storage, &info.sender)?;
            destination(deps.as_ref(), &env, &owner)?;
            if token_id.is_empty()
                || token_id.len() > 128
                || !token_id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
            {
                return Err(invalid("Invalid token ID"));
            }
            if token_uri.len() > 512
                || !token_uri.bytes().all(|b| b.is_ascii_graphic())
                || !["ipfs://", "https://"]
                    .iter()
                    .any(|prefix| token_uri.starts_with(prefix) && token_uri.len() > prefix.len())
            {
                return Err(invalid("Expected an IPFS or HTTPS metadata URI"));
            }
            if ISSUED.has(deps.storage, &token_id) {
                return Err(invalid("This ID has already been issued"));
            }
            let result = base.execute(
                deps.branch(),
                &env,
                &info,
                BaseMsg::Mint {
                    token_id: token_id.clone(),
                    owner,
                    token_uri: Some(token_uri),
                    extension,
                },
            )?;
            ISSUED.save(deps.storage, &token_id, &())?;
            return Ok(result);
        }
        ExecuteMsg::List {
            token_id,
            price,
            expires_height,
        } => {
            require_owner(deps.as_ref(), &token_id, &info.sender)?;
            if price.is_zero() || expires_height.u64() <= env.block.height {
                return Err(invalid("A listing needs positive aipi and a future expiry"));
            }
            let listing_id = LAST_ID
                .load(deps.storage)?
                .checked_add(Uint64::one())
                .map_err(|_| invalid("Listing IDs exhausted"))?;
            LAST_ID.save(deps.storage, &listing_id)?;
            OFFERS.save(
                deps.storage,
                &token_id,
                &Listing {
                    token_id: token_id.clone(),
                    seller: info.sender.clone(),
                    price,
                    expires_height,
                    listing_id,
                },
            )?;
            return Ok(Response::new()
                .add_attribute("action", "list")
                .add_attribute("token_id", token_id)
                .add_attribute("seller", info.sender)
                .add_attribute("listing_id", listing_id)
                .add_attribute("price_aipi", price)
                .add_attribute("expires_height", expires_height));
        }
        ExecuteMsg::Cancel { token_id } => {
            require_owner(deps.as_ref(), &token_id, &info.sender)?;
            if !OFFERS.has(deps.storage, &token_id) {
                return Err(invalid("No listing"));
            }
            OFFERS.remove(deps.storage, &token_id);
            return Ok(Response::new()
                .add_attribute("action", "cancel")
                .add_attribute("token_id", token_id));
        }
        ExecuteMsg::Buy {
            token_id,
            listing_id,
        } => {
            let listing = OFFERS.load(deps.storage, &token_id)?;
            if listing.listing_id != listing_id
                || listing.expires_height.u64() <= env.block.height
                || listing.seller == info.sender
                || info.sender == env.contract.address
                || info.funds != [Coin::new(listing.price.u128(), DENOM)]
            {
                return Err(invalid("Stale offer, invalid buyer or incorrect payment"));
            }
            require_owner(deps.as_ref(), &token_id, &listing.seller)?;
            // Only a live, owner-created listing authorizes this exact transfer.
            // CW721 updates its owner index and clears token approvals. Failure of
            // the bank message below rolls back the entire transaction.
            let seller = MessageInfo {
                sender: listing.seller.clone(),
                funds: vec![],
            };
            let result = base.execute(
                deps.branch(),
                &env,
                &seller,
                BaseMsg::TransferNft {
                    recipient: info.sender.to_string(),
                    token_id: token_id.clone(),
                },
            )?;
            OFFERS.remove(deps.storage, &token_id);
            return Ok(result
                .add_attribute("listing_id", listing_id)
                .add_attribute("price_aipi", listing.price)
                .add_message(BankMsg::Send {
                    to_address: listing.seller.to_string(),
                    amount: info.funds,
                }));
        }
        ExecuteMsg::TransferNft {
            token_id,
            recipient,
        } => {
            destination(deps.as_ref(), &env, &recipient)?;
            BaseMsg::TransferNft {
                token_id,
                recipient,
            }
        }
        ExecuteMsg::SendNft {
            token_id,
            contract,
            msg,
        } => {
            destination(deps.as_ref(), &env, &contract)?;
            if msg.len() > 65536 {
                return Err(invalid("Callback too large"));
            }
            BaseMsg::SendNft {
                token_id,
                contract,
                msg,
            }
        }
        ExecuteMsg::Burn { token_id } => {
            require_owner(deps.as_ref(), &token_id, &info.sender)?;
            BaseMsg::Burn { token_id }
        }
        ExecuteMsg::Approve {
            token_id,
            spender,
            expires,
        } => {
            let token = base.config.nft_info.load(deps.storage, &token_id)?;
            if token.approvals.len() >= MAX_APPROVALS
                && !token
                    .approvals
                    .iter()
                    .any(|a| a.spender.as_str() == spender)
            {
                return Err(invalid("Revoke an existing approval first"));
            }
            BaseMsg::Approve {
                token_id,
                spender,
                expires,
            }
        }
        ExecuteMsg::Revoke { token_id, spender } => BaseMsg::Revoke { token_id, spender },
        ExecuteMsg::ApproveAll { operator, expires } => BaseMsg::ApproveAll { operator, expires },
        ExecuteMsg::RevokeAll { operator } => BaseMsg::RevokeAll { operator },
        ExecuteMsg::UpdateMinterOwnership(action) => {
            if let Action::TransferOwnership { ref new_owner, .. } = action {
                destination(deps.as_ref(), &env, new_owner)?;
            }
            BaseMsg::UpdateMinterOwnership(action)
        }
    };
    let moved = match &command {
        BaseMsg::TransferNft { token_id, .. }
        | BaseMsg::SendNft { token_id, .. }
        | BaseMsg::Burn { token_id } => Some(token_id.clone()),
        _ => None,
    };
    let response = base.execute(deps.branch(), &env, &info, command)?;
    if let Some(id) = moved {
        OFFERS.remove(deps.storage, &id);
    }
    Ok(response)
}

#[entry_point]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> Result<Binary, Error> {
    match msg {
        QueryMsg::Nft(mut query) => {
            match &mut query {
                Cw721QueryMsg::Tokens { limit, .. }
                | Cw721QueryMsg::AllTokens { limit, .. }
                | Cw721QueryMsg::AllOperators { limit, .. }
                | Cw721QueryMsg::GetNftByExtension { limit, .. } => {
                    *limit = Some(limit.unwrap_or(10).clamp(1, 30));
                }
                _ => {}
            }
            Ok(Base::default().query(deps, &env, query)?)
        }
        QueryMsg::Market(MarketQuery::Listing { token_id }) => {
            let listing = OFFERS
                .may_load(deps.storage, &token_id)?
                .filter(|x| x.expires_height.u64() > env.block.height);
            Ok(to_json_binary(&ListingResponse { listing })?)
        }
        QueryMsg::Market(MarketQuery::Listings { start_after, limit }) => {
            // Bound scanned rows too. A page may be empty but still have a cursor.
            let limit = limit.unwrap_or(10).clamp(1, 30) as usize;
            let mut rows = OFFERS
                .range(
                    deps.storage,
                    start_after.as_deref().map(Bound::exclusive),
                    None,
                    Order::Ascending,
                )
                .take(limit + 1)
                .collect::<Result<Vec<_>, _>>()?;
            let next_start_after = if rows.len() > limit {
                rows.pop();
                Some(rows[limit - 1].0.clone())
            } else {
                None
            };
            let listings = rows
                .into_iter()
                .map(|(_, x)| x)
                .filter(|x| x.expires_height.u64() > env.block.height)
                .collect();
            Ok(to_json_binary(&ListingsResponse {
                listings,
                next_start_after,
            })?)
        }
    }
}
