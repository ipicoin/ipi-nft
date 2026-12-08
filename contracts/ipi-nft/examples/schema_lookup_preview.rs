use cosmwasm_schema::{export_schema, schema_for};
use ipi_nft::{lookup::LookupResponse, msg::IpiQueryMsg};
use std::{fs, path::Path};

fn main() {
    let out = Path::new("previews/issuance-lookup/schema");
    fs::create_dir_all(out).unwrap();
    export_schema(&schema_for!(IpiQueryMsg), out);
    export_schema(&schema_for!(LookupResponse), out);
}
