use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
use solana_program_test::ProgramTest;
use solana_sdk::{
    account::ReadableAccount,
    clock::Clock,
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use spl_token::state::Account as SplTokenAccount;
use spl_token::state::Mint as SplMint;
use spl_token::solana_program::program_pack::Pack;
use token_release::{accounts, instruction, ReleaseConfig, ReleaseSchedule};

const DECIMALS: u8 = 0;
const FOUNDER_ALLOCATION: u64 = 300_000_000;
const FOUNDER_TRANCHE: u64 = 10_000_000;
const TARGET_TRANCHE_1: u64 = 12_000;
const SECONDS_PER_OBSERVATION: i64 = 24 * 60 * 60 + 1;

#[tokio::test]
async fn full_founder_release_instruction_flow() {
    let program_id = token_release::id();
    let bpf_out_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/deploy")
        .canonicalize()
        .unwrap();
    std::env::set_var("BPF_OUT_DIR", bpf_out_dir);
    let mut program_test = ProgramTest::new(
        "token_release",
        program_id,
        None,
    );
    program_test.prefer_bpf(true);

    let mint = Keypair::new();
    let authority = Keypair::new();
    let founder = Keypair::new();
    let tech_team = Keypair::new();
    let authority_token_account = Keypair::new();
    let founder_token_account = Keypair::new();

    let (config, _) = Pubkey::find_program_address(
        &[b"config", mint.pubkey().as_ref()],
        &program_id,
    );
    let (vault_authority, _) = Pubkey::find_program_address(
        &[b"vault_authority", config.as_ref()],
        &program_id,
    );

    let mut context = program_test.start_with_context().await;
    fund_wallets(
        &mut context,
        &[&authority, &founder],
        10_000_000_000,
    )
    .await;

    create_mint(
        &mut context,
        &mint,
        &authority.pubkey(),
        DECIMALS,
    )
    .await;
    create_token_account(
        &mut context,
        &authority_token_account,
        &mint.pubkey(),
        &authority.pubkey(),
    )
    .await;
    create_token_account(
        &mut context,
        &founder_token_account,
        &mint.pubkey(),
        &founder.pubkey(),
    )
    .await;
    mint_to(
        &mut context,
        &mint.pubkey(),
        &authority_token_account.pubkey(),
        &authority,
        FOUNDER_ALLOCATION,
    )
    .await;

    let vault = Keypair::new();
    send_anchor_ix(
        &mut context,
        Instruction {
            program_id,
            accounts: accounts::Initialize {
                authority: authority.pubkey(),
                mint: mint.pubkey(),
                founder_wallet: founder.pubkey(),
                tech_team_wallet: tech_team.pubkey(),
                config,
                vault_authority,
                vault: vault.pubkey(),
                token_program: spl_token::id(),
                system_program: solana_sdk::system_program::id(),
                rent: solana_sdk::sysvar::rent::id(),
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        },
        &[&authority, &vault],
    )
    .await;

    send_anchor_ix(
        &mut context,
        Instruction {
            program_id,
            accounts: accounts::DepositFounderAllocation {
                authority: authority.pubkey(),
                config,
                vault: vault.pubkey(),
                source_token_account: authority_token_account.pubkey(),
                token_program: spl_token::id(),
            }
            .to_account_metas(None),
            data: instruction::DepositFounderAllocation {}.data(),
        },
        &[&authority],
    )
    .await;

    assert_eq!(
        token_account_amount(&mut context, vault.pubkey()).await,
        FOUNDER_ALLOCATION
    );
    assert_eq!(
        token_account_amount(&mut context, authority_token_account.pubkey()).await,
        0
    );

    for observation in 0..8 {
        if observation > 0 {
            advance_clock(&mut context, SECONDS_PER_OBSERVATION).await;
        }
        send_anchor_ix(
            &mut context,
            Instruction {
                program_id,
                accounts: accounts::ReportMarketCap {
                    authority: authority.pubkey(),
                    config,
                }
                .to_account_metas(None),
                data: instruction::ReportMarketCap {
                    tranche: 1,
                    twap_market_cap_usd: TARGET_TRANCHE_1,
                }
                .data(),
            },
            &[&authority],
        )
        .await;
    }

    let (schedule, _) = Pubkey::find_program_address(
        &[b"schedule", config.as_ref(), &[1]],
        &program_id,
    );
    send_anchor_ix(
        &mut context,
        Instruction {
            program_id,
            accounts: accounts::StartRelease {
                authority: authority.pubkey(),
                config,
                schedule,
                system_program: solana_sdk::system_program::id(),
            }
            .to_account_metas(None),
            data: instruction::StartRelease {}.data(),
        },
        &[&authority],
    )
    .await;

    let config_state = read_anchor_account::<ReleaseConfig>(&mut context, config).await;
    assert_eq!(config_state.next_tranche, 2);
    assert_eq!(config_state.total_deposited, FOUNDER_ALLOCATION);
    assert_eq!(config_state.total_released, 0);

    let schedule_state = read_anchor_account::<ReleaseSchedule>(&mut context, schedule).await;
    assert_eq!(schedule_state.tranche, 1);
    assert_eq!(schedule_state.founder_amount, FOUNDER_TRANCHE);
    assert_eq!(schedule_state.founder_claimed, 0);

    send_anchor_ix(
        &mut context,
        Instruction {
            program_id,
            accounts: accounts::ClaimFounder {
                founder_wallet: founder.pubkey(),
                config,
                vault_authority,
                vault: vault.pubkey(),
                schedule,
                founder_token_account: founder_token_account.pubkey(),
                token_program: spl_token::id(),
            }
            .to_account_metas(None),
            data: instruction::ClaimFounder {}.data(),
        },
        &[&founder],
    )
    .await;

    assert_eq!(
        token_account_amount(&mut context, founder_token_account.pubkey()).await,
        FOUNDER_TRANCHE
    );
    assert_eq!(
        token_account_amount(&mut context, vault.pubkey()).await,
        FOUNDER_ALLOCATION - FOUNDER_TRANCHE
    );

    let config_state = read_anchor_account::<ReleaseConfig>(&mut context, config).await;
    assert_eq!(config_state.total_released, FOUNDER_TRANCHE);
    let schedule_state = read_anchor_account::<ReleaseSchedule>(&mut context, schedule).await;
    assert_eq!(schedule_state.founder_claimed, FOUNDER_TRANCHE);
}

#[tokio::test]
async fn instruction_guards_reject_invalid_flows() {
    let program_id = token_release::id();
    let bpf_out_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/deploy")
        .canonicalize()
        .unwrap();
    std::env::set_var("BPF_OUT_DIR", bpf_out_dir);
    let mut program_test = ProgramTest::new("token_release", program_id, None);
    program_test.prefer_bpf(true);

    let mint = Keypair::new();
    let authority = Keypair::new();
    let founder = Keypair::new();
    let attacker = Keypair::new();
    let tech_team = Keypair::new();
    let authority_token_account = Keypair::new();
    let founder_token_account = Keypair::new();
    let vault = Keypair::new();

    let (config, _) = Pubkey::find_program_address(
        &[b"config", mint.pubkey().as_ref()],
        &program_id,
    );
    let (vault_authority, _) = Pubkey::find_program_address(
        &[b"vault_authority", config.as_ref()],
        &program_id,
    );

    let mut context = program_test.start_with_context().await;
    fund_wallets(&mut context, &[&authority, &founder, &attacker], 10_000_000_000).await;
    create_mint(&mut context, &mint, &authority.pubkey(), DECIMALS).await;
    create_token_account(
        &mut context,
        &authority_token_account,
        &mint.pubkey(),
        &authority.pubkey(),
    )
    .await;
    create_token_account(
        &mut context,
        &founder_token_account,
        &mint.pubkey(),
        &founder.pubkey(),
    )
    .await;
    mint_to(
        &mut context,
        &mint.pubkey(),
        &authority_token_account.pubkey(),
        &authority,
        FOUNDER_ALLOCATION,
    )
    .await;

    send_anchor_ix(
        &mut context,
        Instruction {
            program_id,
            accounts: accounts::Initialize {
                authority: authority.pubkey(),
                mint: mint.pubkey(),
                founder_wallet: founder.pubkey(),
                tech_team_wallet: tech_team.pubkey(),
                config,
                vault_authority,
                vault: vault.pubkey(),
                token_program: spl_token::id(),
                system_program: solana_sdk::system_program::id(),
                rent: solana_sdk::sysvar::rent::id(),
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        },
        &[&authority, &vault],
    )
    .await;

    send_anchor_ix(
        &mut context,
        Instruction {
            program_id,
            accounts: accounts::DepositFounderAllocation {
                authority: authority.pubkey(),
                config,
                vault: vault.pubkey(),
                source_token_account: authority_token_account.pubkey(),
                token_program: spl_token::id(),
            }
            .to_account_metas(None),
            data: instruction::DepositFounderAllocation {}.data(),
        },
        &[&authority],
    )
    .await;

    assert!(
        send_anchor_ix_result(
            &mut context,
            Instruction {
                program_id,
                accounts: accounts::ReportMarketCap {
                    authority: attacker.pubkey(),
                    config,
                }
                .to_account_metas(None),
                data: instruction::ReportMarketCap {
                    tranche: 1,
                    twap_market_cap_usd: TARGET_TRANCHE_1,
                }
                .data(),
            },
            &[&attacker],
        )
        .await
        .is_err()
    );

    assert!(
        send_anchor_ix_result(
            &mut context,
            Instruction {
                program_id,
                accounts: accounts::ReportMarketCap {
                    authority: authority.pubkey(),
                    config,
                }
                .to_account_metas(None),
                data: instruction::ReportMarketCap {
                    tranche: 1,
                    twap_market_cap_usd: TARGET_TRANCHE_1 - 1,
                }
                .data(),
            },
            &[&authority],
        )
        .await
        .is_err()
    );

    let (schedule, _) = Pubkey::find_program_address(
        &[b"schedule", config.as_ref(), &[1]],
        &program_id,
    );
    assert!(
        send_anchor_ix_result(
            &mut context,
            Instruction {
                program_id,
                accounts: accounts::StartRelease {
                    authority: authority.pubkey(),
                    config,
                    schedule,
                    system_program: solana_sdk::system_program::id(),
                }
                .to_account_metas(None),
                data: instruction::StartRelease {}.data(),
            },
            &[&authority],
        )
        .await
        .is_err()
    );

    for observation in 0..8 {
        if observation > 0 {
            advance_clock(&mut context, SECONDS_PER_OBSERVATION).await;
        }
        send_anchor_ix(
            &mut context,
            Instruction {
                program_id,
                accounts: accounts::ReportMarketCap {
                    authority: authority.pubkey(),
                    config,
                }
                .to_account_metas(None),
                data: instruction::ReportMarketCap {
                    tranche: 1,
                    twap_market_cap_usd: TARGET_TRANCHE_1,
                }
                .data(),
            },
            &[&authority],
        )
        .await;
    }

    send_anchor_ix(
        &mut context,
        Instruction {
            program_id,
            accounts: accounts::StartRelease {
                authority: authority.pubkey(),
                config,
                schedule,
                system_program: solana_sdk::system_program::id(),
            }
            .to_account_metas(None),
            data: instruction::StartRelease {}.data(),
        },
        &[&authority],
    )
    .await;

    let claim_ix = || Instruction {
        program_id,
        accounts: accounts::ClaimFounder {
            founder_wallet: founder.pubkey(),
            config,
            vault_authority,
            vault: vault.pubkey(),
            schedule,
            founder_token_account: founder_token_account.pubkey(),
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
        data: instruction::ClaimFounder {}.data(),
    };
    send_anchor_ix(&mut context, claim_ix(), &[&founder]).await;
    advance_clock(&mut context, 1).await;
    assert!(
        send_anchor_ix_result(&mut context, claim_ix(), &[&founder])
            .await
            .is_err()
    );
}

async fn advance_clock(
    context: &mut solana_program_test::ProgramTestContext,
    seconds: i64,
) {
    let root_slot = context.banks_client.get_root_slot().await.unwrap();
    context.warp_to_slot(root_slot + 1).unwrap();

    let mut clock = context.banks_client.get_sysvar::<Clock>().await.unwrap();
    clock.unix_timestamp = clock.unix_timestamp.saturating_add(seconds);
    clock.slot = clock.slot.saturating_add(1);
    context.set_sysvar(&clock);
}

async fn fund_wallets(
    context: &mut solana_program_test::ProgramTestContext,
    wallets: &[&Keypair],
    lamports: u64,
) {
    for wallet in wallets {
        let ix = system_instruction::transfer(
            &context.payer.pubkey(),
            &wallet.pubkey(),
            lamports,
        );
        send_transaction(context, vec![ix], &[]).await;
    }
}

async fn create_mint(
    context: &mut solana_program_test::ProgramTestContext,
    mint: &Keypair,
    mint_authority: &Pubkey,
    decimals: u8,
) {
    let rent = context.banks_client.get_rent().await.unwrap();
    let space = SplMint::LEN;
    let lamports = rent.minimum_balance(space);
    let ixs = vec![
        system_instruction::create_account(
            &context.payer.pubkey(),
            &mint.pubkey(),
            lamports,
            space as u64,
            &spl_token::id(),
        ),
        spl_token::instruction::initialize_mint(
            &spl_token::id(),
            &mint.pubkey(),
            mint_authority,
            None,
            decimals,
        )
        .unwrap(),
    ];
    send_transaction(context, ixs, &[mint]).await;
}

async fn create_token_account(
    context: &mut solana_program_test::ProgramTestContext,
    token_account: &Keypair,
    mint: &Pubkey,
    owner: &Pubkey,
) {
    let rent = context.banks_client.get_rent().await.unwrap();
    let space = SplTokenAccount::LEN;
    let lamports = rent.minimum_balance(space);
    let ixs = vec![
        system_instruction::create_account(
            &context.payer.pubkey(),
            &token_account.pubkey(),
            lamports,
            space as u64,
            &spl_token::id(),
        ),
        spl_token::instruction::initialize_account(
            &spl_token::id(),
            &token_account.pubkey(),
            mint,
            owner,
        )
        .unwrap(),
    ];
    send_transaction(context, ixs, &[token_account]).await;
}

async fn mint_to(
    context: &mut solana_program_test::ProgramTestContext,
    mint: &Pubkey,
    destination: &Pubkey,
    authority: &Keypair,
    amount: u64,
) {
    let ix = spl_token::instruction::mint_to(
        &spl_token::id(),
        mint,
        destination,
        &authority.pubkey(),
        &[],
        amount,
    )
    .unwrap();
    send_transaction(context, vec![ix], &[authority]).await;
}

async fn send_anchor_ix(
    context: &mut solana_program_test::ProgramTestContext,
    ix: Instruction,
    signers: &[&Keypair],
) {
    send_transaction(context, vec![ix], signers).await;
}

async fn send_anchor_ix_result(
    context: &mut solana_program_test::ProgramTestContext,
    ix: Instruction,
    signers: &[&Keypair],
) -> Result<(), solana_program_test::BanksClientError> {
    send_transaction_result(context, vec![ix], signers).await
}

async fn send_transaction(
    context: &mut solana_program_test::ProgramTestContext,
    ixs: Vec<Instruction>,
    signers: &[&Keypair],
) {
    send_transaction_result(context, ixs, signers).await.unwrap();
}

async fn send_transaction_result(
    context: &mut solana_program_test::ProgramTestContext,
    ixs: Vec<Instruction>,
    signers: &[&Keypair],
) -> Result<(), solana_program_test::BanksClientError> {
    let mut all_signers = vec![&context.payer];
    all_signers.extend_from_slice(signers);
    let tx = Transaction::new_signed_with_payer(
        &ixs,
        Some(&context.payer.pubkey()),
        &all_signers,
        context.last_blockhash,
    );
    context.banks_client.process_transaction(tx).await
}

async fn token_account_amount(
    context: &mut solana_program_test::ProgramTestContext,
    address: Pubkey,
) -> u64 {
    let account = context
        .banks_client
        .get_account(address)
        .await
        .unwrap()
        .unwrap();
    SplTokenAccount::unpack(account.data()).unwrap().amount
}

async fn read_anchor_account<T>(
    context: &mut solana_program_test::ProgramTestContext,
    address: Pubkey,
) -> T
where
    T: AccountDeserialize,
{
    let account = context
        .banks_client
        .get_account(address)
        .await
        .unwrap()
        .unwrap();
    let mut data = account.data();
    T::try_deserialize(&mut data).unwrap()
}
