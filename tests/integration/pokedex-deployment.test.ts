import assert from "node:assert/strict";
import { execFile as runFile } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";
import { IpiNftClient, POKEDEX_NTAG_PROFILE, validateDeployment } from "../../sdk/client.js";
import { bindingHash, CONTRACT_NAME, CONTRACT_VERSION, hashHex, PROTOCOL } from "../../sdk/core.js";
import { vector } from "../helpers.js";

const execFile = promisify(runFile);

test("approved v2 Wasm, Studio manifest and CW721 ownership agree through burn", async () => {
  const recorded = JSON.parse(readFileSync("deployments/ipi-r1-finance-37905100-1.json", "utf8"));
  const wasm = readFileSync("artifacts/ipi_nft.wasm");
  assert.equal(hashHex(wasm), POKEDEX_NTAG_PROFILE.wasmSha256);
  assert.equal(recorded.wasmSha256, POKEDEX_NTAG_PROFILE.wasmSha256);
  assert.equal(recorded.contractVersion, CONTRACT_VERSION);
  assert.equal(recorded.proofProtocol, PROTOCOL);
  assert.equal(POKEDEX_NTAG_PROFILE.proofProtocol, PROTOCOL);
  assert.equal(POKEDEX_NTAG_PROFILE.contractVersion, CONTRACT_VERSION);

  const { chainId, collection, codeId, minter, wasmSha256 } = recorded;
  const binding = { ...vector.binding, chainId, collection };
  let reportedMinter = minter;
  let burned = false;
  const ownerRequests: unknown[] = [];
  let admin: string | null = null;
  const server = createServer((req, res) => {
    const path = req.url ?? "";
    let result;
    if (path.endsWith("/node_info")) result = { default_node_info: { network: chainId } };
    else if (path.endsWith(`/contract/${collection}`)) result = { address: collection, contract_info: { code_id: codeId, admin } };
    else if (path.endsWith(`/code/${codeId}`)) result = { code_info: { code_id: codeId, data_hash: wasmSha256 }, data: wasm.toString("base64") };
    else {
      const encoded = path.split("/smart/")[1] ?? "";
      const query = JSON.parse(Buffer.from(decodeURIComponent(encoded), "base64").toString("utf8"));
      if (query.protocol) result = { data: { contract: CONTRACT_NAME, version: CONTRACT_VERSION, proof_protocol: PROTOCOL, chain_id: chainId } };
      else if (query.minter) result = { data: { minter: reportedMinter } };
      else if (query.issuance) result = { data: {
        token_id: binding.tokenId, token_uri: binding.tokenUri, issuer: minter, initial_owner: vector.owner,
        burned, action_sequence: burned ? "2" : "1", extension: {
          protocol: PROTOCOL, metadata_sha256: binding.metadataSha256,
          binding_sha256: Buffer.from(bindingHash(binding)).toString("hex"),
          chip_public_key: Buffer.from(vector.publicKey, "hex").toString("base64"),
        },
      } };
      else if (query.owner_of) {
        ownerRequests.push(query.owner_of);
        result = { data: Buffer.from(JSON.stringify({ owner: vector.issuer, approvals: [] })).toString("base64") };
      }
      else { res.writeHead(404).end(); return; }
    }
    res.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(result));
  });
  await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
  const location = server.address();
  assert.ok(location && typeof location !== "string");
  const rest = `http://127.0.0.1:${location.port}`;
  const directory = mkdtempSync(join(tmpdir(), "ipi-nft-release-"));
  try {
    const argv = [resolve("dist/sdk/cli.js"), "pokedex-deployment", "--chain-id", chainId, "--rest", rest,
      "--collection", collection, "--code-id", codeId, "--issuer", minter];
    const output = join(directory, "deployment.json");
    const result = await execFile(process.execPath, [...argv, "--out", output]);
    const deployment = { chainId, collection, codeId, rest, wasmSha256 };
    const manifest = JSON.parse(readFileSync(output, "utf8"));
    assert.deepEqual(manifest, { ...deployment, ...POKEDEX_NTAG_PROFILE, minter });
    assert.deepEqual(validateDeployment(manifest), deployment);
    assert.deepEqual(JSON.parse(result.stdout), { verified: true, issuer: minter, ...manifest });
    await new IpiNftClient(deployment).checkDeployment();

    const verify = (path: string) => execFile(process.execPath, [resolve("dist/sdk/cli.js"), "verify-deployment", "--deployment", path]);
    const token = (path: string) => execFile(process.execPath, [resolve("dist/sdk/cli.js"), "token", "--deployment", path, "--token-id", binding.tokenId]);
    assert.deepEqual(JSON.parse((await verify(output)).stdout), { verified: true, ...deployment });
    reportedMinter = vector.owner;
    await assert.rejects(verify(output), /minter does not match/);
    const active = JSON.parse((await token(output)).stdout);
    assert.equal(active.issuer, minter);
    assert.equal(active.initialOwner, vector.owner);
    assert.equal(active.owner, vector.issuer);
    assert.equal(active.actionSequence, "1");
    burned = true;
    const retired = JSON.parse((await token(output)).stdout);
    assert.equal(retired.burned, true);
    assert.equal(retired.owner, null);
    assert.equal(retired.actionSequence, "2");
    assert.deepEqual(ownerRequests, [{ token_id: binding.tokenId }]);

    const alternate = join(directory, "alternate.json");
    writeFileSync(alternate, JSON.stringify(deployment));
    assert.deepEqual(JSON.parse((await verify(alternate)).stdout), { verified: true, ...deployment });
    writeFileSync(alternate, JSON.stringify({ ...deployment, minter }));
    await assert.rejects(verify(alternate), /minter does not match/);
    for (const patch of [
      { schemaVersion: 2 }, { profile: "other" }, { proofProtocol: "other" }, { contractVersion: "0.1.0" },
      { profile: undefined }, { schemaVersion: undefined }, { wasmSha256: "00".repeat(32) },
      { minter: undefined }, { minter: "invalid" }, { chainId: "x".repeat(51) },
    ]) {
      writeFileSync(alternate, JSON.stringify({ ...manifest, ...patch }));
      await assert.rejects(verify(alternate), /NTAG|manifest minter/);
    }
    writeFileSync(alternate, JSON.stringify({ ...manifest, profile: "other" }));
    await assert.rejects(token(alternate), /NTAG/);

    const rejected = join(directory, "rejected.json");
    await assert.rejects(execFile(process.execPath, [...argv, "--out", rejected]), /minter does not match/);
    assert.equal(existsSync(rejected), false);

    reportedMinter = minter;
    admin = minter;
    await assert.rejects(execFile(process.execPath, [...argv, "--out", rejected]), /must have no upgrade administrator/);
    assert.equal(existsSync(rejected), false);
  } finally {
    await new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
    rmSync(directory, { recursive: true, force: true });
  }
});
