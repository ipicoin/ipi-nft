import assert from "node:assert/strict";
import { test } from "node:test";
import { execFile, execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createServer } from "node:http";
import { promisify } from "node:util";
import { CONTRACT_NAME, CONTRACT_VERSION, hashHex, MAX_ACTION_CALLBACK_BYTES, PROTOCOL } from "../sdk/core.js";
import { bytes, png, vector as v } from "./helpers.js";
const cli = resolve("dist/sdk/cli.js");
const run = (...args: string[]) => execFileSync(process.execPath, [cli, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });

test("transaction verification requires the correct chain/hash, committed height and successful execution", async () => {
  const hash = "AA".repeat(32);
  let network = v.binding.chainId;
  let response: Record<string, unknown> = { txhash: hash, height: "9007199254740993", code: 0, events: [] };
  const server = createServer((req, res) => {
    res.setHeader("content-type", "application/json");
    res.end(JSON.stringify(req.url?.endsWith("/node_info") ? { default_node_info: { network } } : { tx_response: response }));
  });
  await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
  const location = server.address();
  assert.ok(location && typeof location !== "string");
  const args = [cli, "transaction", "--rest", `http://127.0.0.1:${location.port}`, "--chain-id", v.binding.chainId, "--tx-hash", hash];
  try {
    const result = await promisify(execFile)(process.execPath, args);
    assert.equal(JSON.parse(result.stdout).height, "9007199254740993");
    const good = { ...response };
    for (const patch of [{ code: 5 }, { height: "0" }, { height: 42 }, { txhash: "BB".repeat(32) }]) {
      response = { ...good, ...patch };
      await assert.rejects(promisify(execFile)(process.execPath, args));
    }
    response = good; network = "wrong-chain";
    await assert.rejects(promisify(execFile)(process.execPath, args), /chain ID mismatch/);
  } finally { await new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve())); }
});

