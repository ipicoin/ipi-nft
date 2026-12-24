#!/usr/bin/env node
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { parseArgs } from "node:util";
import {
  actionMessage, ownershipMessage, type ActionInput, address, bindingHash, compactSignature, compressedPublicKey, hexBytes, metadata, mintMessage,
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

function checkNtagChainId(chainId: string) {
  if (!/^[A-Za-z0-9._-]{1,50}$/.test(chainId)) throw new Error("Pokédex NTAG requires a chain ID of 1–50 ASCII letters, digits, dots, underscores or hyphens");
}

function readDeployment(path: string) {
  const raw = jsonFile(path);
  const deployment = validateDeployment(raw);
  const ntag = "profile" in raw || "schemaVersion" in raw;
  if (ntag) {
    checkNtagChainId(deployment.chainId);
    for (const [field, expected] of Object.entries(POKEDEX_NTAG_PROFILE)) {
      if (raw[field] !== expected) throw new Error(`Pokédex NTAG profile mismatch for ${field}`);
    }
  }
  const minter = ntag || "minter" in raw ? address(raw.minter, "manifest minter") : undefined;
  return { client: new IpiNftClient(deployment), minter };
}

async function verifyDeployment(client: IpiNftClient, expectedMinter?: string) {
  await client.checkDeployment();
  if (expectedMinter !== undefined) {
    const minter = address((await client.query({ minter: {} })).minter, "collection minter");
    if (minter !== expectedMinter) throw new Error("Collection minter does not match the expected issuer");
  }
}

function output(value: unknown, path?: string) {
  const bytes = `${JSON.stringify(value, null, 2)}\n`;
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

Files are never overwritten. Messages are unsigned JSON for the native IPI node
CLI/keyring. See docs/DEPLOYMENT.md. No command in this CLI broadcasts a transaction.
`;
const specs: Record<string, string[]> = {
  metadata: ["image", "name", "description", "out"],
  "collection-message": ["name", "symbol", "issuer", "chain-id", "out"],
  "mint-request": ["binding", "issuer", "owner", "out"],
  "mint-message": ["request", "public-key", "signature", "format", "out"],
  "action-request": ["intent", "out"],
  "action-message": ["request", "public-key", "signature", "format", "out"],
  "pokedex-deployment": ["chain-id", "rest", "collection", "code-id", "issuer", "out"],
  "verify-deployment": ["deployment"], token: ["deployment", "token-id"],
  "verify-metadata": ["metadata", "sha256"], transaction: ["rest", "chain-id", "tx-hash"],
};

async function main() {
  const [command, ...args] = process.argv.slice(2);
  if (!command || command === "help" || command === "--help") { process.stdout.write(HELP); return; }
  const supported = specs[command];
  if (!supported) throw new Error(`Unknown command: ${command}`);
  const { values } = parseArgs({ args, strict: true, options: Object.fromEntries(supported.map((key) => [key, { type: "string" as const }])) });
  const required = (key: string) => text(values[key], `--${key}`, 4096);
  const optional = (key: string) => values[key] as string | undefined;
  if (command === "metadata") {
    const image = file(required("image"), 1024 * 1024);
    const result = metadata({ image, name: required("name"), description: optional("description") ?? "" });
    const out = resolve(required("out"));
    mkdirSync(out, { mode: 0o700 });
    const extension = { "image/png": "png", "image/jpeg": "jpg", "image/webp": "webp" }[result.value.image_mime_type]!;
    writeFileSync(join(out, `image.${extension}`), image, { flag: "wx", mode: 0o600 });
    writeFileSync(join(out, "metadata.json"), result.bytes, { flag: "wx", mode: 0o600 });
    output({ tokenUri: result.tokenUri, metadataSha256: result.metadataSha256, imageUri: result.value.image, imageSha256: result.value.image_sha256, published: false }, join(out, "manifest.json"));
    output({ directory: out, tokenUri: result.tokenUri, metadataSha256: result.metadataSha256, published: false });
  } else if (command === "collection-message") {
    output({ name: text(required("name"), "name", 128), symbol: text(required("symbol"), "symbol", 32), minter: address(required("issuer")), expected_chain_id: text(required("chain-id"), "chain ID", 128) }, optional("out"));
  } else if (command === "mint-request") {
    const binding = validateBinding(jsonFile(required("binding")) as Binding);
    const issuer = address(required("issuer")); const owner = nftDestination(required("owner"), binding.collection, "owner");
    const hash = bindingHash(binding); const nonce = mintNonce(issuer, owner);
    output({ ...binding, issuer, owner, bindingSha256: Buffer.from(hash).toString("hex"), nonce: Buffer.from(nonce).toString("hex"), messageHex: Buffer.from(proofMessage(hash, nonce)).toString("hex") }, required("out"));
  } else if (command === "mint-message") {
    const request = jsonFile(required("request"));
    const binding = validateBinding(request as Binding);
    const issuer = address(request.issuer); const owner = nftDestination(request.owner, binding.collection, "owner");
    const expected = proofMessage(bindingHash(binding), mintNonce(issuer, owner));
    if (request.bindingSha256 !== Buffer.from(bindingHash(binding)).toString("hex") || request.nonce !== Buffer.from(mintNonce(issuer, owner)).toString("hex") || request.messageHex !== Buffer.from(expected).toString("hex")) throw new Error("Issuance request was altered");
    const format = optional("format") ?? "der";
    if (format !== "der" && format !== "compact") throw new Error("Signature format must be der or compact");
    const keyText = required("public-key");
    const sigText = required("signature");
    if (sigText.length > 144 || sigText.length < 16 || sigText.length % 2) throw new Error("Invalid signature length");
    const publicKey = compressedPublicKey(hexBytes(keyText, keyText.length === 66 ? 33 : 65, "public key"));
    const signature = compactSignature(hexBytes(sigText, sigText.length / 2, "signature"), format);
    output(mintMessage({ ...binding, issuer, owner, publicKey, signature }), required("out"));
  } else if (command === "action-request" || command === "action-message") {
    const request = jsonFile(required(command === "action-request" ? "intent" : "request"), MAX_ACTION_FILE_BYTES);
    const payloadHex = request.payloadHex;
    if (typeof payloadHex !== "string" || payloadHex.length > MAX_CALLBACK_HEX || payloadHex.length % 2 || !/^[0-9a-f]*$/.test(payloadHex)) throw new Error("Invalid payloadHex");
    const input = { ...request, payload: Buffer.from(payloadHex, "hex") } as unknown as ActionInput;
    const messageHex = Buffer.from(actionMessage(input)).toString("hex");
    if (command === "action-request") {
      const { action, owner, target, sequence, expiresHeight } = input;
      output({ ...validateBinding(input), action, owner, target, payloadHex, sequence, expiresHeight, messageHex }, required("out"));
    } else {
      if (request.messageHex !== messageHex) throw new Error("Action request was altered");
      const format = optional("format") ?? "der";
      if (format !== "der" && format !== "compact") throw new Error("Invalid signature format");
      const key = required("public-key"), sig = required("signature");
      if (sig.length < 16 || sig.length > 144 || sig.length % 2) throw new Error("Invalid signature length");
      output(ownershipMessage(input, compressedPublicKey(hexBytes(key, key.length === 66 ? 33 : 65)), compactSignature(hexBytes(sig, sig.length / 2), format)), required("out"));
    }
  } else if (command === "pokedex-deployment") {
    const chainId = required("chain-id");
    checkNtagChainId(chainId);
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
    if (record(node.default_node_info).network !== chain) throw new Error("Node chain ID mismatch");
    const hash = Buffer.from(hexBytes(required("tx-hash"), 32, "transaction hash")).toString("hex").toUpperCase();
    const result = await fetchJson(`${rest}/cosmos/tx/v1beta1/txs/${hash}`);
    const tx = record(result.tx_response);
    if (typeof tx.txhash !== "string" || tx.txhash.toUpperCase() !== hash || typeof tx.height !== "string" || !/^[1-9][0-9]{0,19}$/.test(tx.height) || BigInt(tx.height) > 18446744073709551615n) throw new Error("Transaction is not confirmed");
    if (tx.code !== 0 && tx.code !== "0") throw new Error(`Transaction failed with code ${String(tx.code)}`);
    output({ confirmed: true, txHash: hash, height: String(tx.height), events: tx.events });
  }
}
main().catch((error: unknown) => { process.stderr.write(`${error instanceof Error ? error.message : "IPI NFT failed"}\n`); process.exitCode = 1; });
