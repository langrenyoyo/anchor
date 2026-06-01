# Solana Team Token Release Program

This Anchor program implements the locked founder-release part of the token
economy. The token itself should be an SPL Token mint. This program controls the
founder allocation vault.

## Token Economy

- Total supply: `1,000,000,000`
- Founder allocation: `30%`, released as 30 tranches
- Each founder tranche: `1%` of total supply, `10,000,000` tokens
- Technical team allocation: `10%`, held in the technical team wallet ATA and permanently frozen
- Operations team allocation: `5%`, not locked by this program
- DEX liquidity/community circulation: `55%`

## Release Formula

The initial liquid market cap is assumed to be `6,000 U`.

```text
tranche n target = 6,000 * 2^n U
n = 1..30
```

Examples:

```text
tranche 1  = 12,000 U
tranche 10 = 6,144,000 U
tranche 20 = 6,291,456,000 U
tranche 30 = 6,442,450,944,000 U
```

## Anti-Manipulation Rules

The program does not trust a single swap price. The authority should be a
multisig or oracle operator that reports a TWAP-based liquid market cap after
checking off-chain market data.

On chain, this program enforces:

- 7-day hold period after a tranche target is first reported
- at least 8 qualifying observations during the hold period
- at least 20 hours between observations
- 90-day minimum cooldown between release starts
- immediate founder tranche claim after release starts, with no 180-day linear vesting
- 1 tranche only, in strict order
- founder tokens stay in a PDA-controlled vault before release
- technical team tokens stay in the technical team wallet ATA, frozen with SPL Token freeze authority, then the freeze authority is disabled

Recommended off-chain reporting requirements:

- Use 7-day TWAP instead of spot price
- Require minimum DEX liquidity depth
- Require minimum trading volume
- Reject one-block or one-pool price spikes
- Use a multisig for `authority`

## Workflow

1. Create the SPL Token mint with `1,000,000,000` total supply.
2. Transfer `100,000,000` technical team tokens to the technical team wallet ATA.
3. Freeze the technical team ATA, verify it is frozen, then disable the mint freeze authority so the account can never be thawed.
4. Initialize this program with the mint, founder wallet, and technical team wallet. The technical team wallet is recorded for allocation metadata only; there is no technical team claim instruction.
5. Call `deposit_founder_allocation` to transfer `300,000,000` locked founder tokens to the program vault.
6. When a tranche target is met, call `report_market_cap`.
7. After at least 8 qualifying observations over the 7-day hold period, call `start_release`.
8. The founder wallet calls `claim_founder`.

## Build

```bash
bash scripts/build.sh
```

The default build currently produces the on-chain program binary and skips IDL
generation. This keeps the local toolchain path reproducible while the IDL flow
is still being stabilized.

## Checks

```bash
bash scripts/verify-config.sh
bash scripts/test.sh
```

You can run the same entry points through Anchor:

```bash
anchor run config_check
anchor run test
```

On Windows, use the WSL-backed test entrypoint instead of trying to run the
toolchain natively in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\test-wsl.ps1
```

Inside an Ubuntu WSL shell, the equivalent command is:

```bash
bash scripts/test-wsl.sh
```

The WSL scripts discover the repository root from their own location, so they
do not rely on a hard-coded `/mnt/...` path.

## Localnet Deploy

In one terminal, run:

```bash
bash scripts/local-validator.sh
```

In another terminal, run:

```bash
bash scripts/deploy-local.sh
```

The localnet scripts keep generated keys under `.localnet/` and do not overwrite
your default Solana wallet file.

For a full local deployment rehearsal that builds the program, starts a fresh
validator, deploys the `.so`, and verifies the deployed program metadata:

```bash
bash scripts/rehearse-local-deploy.sh
```

On Windows, run the same rehearsal through WSL:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\rehearse-local-deploy.ps1
```

Deployment rehearsal now also checks that `target/deploy/token_release-keypair.json`
matches the program `declare_id!`. If those values differ, the rehearsal stops
before deploy because the program would otherwise be published under the wrong
address.

The current program id is:

```text
2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt
```

It is set in both `Anchor.toml` and `declare_id!`.

## Devnet CLI

For direct Devnet interaction from WSL:

```bash
bash scripts/devnet-cli.sh show-config --mint <MINT_ADDRESS>
bash scripts/devnet-cli.sh initialize --mint <MINT_ADDRESS>
bash scripts/devnet-cli.sh deposit-founder-allocation --mint <MINT_ADDRESS>
```

On Windows:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\devnet-cli.ps1 show-config --mint <MINT_ADDRESS>
```

The CLI uses `/root/.config/solana/id.json` by default and targets Devnet
unless `--rpc-url` or `--keypair` is overridden.

For mainnet preparation, fill out
`MAINNET_LAUNCH_PARAMETERS.md` before final launch approval.

See `DEPLOYMENT_CHECKLIST.md` for the technical team permanent freeze steps and
the founder vault deployment checks.
