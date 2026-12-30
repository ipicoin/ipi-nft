## ADDED Requirements

### Requirement: Decode smart query responses losslessly

The SDK in `sdk/client.ts` SHALL accept a JSON object or a standard base64 representation of a UTF-8 JSON object in smart query responses. It SHALL reject damaged base64 and invalid UTF-8 before using response fields. Reader tests in `tests/client.test.ts` exercise both forms.

#### Scenario: An encoded response is damaged

- **WHEN** a node supplies invalid UTF-8 in encoded JSON or extra non-base64 characters
- **THEN** the query fails without returning a replacement value

#### Scenario: Ownership changes after mint

- **WHEN** the current CW721 owner differs from the original owner
- **THEN** token lookup reports the current owner and preserves the initial owner
- **AND** after burn the lookup returns a null owner without requesting an active CW721 token
