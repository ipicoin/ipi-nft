use crate::{
    error::ContractError,
    msg::IpiQueryMsg,
    proof::{validate_key, validate_token},
    state::{Issuance, CHIP_TOKENS, ISSUANCES},
};
use cosmwasm_schema::cw_serde;
use cosmwasm_std::{to_json_binary, Binary, Deps};

pub const PREVIEW_VERSION: &str = "0.3.0-preview.1";

#[cw_serde]
#[serde(tag = "status")]
pub enum LookupResponse {
    Absent,
    Active { issuance: Box<Issuance> },
    Burned { issuance: Box<Issuance> },
}

pub(crate) fn query(deps: Deps, msg: IpiQueryMsg) -> Result<Binary, ContractError> {
    let record = match msg {
        IpiQueryMsg::LookupIssuance { token_id } => {
            validate_token(&token_id)?;
            ISSUANCES.may_load(deps.storage, &token_id)?
        }
        IpiQueryMsg::LookupTokenByChip { chip_public_key } => {
            let key = chip_public_key.as_slice();
            validate_key(key)?;
            match CHIP_TOKENS.may_load(deps.storage, key)? {
                Some(token_id) => Some(ISSUANCES.load(deps.storage, &token_id)?),
                None => {
                    // Mint already validated indexed points. For an unindexed
                    // point, use the host parser with a placeholder r = s = 1.
                    let mut signature = [0; 64];
                    signature[31] = 1;
                    signature[63] = 1;
                    deps.api.secp256r1_verify(&[0; 32], &signature, key)?;
                    None
                }
            }
        }
        _ => return Err(ContractError::Invalid("lookup")),
    };

    let Some(issuance) = record else {
        return Ok(Binary::from(br#"{"status":"absent"}"#.as_slice()));
    };
    // Reuse the v2 issuance serializer and add a fixed JSON envelope.
    let serialized = to_json_binary(&issuance)?;
    let prefix = if issuance.burned {
        br#"{"status":"burned","issuance":"#.as_slice()
    } else {
        br#"{"status":"active","issuance":"#.as_slice()
    };
    let mut envelope = Vec::with_capacity(prefix.len() + serialized.len() + 1);
    envelope.extend_from_slice(prefix);
    envelope.extend_from_slice(serialized.as_slice());
    envelope.push(b'}');
    Ok(envelope.into())
}
