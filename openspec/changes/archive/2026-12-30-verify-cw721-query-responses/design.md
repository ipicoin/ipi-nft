# Design

## Context

HTTP JSON already uses a fatal UTF-8 decoder. A second JSON document can arrive as base64 in the data field.

## Goals / Non-Goals

Preserve the object response and standard padded or unpadded base64. Keep deployment checks, contract messages and proof inputs unchanged.

## Decisions

Round-trip the encoded bytes and use fatal UTF-8 decoding before JSON parsing. Checking only parsed fields would allow silent substitution inside valid JSON. This follows the default decoding behavior of [CosmJS](https://github.com/cosmos/cosmjs/blob/ec55c660ad18cca4dec8d7ab637cce9c6b5588f7/packages/encoding/src/utf8.ts). Exercise [CW721 owner queries](https://github.com/public-awesome/cw-nfts/blob/b11876a65890cf9ee2201f768e81b0a00ae395e9/packages/cw721/src/query.rs) with a changed owner and a burn in the loopback release test.

## Risks / Trade-offs

Nonstandard encodings now fail explicitly. The response remains bounded by the existing REST limit. Local tests establish compatibility with the synthetic node, while live chain and hardware qualification remain separate.
