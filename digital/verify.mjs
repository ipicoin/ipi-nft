// Read-only verification against the operator's trusted R1 REST tunnel.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { gunzipSync } from "node:zlib";
import d from "../deployments/ipi-r1-finance-37905100-1.digital.json" with { type: "json" };

const digest = data => createHash("sha256").update(data).digest("hex");
assert.equal(d.rest, "http://127.0.0.1:11317");
async function get(path) {
  const response = await fetch(d.rest + path, { redirect: "error", signal: AbortSignal.timeout(12000) });
  if (!response.ok) throw new Error("Failed REST request for " + path);
  const chunks = [];
  let length = 0;
  for await (const chunk of response.body) {
    length += chunk.byteLength;
    if (length > 4 * 1024 * 1024) throw new Error("Unexpected REST response size");
    chunks.push(chunk);
  }
  return JSON.parse(Buffer.concat(chunks).toString("utf8"));
}

const contract = "/cosmwasm/wasm/v1/contract/" + d.collection;
async function query(msg) {
  const key = encodeURIComponent(Buffer.from(JSON.stringify(msg)).toString("base64"));
  const { data } = await get(contract + "/smart/" + key);
  return data;
}

async function receipt(type) {
  const hash = d[type + "TxHash"];
  const { tx, tx_response: confirmed } = await get("/cosmos/tx/v1beta1/txs/" + hash);
  assert.equal(confirmed.txhash, hash);
  assert.equal(confirmed.code, 0);
  assert.equal(confirmed.height, d[type + "Height"]);
  assert.deepEqual(tx.auth_info.fee.amount, [{ denom: "aipi", amount: d[type + "FeeAipi"] }]);
  assert.equal(tx.body.messages.length, 1);
  const [message] = tx.body.messages;
  assert.equal(message.sender, d.minter);
  return message;
}

assert.equal((await get("/cosmos/base/tendermint/v1beta1/node_info")).default_node_info.network, d.chainId);
assert.equal((await get("/cosmos/base/tendermint/v1beta1/syncing")).syncing, false);
const { address, contract_info: info } = await get(contract);
assert.equal(address, d.collection);
assert.equal(info.admin, "");
assert.equal(info.creator, d.minter);
assert.equal(info.created.block_height, d.instantiateHeight);
assert.equal(info.code_id, d.codeId);
const code = await get("/cosmwasm/wasm/v1/code/" + d.codeId);
assert.equal(code.code_info.code_id, d.codeId);
assert.equal(code.code_info.data_hash.toLowerCase(), d.wasmSha256);
assert.equal(digest(Buffer.from(code.data, "base64")), d.wasmSha256);
const store = await receipt("store");
assert.equal(store["@type"], "/cosmwasm.wasm.v1.MsgStoreCode");
assert.equal(digest(gunzipSync(Buffer.from(store.wasm_byte_code, "base64"), { maxOutputLength: 819200 })), d.wasmSha256);
const init = await receipt("instantiate");
assert.equal(init["@type"], "/cosmwasm.wasm.v1.MsgInstantiateContract");
assert.equal(init.code_id, d.codeId);
assert.equal(init.admin, "");
assert.deepEqual(init.funds, []);
assert.deepEqual(init.msg, { name: d.name, symbol: d.symbol, minter: d.minter, expected_chain_id: d.chainId });

const { name, symbol } = await query({ contract_info: {} });
assert.equal(name, d.name);
assert.equal(symbol, d.symbol);
const minter = await query({ get_minter_ownership: {} });
const { count } = await query({ num_tokens: {} });
assert(Number.isSafeInteger(count) && count >= 0);
const { listings } = await query({ listings: { limit: 1 } });
assert(Array.isArray(listings));
console.log(JSON.stringify({ chainId: d.chainId, collection: address, name, symbol, codeId: d.codeId,
  wasmSha256: d.wasmSha256, admin: null, minter, count,
  deploymentFeeAipi: String(BigInt(d.storeFeeAipi) + BigInt(d.instantiateFeeAipi)) }, null, 2));
