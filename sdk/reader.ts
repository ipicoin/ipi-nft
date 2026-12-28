import { decide } from "@ipi/rom";

export function reader(action: string, input: unknown) {
  const result = decide<{ error: string | null }>("nft-readers", { error: null }, action, input);
  if (result.error) throw new Error(result.error);
}

export function transaction(tx: Record<string, unknown>, expected: string): string {
  const code = typeof tx.code === "number" || typeof tx.code === "string" ? String(tx.code) : "invalid";
  reader("transaction", { expected, code, hash: tx.txhash ?? null, height: tx.height ?? null, mint: false });
  return tx.height as string;
}

export function checkManifest(raw: Record<string, unknown>, chain: string, wasm: unknown) {
  const keys = ["schemaVersion", "profile", "proofProtocol", "contractVersion"];
  const fields = Object.fromEntries(keys.filter(k => Object.hasOwn(raw, k)).map(k => [k, JSON.stringify(raw[k])]));
  reader("manifest", { chain, wasm, fields });
}
