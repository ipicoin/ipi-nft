import assert from "node:assert/strict";
import { test } from "node:test";
import { execFile, execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createServer } from "node:http";
import { promisify } from "node:util";
import { bech32 } from "@scure/base";
import { p256 } from "@noble/curves/nist.js";
import { Rom } from "@ipi/rom";
import { actionMessage, CONTRACT_NAME, CONTRACT_VERSION, hashHex, MAX_ACTION_CALLBACK_BYTES, mintMessage, ownershipMessage, PROTOCOL } from "../sdk/core.js";
import { bytes, png, vector as v } from "./helpers.js";
const cli = resolve("dist/sdk/cli.js");
const receiver = bech32.encode("ipi", bech32.toWords(new Uint8Array(32).fill(42)));
const run = (...args: string[]) => execFileSync(process.execPath, [cli, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });

test("a missing ROM host blocks unsigned commands before any output, even without a journal", () => {
  const dir = mkdtempSync(join(tmpdir(), "ipi-nft-host-"));
  try {
    const out = join(dir, "collection.json");
    const result = spawnSync(process.execPath, [cli, "collection-message", "--name", "Item", "--symbol", "NFT",
      "--issuer", v.issuer, "--chain-id", v.binding.chainId, "--out", out], {
      env: { ...process.env, IPI_ROM_BIN: join(dir, "missing-host") }, encoding: "utf8",
    });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /missing-host/);
    assert.equal(existsSync(out), false);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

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
  const directory = mkdtempSync(join(tmpdir(), "ipi-nft-rom-"));
  const database = join(directory, "nft.sqlite");
  const args = [cli, "transaction", "--rom-db", database, "--rest", `http://127.0.0.1:${location.port}`, "--chain-id", v.binding.chainId, "--tx-hash", hash];
  try {
    const result = await promisify(execFile)(process.execPath, args);
    assert.equal(JSON.parse(result.stdout).height, "9007199254740993");
    const good = { ...response };
    for (const patch of [{ code: 5 }, { height: "0" }, { height: 42 }, { txhash: "BB".repeat(32) }]) {
      response = { ...good, ...patch };
      await assert.rejects(promisify(execFile)(process.execPath, args));
    }
    response = { ...good, height: "9007199254740994" };
    await assert.rejects(promisify(execFile)(process.execPath, args), /ROM/);
    response = good;
    await promisify(execFile)(process.execPath, args);
    assert.deepEqual(new Rom(database, "nft-observations").list().map(item => item.value), [
      { chain: network, hash, height: good.height },
    ]);
    network = "wrong-chain";
    await assert.rejects(promisify(execFile)(process.execPath, args), /chain ID mismatch/);
  } finally {
    rmSync(directory, { recursive: true, force: true });
    await new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
  }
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

test("collection-message requires an explicit chain ID before writing a file", () => {
  const dir = mkdtempSync(join(tmpdir(), "ipi-collection-"));
  try {
    const out = join(dir, "instantiate.json");
    const args = ["collection-message", "--name", "IPI", "--symbol", "IPI", "--issuer", v.issuer, "--out", out];
    assert.throws(() => run(...args), /--chain-id/);
    assert.equal(existsSync(out), false);
    run(...args, "--chain-id", "ipi-local-9");
    assert.equal(JSON.parse(readFileSync(out, "utf8")).expected_chain_id, "ipi-local-9");
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

test("SDK and CLI reject the collection as initial owner before requesting or checking a proof", () => {
  const dir = mkdtempSync(join(tmpdir(), "ipi-mint-target-"));
  try {
    const owner = v.binding.collection;
    const input = join(dir, "binding.json"), out = join(dir, "rejected.json");
    writeFileSync(input, JSON.stringify({ ...v.binding, issuer: v.issuer, owner }));
    assert.throws(() => mintMessage({ ...v.binding, issuer: v.issuer, owner, publicKey: bytes(v.publicKey),
      signature: bytes(v.signatureCompact) }), /own collection/);
    assert.throws(() => run("mint-request", "--binding", input, "--issuer", v.issuer, "--owner", owner, "--out", out), /own collection/);
    assert.throws(() => run("mint-message", "--request", input, "--public-key", v.publicKey, "--signature", v.signatureDer, "--out", out), /own collection/);
    assert.equal(existsSync(out), false);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

test("SDK and CLI reject the collection as recipient and require a 32-byte receiver for send", () => {
  const dir = mkdtempSync(join(tmpdir(), "ipi-action-target-"));
  try {
    const input = join(dir, "intent.json"), out = join(dir, "rejected.json");
    for (const [action, target, reason] of [
      ["transfer", v.binding.collection, /own collection/],
      ["send", v.binding.collection, /own collection/],
      ["send", v.issuer, /receiver contract/],
    ] as const) {
      const intent = { ...v.binding, owner: v.owner, action, target, sequence: "0", expiresHeight: "200" };
      const sdkInput = { ...intent, payload: Buffer.alloc(0) };
      assert.throws(() => actionMessage(sdkInput), reason);
      assert.throws(() => ownershipMessage(sdkInput, bytes(v.publicKey), bytes(v.signatureCompact)), reason);
      writeFileSync(input, JSON.stringify({ ...intent, payloadHex: "" }));
      assert.throws(() => run("action-request", "--intent", input, "--out", out), reason);
      assert.throws(() => run("action-message", "--request", input, "--public-key", v.publicKey, "--signature", v.signatureDer, "--out", out), reason);
      assert.equal(existsSync(out), false);
    }
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

test("CLI refuses unknown options or pretend broadcasting", () => {
  assert.throws(() => run("transfer-message", "--token-id", "9007199254740993", "--recipient", v.owner));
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
      const target = action === "burn" ? "" : action === "send" ? receiver : v.issuer;
      const intent = { ...v.binding, action, owner: v.owner, target, payloadHex: action === "send" ? "010203" : "", sequence: "9007199254740993", expiresHeight: "9007199254741093" };
      const input = join(dir, action+"-input.json"), request = join(dir, action+"-request.json"), out = join(dir, action+"-message.json");
      writeFileSync(input, JSON.stringify(intent));
      run("action-request", "--intent", input, "--out", request);
      const r = JSON.parse(readFileSync(request,"utf8"));
      const signature = Buffer.from(sign(bytes(r.messageHex))).toString("hex");
      run("action-message", "--request", request, "--public-key", v.publicKey, "--signature", signature, "--format", "compact", "--out", out);
      const msg = JSON.parse(readFileSync(out,"utf8"));
      const execute = msg[action === "burn" ? "burn" : action+"_nft"];
      assert.equal(execute.authorization.sequence, intent.sequence);
      assert.equal(execute.authorization.expires_height, intent.expiresHeight);
      if (action === "transfer") assert.equal(execute.recipient, target);
      if (action === "send") assert.equal(execute.contract, target);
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
    const intent = { ...v.binding, action: "send", owner: v.owner, target: receiver,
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

test("ROM binds one unsigned output per request across CLI restarts", () => {
  const dir = mkdtempSync(join(tmpdir(), "ipi-nft-handoff-"));
  try {
    const db = join(dir, "journal.sqlite"), binding = join(dir, "binding.json"), request = join(dir, "request.json");
    writeFileSync(binding, JSON.stringify(v.binding));
    run("mint-request", "--binding", binding, "--issuer", v.issuer, "--owner", v.owner, "--out", request, "--rom-db", db);
    const args = ["mint-message", "--request", request, "--rom-db", db];
    const good = [...args, "--public-key", v.publicKey, "--signature", v.signatureDer];
    run(...good, "--out", join(dir, "mint.json"));
    run(...good, "--out", join(dir, "second.json"));
    const bytesOut = readFileSync(join(dir, "mint.json"));
    assert.deepEqual(readFileSync(join(dir, "second.json")), bytesOut);
    const held = new Rom(db, "nft-handoffs").read(v.messageSha256);
    assert.equal(held?.revision, 2);
    assert.deepEqual(held?.value, { request: v.messageSha256, output: hashHex(bytesOut) });

    const rejected = join(dir, "rejected.json");
    const other = new Uint8Array(32).fill(8);
    const publicKey = Buffer.from(p256.getPublicKey(other)).toString("hex");
    const signature = Buffer.from(p256.sign(bytes(v.messageHex), other)).toString("hex");
    assert.throws(() => run(...args, "--public-key", publicKey, "--signature", signature,
      "--format", "compact", "--out", rejected), /ROM/);
    assert.equal(existsSync(rejected), false);
    assert.deepEqual(new Rom(db, "nft-handoffs").read(v.messageSha256), held);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
