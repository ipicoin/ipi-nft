# Design

## Context

The SDK and CLI load a sibling Node package. The Rust host compiles local decisions and stores optional journal records. Physical v2, Digital and the lookup preview have their own contract checks.

## Goals / Non-Goals

Explain how to build and verify each part from a clean checkout. Preserve the Rust ABI, proof format, unsigned message semantics and hardware qualification criteria.

## Decisions

Keep installation steps in the root guide and link to it from contributor and OpenSpec guidance. This keeps the host toolchain distinct from the contract optimizer and avoids duplicating setup commands. Update each capability's evidence map while preserving its existing requirements and scenarios.

## Risks / Trade-offs

An isolated build can lack the local client or executable. Check both the documented CLI example and the test for an unavailable host. Simulated chips and local Wasm cannot validate real hardware or network state, so identify those limits in the verification record.
