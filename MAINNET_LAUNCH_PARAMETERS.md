# Mainnet Launch Parameters

This file is the source-of-truth checklist for values that must be finalized
before mainnet launch.

Update each `Status` to one of:

- `confirmed`
- `pending`
- `blocked`

Known values below are pre-filled from the current repository state and the
validated Devnet run on `2026-06-01`. Mainnet-only values stay `pending` until
they are explicitly chosen.

## Program

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| Program id | `2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt` | confirmed | Matches `declare_id!`, `Anchor.toml`, and deploy keypair |
| Mainnet deploy wallet | `<MAINNET_DEPLOY_WALLET>` | pending | Current validated Devnet deploy wallet is `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4` |
| Upgrade authority | `<UPGRADE_AUTHORITY>` | pending | Current Devnet upgrade authority is `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`; recommend multisig on mainnet |
| Authority | `<AUTHORITY>` | pending | Current Devnet initialize authority is `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`; this key controls `initialize`, `deposit_founder_allocation`, `report_market_cap`, `start_release` |
| Final upgrade policy | `<multisig / time-lock / revoke>` | pending | Finalize using `MAINNET_AUTHORITY_PLAN.md` before launch |

## Token Mint

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| Mint address | `<MINT_ADDRESS>` | pending | Must be final before `initialize` |
| Mint decimals | `<MINT_DECIMALS>` | pending | Critical because release amounts scale by mint decimals; Devnet `initialize` was validated with a `6` decimal mint |
| Mint authority | `<MINT_AUTHORITY>` | pending | Decide whether and when to revoke; Devnet test mint authority was `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4` |
| Freeze authority | `<FREEZE_AUTHORITY>` | pending | Needed for technical team ATA freeze flow; do not create the mainnet mint without a temporary freeze authority if that flow is required |
| Mint authority revoke plan | `<DATE / STEP>` | pending | Recommended after full distribution validation |
| Freeze authority revoke plan | `<DATE / STEP>` | pending | Only after technical team ATA is frozen and verified |

## Team Wallets

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| Founder wallet | `GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG` | confirmed | Receives founder claims |
| Technical team wallet | `Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW` | confirmed | Metadata only in program; tokens stay in frozen ATA |
| Operations wallet | `JAjVr2XMDsRz28Hiz6bNtfsqGwH7BU6RQK8AwgzN1KnQ` | confirmed | Not locked by this program |
| Technical team ATA | `<TECH_TEAM_ATA>` | pending | Must be created, funded, frozen, and verified |
| Founder source token account | `<FOUNDER_SOURCE_ATA>` | pending | Must hold founder allocation before deposit |
| Founder receiving token account | `<FOUNDER_RECEIVE_ATA>` | pending | Claim destination ATA |

## Distribution

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| Total supply | `1,000,000,000` | confirmed | Off-chain mint setup must match |
| Founder allocation | `300,000,000` | confirmed | Deposited into PDA vault |
| Technical team allocation | `100,000,000` | confirmed | Outside program, frozen in ATA |
| Operations allocation | `50,000,000` | confirmed | Outside program |
| Circulation/community allocation | `550,000,000` | confirmed | Outside program |
| Founder deposit transaction | `<SIGNATURE>` | pending | Record after mainnet execution |
| Technical team freeze transaction | `<SIGNATURE>` | pending | Record after ATA freeze |
| Freeze authority disable transaction | `<SIGNATURE>` | pending | Record after verification |

## Release Logic

These are current on-chain constants and require redeploy to change.

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| Founder tranches | `30` | confirmed | Hard-coded |
| Founder tranche size | `10,000,000` | confirmed | Hard-coded before mint decimal scaling |
| Base market cap | `6,000` | confirmed | Target formula base |
| Target formula | `6000 * 2^n` | confirmed | `n = 1..30` |
| Hold period | `7 days` | confirmed | Hard-coded |
| Fresh report window | `24 hours` | confirmed | Hard-coded |
| Minimum observation interval | `20 hours` | confirmed | Hard-coded |
| Required observations | `8` | confirmed | Hard-coded |
| Cooldown between releases | `90 days` | confirmed | Hard-coded |

## Off-Chain Operations

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| TWAP data source | `<DATA_SOURCE>` | pending | Must be documented before launch |
| Accepted trading venues | `<DEX / CEX LIST>` | pending | Define which markets count |
| Minimum liquidity threshold | `<USD VALUE>` | pending | Needed to resist manipulation |
| Minimum volume threshold | `<USD VALUE>` | pending | Needed to resist manipulation |
| Market-cap report operator | `<OPERATOR / MULTISIG>` | pending | Should not be a single hot wallet |
| Abnormal price rejection rules | `<RULES>` | pending | Example: ignore one-pool spikes |
| Observation recording SOP | `<LINK / DOC>` | pending | Who reports, how often, evidence format |
| Emergency response contact | `<TEAM / OWNER>` | pending | For authority or upgrade incidents |

## Environment

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| Anchor version | `0.30.1` | confirmed | From `Anchor.toml` |
| Solana CLI version | `1.18.26` | confirmed | Current validated toolchain |
| Mainnet RPC endpoint | `<MAINNET_RPC_URL>` | pending | Prefer stable paid RPC for deployment |
| Mainnet verifier RPC endpoint | `<SECONDARY_RPC_URL>` | pending | Recommended independent verification path |
| IDL generation requirement | `<yes / no>` | pending | Current default build skips IDL |

## Validated Devnet Reference

These values are not mainnet launch values, but they are confirmed from a real
Devnet execution on `2026-06-01` and can be used as an operator reference.

| Item | Current Value | Status | Notes |
| --- | --- | --- | --- |
| Devnet deploy / authority wallet | `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4` | confirmed | Also current Devnet upgrade authority |
| Devnet program data address | `2RFyHP2XF7PkHb1LitWsjhWRNMhibycx3fGusATzfcae` | confirmed | From `solana program show` |
| Devnet last deployed slot | `466399015` | confirmed | From `solana program show` |
| Devnet test mint | `7P8YAFjWyvAM7hht82zXUfjS3QRQqsaHzoskSwqf8e3Y` | confirmed | SPL Token mint used for real `initialize` test |
| Devnet test mint decimals | `6` | confirmed | Recorded on chain |
| Devnet initialize signature | `nqg3vzhabEoxFB6RA2sGHNx58Qm2YvztzSj4LFp5X9pWaKv1dFRzUd4SGsGHKJ4jSRu7btzJf9zC1ZxxBoFjTKa` | confirmed | Finalized |
| Devnet config PDA | `GvX4Hdu3EGuyMgowwrJwjKLNayUtBxJyLEd4UguembF5` | confirmed | Derived from mint and program id |
| Devnet vault token account | `F7m6wCLvjtroszXwewnyLdZbWY7WTKFveDUUqbMq1sgW` | confirmed | Created during `initialize` |
| Devnet vault authority PDA | `81R8Y5cgFQpkecr2UXah2gcisGbQ2L3ByPJjzYswLxtz` | confirmed | Derived from config PDA |

## Required Evidence Before Launch

- `scripts/verify-config.sh` output saved
- `scripts/test-wsl.ps1` output saved
- local deployment rehearsal result saved
- mainnet deploy command and resulting signature saved
- `solana program show <PROGRAM_ID>` output saved
- technical team ATA `account-info` output saved
- mint `mint-info` output saved
- proof that founder vault balance matches expected amount
- signed approval for authority / upgrade / freeze / mint governance choices

## Go / No-Go

Do not launch until all `pending` or `blocked` items that affect custody,
mint control, upgrade control, and founder deposit are resolved.
