//! Wire shape required by cw721 0.20's legacy migration helper. IPI Digital
//! has no migrate entry point. This package deliberately provides no runtime.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct ContractInfoResponse {
    pub name: String,
    pub symbol: String,
}
