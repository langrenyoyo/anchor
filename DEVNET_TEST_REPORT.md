# Devnet Test Report

Date: `2026-06-01`

## Status

- Repository program id: `2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt`
- Source of truth:
  - `programs/token_release/src/lib.rs`
  - `Anchor.toml`
  - `target/deploy/token_release-keypair.json`
- Current repo state is internally consistent.

## Important Note

This file previously documented a Devnet deployment under a different program id.
The repository has now been intentionally switched to:

```text
2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt
```

That means any earlier Devnet deployment records tied to the old program id
should be treated as historical only and not as the current deployment target.

## What Is Verified Now

- `declare_id!` matches `Anchor.toml`
- `declare_id!` matches `target/deploy/token_release-keypair.json`
- WSL test entrypoint passes
- Local deployment rehearsal uses the same program keypair and blocks on mismatch

## What Is Not Yet Re-Verified

- A fresh Devnet deployment for `2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt`
- Devnet `program show` output for the new program id
- Devnet-side upgrade authority confirmation for the new program id

## Required Next Step

Before treating Devnet as current again, rerun deployment and verification
against the new program id and record:

- deploy command used
- resulting `Program Id`
- `solana program show` output
- upgrade authority
- deployment wallet
- slot / balance changes if needed
