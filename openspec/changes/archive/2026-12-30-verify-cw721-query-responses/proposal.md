# Verify CW721 query responses

## Why

Node can silently replace invalid UTF-8 bytes or ignore stray characters in base64. A damaged query response should stop an owner lookup before its fields are used.

## What Changes

Check encoded smart responses before parsing JSON. Cover ownership after transfer and burn in the release simulation. Separate the historical launch notes from current Studio instructions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `reader-authentication` requires lossless decoding of encoded smart responses.

## Impact

The SDK and unsigned CLI still support REST objects and standard base64. The contract, hardware protocol, ABI and dependencies stay unchanged.
