#!/usr/bin/env node
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { parseArgs } from "node:util";
import { decide } from "@ipi/rom";
import { reader, transaction, checkManifest } from "./reader.js";
import { encode, handoff, observe } from "./journal.js";
import {
  actionMessage, ownershipMessage, type ActionInput, address, bindingHash, hashHex, compactSignature, compressedPublicKey, hexBytes, metadata, mintMessage,
  MAX_ACTION_CALLBACK_BYTES, mintNonce, nftDestination, proofMessage, record, text, tokenId, validateBinding, verifyMetadata, type Binding,
} from "./core.js";
import { fetchJson, IpiNftClient, validateDeployment, endpoint, POKEDEX_NTAG_PROFILE } from "./client.js";

const MAX_CALLBACK_HEX = 2 * MAX_ACTION_CALLBACK_BYTES;
const MAX_ACTION_FILE_BYTES = MAX_CALLBACK_HEX + 4 * 1024;

function file(path: string, limit: number): Buffer {
  if (!statSync(path).isFile() || statSync(path).size > limit) throw new Error(`Input file must be regular and <= ${limit} bytes`);
  const bytes = readFileSync(path);
  if (bytes.length > limit) throw new Error("Input grew beyond its limit");
  return bytes;
}
const jsonFile = (path: string, limit = 64 * 1024) => record(JSON.parse(file(path, limit).toString("utf8")));

function plan(action: string, input: unknown) {
  const result = decide<{ options: string[]; fields: Record<string, string>; error: string | null }>(
    "nft-commands", { options: [], fields: {}, error: null }, action, input);
  if (result.error) throw new Error(result.error);
  return result;
}

function readDeployment(path: string) {
  const raw = jsonFile(path);
  const deployment = validateDeployment(raw);
  const ntag = "profile" in raw || "schemaVersion" in raw;
  if (ntag) checkManifest(raw, deployment.chainId, raw.wasmSha256);
  const minter = ntag || "minter" in raw ? address(raw.minter, "manifest minter") : undefined;
  return { client: new IpiNftClient(deployment), minter };
}

async function verifyDeployment(client: IpiNftClient, expectedMinter?: string) {
  await client.checkDeployment();
  if (expectedMinter !== undefined) {
    const minter = address((await client.query({ minter: {} })).minter, "collection minter");
    reader("minter", { actual: minter, expected: expectedMinter });
  }
}