test("CLI creates metadata, verifies bytes, constructs proof-bound mint JSON and never overwrites files", () => {
  const dir = mkdtempSync(join(tmpdir(), "ipi-nft-test-"));
  try {
    const image = join(dir, "image.png"), out = join(dir, "metadata"); writeFileSync(image, png);
    const summary = JSON.parse(run("metadata", "--image", image, "--name", "My item", "--out", out));
    assert.equal(summary.published, false);
    const checked = JSON.parse(run("verify-metadata", "--metadata", join(out, "metadata.json"), "--sha256", summary.metadataSha256));
    assert.equal(checked.verified, true);
    assert.throws(() => run("metadata", "--image", image, "--name", "My item", "--out", out));
    const binding = join(dir, "binding.json"), request = join(dir, "request.json"), mint = join(dir, "mint.json");
    writeFileSync(binding, JSON.stringify(v.binding));
    run("mint-request", "--binding", binding, "--issuer", v.issuer, "--owner", v.owner, "--out", request);
    const r = JSON.parse(readFileSync(request, "utf8")); assert.equal(r.messageHex, v.messageHex);
    run("mint-message", "--request", request, "--public-key", v.publicKey, "--signature", v.signatureDer, "--out", mint);
    assert.equal(JSON.parse(readFileSync(mint, "utf8")).mint.chip_proof, bytes(v.signatureCompact).toString("base64"));
    assert.throws(() => run("mint-message", "--request", request, "--public-key", v.publicKey, "--signature", v.signatureDer, "--out", mint));
    r.owner = v.issuer; writeFileSync(request, JSON.stringify(r));
    assert.throws(() => run("mint-message", "--request", request, "--public-key", v.publicKey, "--signature", v.signatureDer, "--out", join(dir, "bad.json")), /request was altered/);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

test("CLI retains large IDs and refuses unknown options or pretend broadcasting", () => {
  assert.throws(() => run("transfer-message", "--token-id", "9007199254740993", "--recipient", v.owner));
  assert.equal(JSON.parse(run("collection-message", "--name", "IPI", "--symbol", "IPI", "--issuer", v.issuer)).expected_chain_id, "ipi-testnet-1");
  for (const args of [["deploy"], ["burn-message", "--token-id", "1", "--broadcast", "true"], ["mint-message", "--private-key", "bad"]]) assert.notEqual(spawnSync(process.execPath, [cli, ...args]).status, 0);
});

test("Pokédex deployment export rejects unsupported chain IDs and a different v2 Wasm", async () => {
  const codeId = "9007199254740993";
  const wasm = Buffer.from("0061736d01000000", "hex");
  const server = createServer((req, res) => {
    let response: unknown;
    if (req.url?.endsWith("/node_info")) response = { default_node_info: { network: v.binding.chainId } };
    else if (req.url?.endsWith(`/contract/${v.binding.collection}`)) {
      response = { address: v.binding.collection, contract_info: { code_id: codeId, admin: "" } };
    } else if (req.url?.endsWith(`/code/${codeId}`)) {
      response = { code_info: { code_id: codeId, data_hash: hashHex(wasm) }, data: wasm.toString("base64") };
    } else {
      response = { data: { contract: CONTRACT_NAME, version: CONTRACT_VERSION, chain_id: v.binding.chainId, proof_protocol: PROTOCOL } };
    }
    res.setHeader("content-type", "application/json");
    res.end(JSON.stringify(response));
  });
  await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
  const location = server.address();
  assert.ok(location && typeof location !== "string");
  const dir = mkdtempSync(join(tmpdir(), "ipi-pokedex-deployment-"));
  const out = join(dir, "deployment.json");
  const args = [cli, "pokedex-deployment", "--rest", `http://127.0.0.1:${location.port}`,
    "--collection", v.binding.collection, "--code-id", codeId, "--issuer", v.issuer, "--out", out];
  try {
    const exec = promisify(execFile);
    await assert.rejects(exec(process.execPath, [...args, "--chain-id", "x".repeat(51)]), /Pokédex NTAG requires a chain ID/);
    await assert.rejects(exec(process.execPath, [...args, "--chain-id", v.binding.chainId]), /Wasm checksum mismatch/);
    assert.equal(existsSync(out), false);
  } finally {
    await new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
    rmSync(dir, { recursive: true, force: true });
  }
});

test("CLI creates action requests and verifies chip proof before emitting unsigned ownership messages", async () => {
  const { sign } = await import("./helpers.js");
  const dir = mkdtempSync(join(tmpdir(), "ipi-action-"));
  try {
    for (const action of ["transfer", "send", "burn"]) {
      const intent = { ...v.binding, action, owner: v.owner, target: action === "burn" ? "" : v.issuer, payloadHex: action === "send" ? "010203" : "", sequence: "9007199254740993", expiresHeight: "9007199254741093" };
      const input = join(dir, action+"-input.json"), request = join(dir, action+"-request.json"), out = join(dir, action+"-message.json");
      writeFileSync(input, JSON.stringify(intent));
      run("action-request", "--intent", input, "--out", request);
      const r = JSON.parse(readFileSync(request,"utf8"));
      const signature = Buffer.from(sign(bytes(r.messageHex))).toString("hex");
      run("action-message", "--request", request, "--public-key", v.publicKey, "--signature", signature, "--format", "compact", "--out", out);
      const msg = JSON.parse(readFileSync(out,"utf8"));
      assert.equal(msg[action === "burn" ? "burn" : action+"_nft"].authorization.sequence, intent.sequence);
      r.sequence = "9007199254740994"; writeFileSync(request,JSON.stringify(r));
      assert.throws(() => run("action-message", "--request", request, "--public-key", v.publicKey, "--signature", signature, "--format", "compact", "--out", join(dir,"bad.json")), /altered/);
    }
  } finally { rmSync(dir,{recursive:true,force:true}); }
});

test("action CLI can prepare the largest supported callback and rejects the next byte", async () => {
  const { sign } = await import("./helpers.js");
  const dir = mkdtempSync(join(tmpdir(), "ipi-action-bounds-"));
  try {
    const input = join(dir, "intent.json");
    const request = join(dir, "request.json");
    const output = join(dir, "execute.json");
    const callback = Buffer.alloc(MAX_ACTION_CALLBACK_BYTES, 0xab);
    const intent = { ...v.binding, action: "send", owner: v.owner, target: v.binding.collection,
      payloadHex: callback.toString("hex"), sequence: "0", expiresHeight: "200" };
    writeFileSync(input, JSON.stringify(intent));
    run("action-request", "--intent", input, "--out", request);
    const prepared = JSON.parse(readFileSync(request, "utf8"));
    const signature = Buffer.from(sign(bytes(prepared.messageHex))).toString("hex");
    run("action-message", "--request", request, "--public-key", v.publicKey,
      "--signature", signature, "--format", "compact", "--out", output);
    assert.equal(JSON.parse(readFileSync(output, "utf8")).send_nft.msg, callback.toString("base64"));

    writeFileSync(input, JSON.stringify({ ...intent, payloadHex: intent.payloadHex + "00" }));
    assert.throws(() => run("action-request", "--intent", input, "--out", join(dir, "rejected.json")), /Invalid payloadHex/);
    writeFileSync(input, " ".repeat(140 * 1024) + JSON.stringify(intent));
    assert.throws(() => run("action-request", "--intent", input, "--out", join(dir, "oversized.json")), /Input file must be regular and/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
