# Mainnet Authority Plan

This document defines the recommended custody and governance model for the
mainnet launch of `token_release`.

## Core Constraint

The current program has a single on-chain `authority`. That one authority can
call:

- `initialize`
- `deposit_founder_allocation`
- `report_market_cap`
- `start_release`

Because these responsibilities are not separated in code, the safest mainnet
choice is to set `authority` to a multisig. If the team wants a separate
operator key for routine reporting, that requires a contract change before
mainnet.

## Recommended Mainnet Roles

| Role | Recommended Controller | Reason |
| --- | --- | --- |
| Deploy wallet | One-time cold or hardware-controlled signer | Used to publish the final program and hand off authority |
| Upgrade authority | Multisig or governance timelock | Protects against unilateral code changes |
| Program authority | Multisig | Controls release-critical instructions |
| Mint authority | Temporary multisig | Needed only until final supply minting and verification are complete |
| Freeze authority | Temporary multisig | Needed only until the technical team ATA is frozen and verified |

## Recommended Custody Model

- Minimum recommendation: `2-of-3` multisig
- Better for production teams: `3-of-5` multisig
- Keep signer devices separated across people and locations
- Do not leave upgrade, mint, or freeze authority on a single hot wallet

Suggested separation:

- One signer held by engineering
- One signer held by operations
- One signer held by founder / executive
- Optional additional signers held by legal, treasury, or an external custodian

## Mainnet Execution Sequence

1. Deploy the program from the designated deploy wallet.
2. Transfer program upgrade authority to the selected multisig immediately after deploy verification.
3. Create the mainnet mint with temporary `mint authority` and temporary `freeze authority`.
4. Mint the full token supply and verify total supply.
5. Create the technical team ATA, transfer `100,000,000` tokens, freeze that ATA, and verify the frozen state.
6. Disable the mint freeze authority after the technical team ATA freeze is confirmed.
7. Initialize the release program using the final mint and multisig-controlled program `authority`.
8. Deposit the founder allocation `300,000,000` into the program vault and verify vault balance.
9. Revoke mint authority after all supply, allocation, and vault checks pass.
10. Decide whether upgrade authority remains in multisig, moves to timelock governance, or is revoked permanently.

## Rotation And Revocation Policy

### Program authority

- Set to multisig before any production market-cap reporting begins
- Rotate signer set if any signer device, seed, or operator is suspected compromised
- Any rotation must be documented and signed off before the next tranche report

### Upgrade authority

- Keep under multisig at launch
- Re-evaluate after stable production operation and at least one full release cycle
- Preferred long-term options:
  - governance timelock
  - permanent revoke after final audit confidence

### Mint authority

- Revoke after:
  - total supply is minted
  - all allocations are verified
  - founder vault deposit is verified
- No additional minting should be possible afterward

### Freeze authority

- Keep only until the technical team ATA is frozen and verified
- Revoke immediately after verification
- Do not revoke before the frozen ATA check completes

## Go / No-Go Criteria

Do not approve mainnet launch unless all of the following are true:

- Program id, deploy keypair, and deployed address match
- Upgrade authority is transferred to the intended multisig or governance controller
- Mainnet mint address and decimals are final
- Technical team ATA is funded, frozen, and independently verified
- Freeze authority revoke transaction is confirmed
- Founder vault holds exactly `300,000,000 * 10^decimals`
- Mint authority revoke decision is executed or explicitly approved with written rationale
- `MAINNET_LAUNCH_PARAMETERS.md` has no unresolved custody-critical items

## Incident Response

### If deploy wallet is compromised before launch

- Stop launch
- Generate a new deploy path
- Reconfirm program id and authority plan

### If multisig signer is compromised

- Pause new release operations
- Rotate the signer set
- Re-verify all controlling authorities on chain

### If upgrade authority is incorrect on chain

- Treat as no-go
- Fix before any public launch announcement

### If the wrong mint authority or freeze authority is set

- Treat as no-go
- Recreate or remediate mint setup before distribution

## Current Status

The repository now has a validated Devnet reference:

- Program id: `2yE9Wk2HPWEop73zYsCxY3sxGjXd9zsRGhys6VLygDTt`
- Current Devnet authority wallet: `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`
- Real Devnet `initialize` tested successfully on `2026-06-01`

These values are operational references only. They are not a final mainnet
authority decision.
