# Devnet Test Report

Date: `2026-06-01`

## Status

- Repository program id: `2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt`
- Program data address: `2RFyHP2XF7PkHb1LitWsjhWRNMhibycx3fGusATzfcae`
- Upgrade authority: `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`
- Deployment wallet: `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`
- Last deployed slot: `466399015`
- Source of truth remains:
  - `programs/token_release/src/lib.rs`
  - `Anchor.toml`
  - `target/deploy/token_release-keypair.json`

## Verified Environment

- `declare_id!` matches `Anchor.toml`
- `declare_id!` matches `target/deploy/token_release-keypair.json`
- WSL test entrypoint passes
- Local deployment rehearsal passes
- Devnet deployment is live under the current program id
- Devnet `program show` confirms the expected upgrade authority

## Real Devnet Initialize Run

The program was exercised with a real Devnet SPL mint and a real `initialize`
transaction.

- Test mint: `7P8YAFjWyvAM7hht82zXUfjS3QRQqsaHzoskSwqf8e3Y`
- Mint decimals: `6`
- Mint authority: `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`
- Freeze authority: none
- Initialize signature: `nqg3vzhabEoxFB6RA2sGHNx58Qm2YvztzSj4LFp5X9pWaKv1dFRzUd4SGsGHKJ4jSRu7btzJf9zC1ZxxBoFjTKa`
- Config PDA: `GvX4Hdu3EGuyMgowwrJwjKLNayUtBxJyLEd4UguembF5`
- Vault token account: `F7m6wCLvjtroszXwewnyLdZbWY7WTKFveDUUqbMq1sgW`
- Vault authority PDA: `81R8Y5cgFQpkecr2UXah2gcisGbQ2L3ByPJjzYswLxtz`
- Founder wallet recorded on chain: `GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG`
- Tech team wallet recorded on chain: `Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW`
- `show-config` result confirms:
  - `authority = 9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`
  - `next_tranche = 1`
  - `total_deposited = 0`
  - `total_released = 0`
  - `pending.observation_count = 0`

## Remaining Devnet Gaps

- Founder deposit flow has not yet been executed against this Devnet mint
- `report_market_cap` and `start_release` have not yet been exercised on Devnet
- The technical team permanent freeze path was not exercised in this run because the Devnet test mint was created without a freeze authority

## Operational Note

The Devnet `initialize` flow is now confirmed working end-to-end for the
current program id. For mainnet, the remaining blockers are governance choices,
final mint setup, and the custody-sensitive distribution steps documented in
`MAINNET_LAUNCH_PARAMETERS.md` and `MAINNET_AUTHORITY_PLAN.md`.
