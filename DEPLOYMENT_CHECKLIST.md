# Deployment Checklist

This checklist captures the token distribution steps that must happen outside
the Anchor program, plus the program setup steps for the founder release vault.

Before final launch sign-off, also complete `MAINNET_LAUNCH_PARAMETERS.md` and
`MAINNET_AUTHORITY_PLAN.md`.

## Addresses To Confirm

- Mint: `<MINT_ADDRESS>`
- Mint authority: `<MINT_AUTHORITY>`
- Freeze authority: `<FREEZE_AUTHORITY>`
- Founder wallet: `GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG`
- Technical team wallet: `Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW`
- Operations wallet: `JAjVr2XMDsRz28Hiz6bNtfsqGwH7BU6RQK8AwgzN1KnQ`
- Program id: `<PROGRAM_ID>`

## Token Allocation

- Total supply: `1,000,000,000`
- Founder allocation: `300,000,000`, locked in the program PDA vault
- Technical team allocation: `100,000,000`, held in the technical team ATA and permanently frozen
- Operations allocation: `50,000,000`, not locked by this program
- Circulation/liquidity/community allocation: `550,000,000`

## Technical Team Permanent Freeze

The technical team tokens are not locked by the Anchor program. They must be
sent to the technical team associated token account, frozen, verified, and then
made permanently frozen by disabling the mint freeze authority.

Important precondition:

- The mint must be created with a temporary freeze authority.
- If the mint is created with no freeze authority, this permanent-freeze flow cannot be executed.

Run this order exactly:

```bash
spl-token create-account <MINT_ADDRESS> --owner <TECH_TEAM_WALLET>
spl-token transfer <MINT_ADDRESS> 100000000 <TECH_TEAM_TOKEN_ACCOUNT> --fund-recipient
spl-token freeze <TECH_TEAM_TOKEN_ACCOUNT> --freeze-authority <FREEZE_AUTHORITY_KEYPAIR>
spl-token account-info <TECH_TEAM_TOKEN_ACCOUNT>
spl-token authorize <MINT_ADDRESS> freeze --disable --owner <FREEZE_AUTHORITY_KEYPAIR>
spl-token mint-info <MINT_ADDRESS>
```

Required verification:

- The technical team token account owner is `<TECH_TEAM_WALLET>`.
- The technical team token account mint is `<MINT_ADDRESS>`.
- The technical team token account balance is `100,000,000`.
- The technical team token account state is `Frozen`.
- The mint freeze authority is disabled / none.

Do not disable freeze authority before the technical team token account is
frozen. Once disabled, the frozen account can never be thawed and no other
account can be frozen.

## Founder Release Program Setup

Before deployment:

- Confirm the program id in `Anchor.toml` matches `declare_id!` in
  `programs/token_release/src/lib.rs`.
- Confirm `target/deploy/token_release-keypair.json` resolves to the same
  program id before any deploy or rehearsal step.
- Run `bash scripts/verify-config.sh`.
- Rebuild the program from a pinned toolchain before deployment.
- On Windows hosts, prefer running verification and tests through WSL with
  `powershell -ExecutionPolicy Bypass -File .\scripts\test-wsl.ps1`.
- Before devnet/mainnet steps, run a local deployment rehearsal with
  `powershell -ExecutionPolicy Bypass -File .\scripts\rehearse-local-deploy.ps1`
  or `bash scripts/rehearse-local-deploy.sh`.
- If your release process depends on an IDL artifact, generate and review that
  artifact separately because the default local build currently skips IDL output.

Program workflow:

```bash
anchor build
anchor deploy
```

After deployment, initialize the release config with:

- Mint: `<MINT_ADDRESS>`
- Founder wallet: `GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG`
- Technical team wallet: `Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW` metadata only

Then deposit only the founder allocation into the program vault:

```text
deposit_founder_allocation amount: 300,000,000
```

## Release Operation Checks

For every founder tranche:

- Report only tranche `next_tranche`.
- Use the target formula `6000 * 2^n`.
- Collect at least 8 qualifying observations.
- Keep at least 20 hours between observations.
- Cover at least 7 days from first observation to latest observation.
- Start release within 24 hours of the latest observation.
- Keep at least 90 days between release starts.
- Founder claims `10,000,000` tokens for the tranche.

## Final Pre-Mainnet Checks

- Run unit tests with `cargo test --quiet`.
- Run Anchor integration tests once available.
- Confirm no technical team claim instruction exists in the IDL.
- Confirm the program vault holds exactly `300,000,000` founder tokens after deposit.
- Confirm the frozen technical team ATA holds exactly `100,000,000` tokens.
- Confirm mint freeze authority is disabled after the technical team ATA is frozen.
