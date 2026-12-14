# Tasks

## 1. CLI deployment verification

- [x] 1.1 Recheck profile and current minter, document the distinction from token reads and cover valid, stale, malformed and legacy files in `npm run test:release`.

## 2. Reader verification

- [x] 2.1 Enforce immutable mint parties, reject ambiguous endpoints and cancel unread REST bodies. Cover each in `tests/client.test.ts`.

## 3. Integrated validation

- [x] 3.1 Run TypeScript checks, SDK and CLI tests, release integration and strict OpenSpec validation. Record results and limits.
