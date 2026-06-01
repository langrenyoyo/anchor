# Test Report

Date: `2026-06-01`

## Scope

- Rust unit tests
- Anchor/SBF build
- integration tests with `solana-program-test`
- config consistency checks
- local deployment rehearsal guardrails

## Current Program Identity

- Program id: `2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt`
- Program binary: `target/deploy/token_release.so`
- Program keypair: `target/deploy/token_release-keypair.json`

Verified alignment:

- `declare_id!` in `programs/token_release/src/lib.rs`
- `[programs.localnet]` in `Anchor.toml`
- `[programs.devnet]` in `Anchor.toml`
- deploy keypair pubkey

## Latest Verification

Command:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\test-wsl.ps1
```

Result:

```text
config check: passed
unit tests: 8/8 passed
integration tests: 2/2 passed
build: passed
```

## Notes

- The repository was intentionally moved from the old program id to
  `2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt`.
- Historical reports or deployment records that mention the previous program id
  should not be treated as current configuration.
- Build/test still emits Anchor/Solana `unexpected cfg` warnings, but they do
  not currently block compilation or tests.

## Current Conclusion

The local test environment is complete and the repository configuration is now
consistent with the chosen deploy keypair. The next meaningful step is a fresh
Devnet deployment and verification under program id
`2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt`.
