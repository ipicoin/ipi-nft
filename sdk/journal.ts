import { Rom } from "@ipi/rom";
import { hashHex } from "./core.js";

export function encode(value: unknown): string {
  return `${JSON.stringify(value, null, 2)}\n`;
}

// Persist only commitments. A retry rechecks the proof and recreates the exact output locally.
export function handoff(database: string, message: Uint8Array, output?: unknown) {
  const id = hashHex(message);
  const items = new Rom(database, "nft-handoffs");
  const initial = { request: id, output: null };
  const digest = output === undefined ? null : hashHex(Buffer.from(encode(output)));
  if (digest && database === ":memory:") return items.decide(id, initial, "bind", digest);
  const row = items.create(id, initial, "request");
  if (digest) items.action(id, row.revision, "bind", digest, "bind");
}

export function observe(database: string, chain: string, hash: string, height: string) {
  const id = hashHex(Buffer.from(JSON.stringify([chain, hash])));
  const observations = new Rom<{ chain: string; hash: string; height: string }>(database, "nft-observations");
  return observations.create(id, { chain, hash, height }, "observe").value;
}
