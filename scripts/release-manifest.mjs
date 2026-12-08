import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync, renameSync } from "node:fs";
import { relative, resolve } from "node:path";
import { execFileSync } from "node:child_process";
const root = resolve(import.meta.dirname, "..");
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
const args = process.argv.slice(2);
const preview = args[0] === "--preview";
if (preview) args.shift();
const artifact = preview ? "ipi_nft_lookup_preview.wasm" : "ipi_nft.wasm";
const artifactDir = preview ? "artifacts/lookup-preview" : "artifacts";
const inputs = ["Cargo.toml", "Cargo.lock", ".cargo/config.toml", "toolchain.lock.json",
  "scripts/build-contract.sh", "scripts/test-wasm.sh", "scripts/release-manifest.mjs",
  "tools/wasm-tests/Cargo.toml", "tools/wasm-tests/Cargo.lock", "tools/wasm-tests/tests/wasm.rs", "protocol/vectors.json"];
function walk(path) {
  for (const item of readdirSync(resolve(root, path), { withFileTypes: true })) {
    const name = `${path}/${item.name}`;
    if (item.isDirectory()) walk(name); else if (item.isFile()) inputs.push(name); else throw new Error("Unexpected source symlink");
  }
}
walk("contracts");
if (preview) {
  inputs.push("scripts/build-preview.sh", "scripts/rust.sh");
}
const sourceFiles = Object.fromEntries(inputs.sort().map((name) => [name, hash(readFileSync(resolve(root, name)))]));
const sourceDigest = hash(Buffer.from(JSON.stringify(sourceFiles)));
if (args[0] === "--source-digest") { console.log(sourceDigest); process.exit(0); }
if (args[0] !== "--expect-source-digest" || args[1] !== sourceDigest) throw new Error("Build inputs changed or no build snapshot supplied; rerun the build");
const wasm = readFileSync(resolve(root, artifactDir, artifact));
if (!wasm.subarray(0, 8).equals(Buffer.from("0061736d01000000", "hex"))) throw new Error("Invalid Wasm artifact");
const previewVersion = preview && readFileSync(resolve(root, "contracts/ipi-nft/src/lookup.rs"), "utf8")
  .match(/^pub const PREVIEW_VERSION: &str = "([^"]+)";$/m)?.[1];
if (preview && !previewVersion) throw new Error("Missing preview Cargo version");
const manifest = {
  schemaVersion: 1, contract: "crates.io:ipi-nft", version: preview ? previewVersion : "0.2.0",
  optimizer: "cosmwasm/optimizer@sha256:7e0b9229c1a4118d0c9a2af2e7f5d95a91f264c26a2ce5681c779926e74d7f85",
  platform: "linux/amd64", artifact, wasmSha256: hash(wasm), bytes: wasm.length,
  gitRevision: execFileSync("git", ["rev-parse", "HEAD"], { cwd: root, encoding: "utf8" }).trim(),
  dirty: execFileSync("git", ["status", "--porcelain"], { cwd: root, encoding: "utf8" }).trim().length > 0,
  sourceDigest, sourceFiles,
};
writeFileSync(resolve(root, artifactDir, "release.json.tmp"), `${JSON.stringify(manifest, null, 2)}\n`);
renameSync(resolve(root, artifactDir, "release.json.tmp"), resolve(root, artifactDir, "release.json"));
console.log(`${relative(root, resolve(root, artifactDir, artifact))}: ${manifest.wasmSha256}`);