function output(value: unknown, path?: string) {
  const bytes = encode(value);
  if (path) writeFileSync(path, bytes, { flag: "wx", mode: 0o600 });
  else process.stdout.write(bytes);
}
const HELP = `IPI NFT — contract messages, metadata and verification (no private keys)

npm run nft -- <command> [options]
  metadata             --image FILE --name NAME [--description TEXT] --out NEW_DIRECTORY
  collection-message   --name NAME --symbol SYMBOL --issuer IPI_ADDRESS --chain-id ID [--out FILE]
  mint-request         --binding FILE --issuer IPI_ADDRESS --owner IPI_ADDRESS --out FILE
  mint-message         --request FILE --public-key HEX --signature HEX [--format der|compact] --out FILE
  action-request       --intent FILE --out FILE
  action-message       --request FILE --public-key HEX --signature HEX [--format der|compact] --out FILE
  pokedex-deployment   --chain-id ID --rest URL --collection IPI_ADDRESS --code-id ID --issuer IPI_ADDRESS --out FILE
  verify-deployment    --deployment FILE
  token                --deployment FILE --token-id ID
  verify-metadata      --metadata FILE --sha256 HEX
  transaction          --rest URL --chain-id ID --tx-hash HEX

Mint, action and transaction commands accept --rom-db FILE for persistent replay checks.
Files are never overwritten. Messages are unsigned JSON for the native IPI node
CLI/keyring. See docs/DEPLOYMENT.md. No command in this CLI broadcasts a transaction.
`;
async function main() {
  const [command, ...args] = process.argv.slice(2);
  if (!command || command === "help" || command === "--help") { process.stdout.write(HELP); return; }
  const supported = plan("plan", command).options;
  const { values } = parseArgs({ args, strict: true, options: Object.fromEntries(supported.map((key) => [key, { type: "string" as const }])) });
  const required = (key: string) => text(values[key], `--${key}`, 4096);
  const optional = (key: string) => values[key] as string | undefined;
  const database = values["rom-db"] === undefined ? ":memory:" : resolve(required("rom-db"));
  function writeHandoff(message: Uint8Array, value: unknown, ready = false) {
    const path = required("out");
    if (resolve(path) === database) throw new Error("Choose separate ROM and output files");
    handoff(database, message, ready ? value : undefined);
    output(value, path);
  }
  function proof(mint: boolean, expected: unknown[], actual: unknown[]) {
    const digest = (v: unknown[]) => hashHex(Buffer.from(JSON.stringify(v)));
    const key = required("public-key"), sig = required("signature");
    const { format } = plan("proof", { mint, expected: digest(expected), actual: digest(actual),
      length: sig.length, format: optional("format") ?? "der" }).fields;
    return {
      publicKey: compressedPublicKey(hexBytes(key, key.length === 66 ? 33 : 65, "public key")),
      signature: compactSignature(hexBytes(sig, sig.length / 2, "signature"), format as "der" | "compact"),
    };
  }
  if (command === "metadata") {
    const image = file(required("image"), 1024 * 1024);
    const result = metadata({ image, name: required("name"), description: optional("description") ?? "" });
    const out = resolve(required("out"));
    const { extension, ...manifest } = plan("metadata", { mime: result.value.image_mime_type, token_uri: result.tokenUri,
      metadata: result.metadataSha256, image_uri: result.value.image, image: result.value.image_sha256 }).fields;
    mkdirSync(out, { mode: 0o700 });
    writeFileSync(join(out, `image.${extension}`), image, { flag: "wx", mode: 0o600 });
    writeFileSync(join(out, "metadata.json"), result.bytes, { flag: "wx", mode: 0o600 });
    output({ ...manifest, published: false }, join(out, "manifest.json"));
    output({ directory: out, tokenUri: result.tokenUri, metadataSha256: result.metadataSha256, published: false });
  } else if (command === "collection-message") {
    output(plan("collection", { name: text(required("name"), "name", 128), symbol: text(required("symbol"), "symbol", 32),
      issuer: address(required("issuer")), chain: text(required("chain-id"), "chain ID", 128) }).fields, optional("out"));
  } else if (command === "mint-request") {
    const binding = validateBinding(jsonFile(required("binding")) as Binding);
    const issuer = address(required("issuer")); const owner = nftDestination(required("owner"), binding.collection, "owner");
    const hash = bindingHash(binding); const nonce = mintNonce(issuer, owner);
    const message = proofMessage(hash, nonce);
    writeHandoff(message, { ...binding, issuer, owner, bindingSha256: Buffer.from(hash).toString("hex"), nonce: Buffer.from(nonce).toString("hex"), messageHex: Buffer.from(message).toString("hex") });
  } else if (command === "mint-message") {
    const request = jsonFile(required("request"));
    const binding = validateBinding(request as Binding);
    const issuer = address(request.issuer); const owner = nftDestination(request.owner, binding.collection, "owner");
    const hash = bindingHash(binding), nonce = mintNonce(issuer, owner);
    const expected = proofMessage(hash, nonce);
    const { publicKey, signature } = proof(true, [hash, nonce, expected].map(v => Buffer.from(v).toString("hex")),
      [request.bindingSha256, request.nonce, request.messageHex]);
    writeHandoff(expected, mintMessage({ ...binding, issuer, owner, publicKey, signature }), true);
  } else if (command === "action-request" || command === "action-message") {
    const request = jsonFile(required(command === "action-request" ? "intent" : "request"), MAX_ACTION_FILE_BYTES);
    const payloadHex = request.payloadHex;
    if (typeof payloadHex !== "string" || payloadHex.length > MAX_CALLBACK_HEX || payloadHex.length % 2 || !/^[0-9a-f]*$/.test(payloadHex)) throw new Error("Invalid payloadHex");
    const input = { ...request, payload: Buffer.from(payloadHex, "hex") } as unknown as ActionInput;
    const message = actionMessage(input);
    const messageHex = Buffer.from(message).toString("hex");
    if (command === "action-request") {
      const { action, owner, target, sequence, expiresHeight } = input;
      writeHandoff(message, { ...validateBinding(input), action, owner, target, payloadHex, sequence, expiresHeight, messageHex });
    } else {
      const { publicKey, signature } = proof(false, [messageHex], [request.messageHex]);
      writeHandoff(message, ownershipMessage(input, publicKey, signature), true);
    }
  } else if (command === "pokedex-deployment") {
    const chainId = required("chain-id");
    plan("chain", { chain: chainId, ntag: true, network: null });
    const issuer = address(required("issuer"), "expected minter");
    const out = required("out");
    const client = new IpiNftClient({
      chainId,
      rest: required("rest"),
      collection: required("collection"),
      codeId: required("code-id"),
      wasmSha256: POKEDEX_NTAG_PROFILE.wasmSha256,
    });
    await verifyDeployment(client, issuer);
    const manifest = { ...client.deployment, ...POKEDEX_NTAG_PROFILE, minter: issuer };
    output(manifest, out);
    output({ verified: true, issuer, ...manifest });
  } else if (command === "verify-deployment" || command === "token") {
    const { client, minter } = readDeployment(required("deployment"));
    if (command === "verify-deployment") { await verifyDeployment(client, minter); output({ verified: true, ...client.deployment }); }
    else { const token = await client.getToken(required("token-id")); output({ ...token, publicKey: Buffer.from(token.publicKey).toString("hex") }); }
  } else if (command === "verify-metadata") {
    output({ verified: true, metadata: verifyMetadata(file(required("metadata"), 64 * 1024), required("sha256")) });
  } else if (command === "transaction") {
    const rest = endpoint(required("rest")); const chain = required("chain-id");
    const node = await fetchJson(`${rest}/cosmos/base/tendermint/v1beta1/node_info`);
    plan("chain", { chain, ntag: false, network: record(node.default_node_info).network ?? null });
    const hash = Buffer.from(hexBytes(required("tx-hash"), 32, "transaction hash")).toString("hex").toUpperCase();
    const result = await fetchJson(`${rest}/cosmos/tx/v1beta1/txs/${hash}`);
    const tx = record(result.tx_response);
    const saved = observe(database, chain, hash, transaction(tx, hash));
    output({ confirmed: true, txHash: saved.hash, height: saved.height, events: tx.events });
  }
}
main().catch((error: unknown) => { process.stderr.write(`${error instanceof Error ? error.message : "IPI NFT failed"}\n`); process.exitCode = 1; });
