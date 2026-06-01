use std::{path::PathBuf, str::FromStr};

use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
use anyhow::{anyhow, bail, Context, Result};
use clap::{Parser, Subcommand};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{read_keypair_file, Keypair, Signature, Signer},
    system_program,
    sysvar,
    transaction::Transaction,
};
use spl_associated_token_account::get_associated_token_address;
use token_release::{
    accounts, instruction, ReleaseConfig, ID as PROGRAM_ID,
};

const DEFAULT_RPC_URL: &str = "https://api.devnet.solana.com";
const DEFAULT_FOUNDER_WALLET: &str = "GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG";
const DEFAULT_TECH_TEAM_WALLET: &str = "Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW";

#[derive(Parser)]
#[command(name = "devnet-cli")]
#[command(about = "Minimal Devnet client for token_release")]
struct Cli {
    #[arg(long, default_value = DEFAULT_RPC_URL)]
    rpc_url: String,
    #[arg(long)]
    keypair: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    ShowConfig {
        #[arg(long)]
        mint: String,
    },
    Initialize {
        #[arg(long)]
        mint: String,
        #[arg(long, default_value = DEFAULT_FOUNDER_WALLET)]
        founder_wallet: String,
        #[arg(long, default_value = DEFAULT_TECH_TEAM_WALLET)]
        tech_team_wallet: String,
        #[arg(long)]
        vault: Option<PathBuf>,
    },
    DepositFounderAllocation {
        #[arg(long)]
        mint: String,
        #[arg(long)]
        source_token_account: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let rpc = RpcClient::new_with_commitment(cli.rpc_url.clone(), CommitmentConfig::confirmed());
    let payer = load_keypair(cli.keypair)?;

    match cli.command {
        Command::ShowConfig { mint } => show_config(&rpc, &mint),
        Command::Initialize {
            mint,
            founder_wallet,
            tech_team_wallet,
            vault,
        } => initialize(&rpc, &payer, &mint, &founder_wallet, &tech_team_wallet, vault),
        Command::DepositFounderAllocation {
            mint,
            source_token_account,
        } => deposit_founder_allocation(&rpc, &payer, &mint, source_token_account),
    }
}

fn load_keypair(path: Option<PathBuf>) -> Result<Keypair> {
    let path = match path {
        Some(path) => path,
        None => {
            let mut path = dirs::home_dir().ok_or_else(|| anyhow!("Could not resolve home directory"))?;
            path.push(".config/solana/id.json");
            path
        }
    };

    read_keypair_file(&path).map_err(|err| anyhow!("Failed to read keypair {}: {err}", path.display()))
}

fn parse_pubkey(value: &str, name: &str) -> Result<Pubkey> {
    Pubkey::from_str(value).with_context(|| format!("Invalid {name} pubkey: {value}"))
}

fn derive_config_address(mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"config", mint.as_ref()], &PROGRAM_ID)
}

fn derive_vault_authority(config: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"vault_authority", config.as_ref()], &PROGRAM_ID)
}

fn send_transaction(
    rpc: &RpcClient,
    payer: &Keypair,
    instructions: Vec<Instruction>,
    extra_signers: &[&Keypair],
) -> Result<Signature> {
    let mut signers: Vec<&dyn Signer> = vec![payer];
    for signer in extra_signers {
        signers.push(*signer);
    }

    let blockhash = rpc.get_latest_blockhash().context("Failed to fetch latest blockhash")?;
    let tx = Transaction::new_signed_with_payer(
        &instructions,
        Some(&payer.pubkey()),
        &signers,
        blockhash,
    );

    rpc.send_and_confirm_transaction(&tx)
        .context("Failed to send and confirm transaction")
}

fn initialize(
    rpc: &RpcClient,
    payer: &Keypair,
    mint: &str,
    founder_wallet: &str,
    tech_team_wallet: &str,
    vault: Option<PathBuf>,
) -> Result<()> {
    let mint = parse_pubkey(mint, "mint")?;
    let founder_wallet = parse_pubkey(founder_wallet, "founder_wallet")?;
    let tech_team_wallet = parse_pubkey(tech_team_wallet, "tech_team_wallet")?;
    let (config, _) = derive_config_address(&mint);

    if rpc.get_account(&config).is_ok() {
        bail!("Config account already exists: {config}");
    }

    let vault_keypair = match vault {
        Some(path) => read_keypair_file(&path)
            .map_err(|err| anyhow!("Failed to read vault keypair {}: {err}", path.display()))?,
        None => Keypair::new(),
    };
    let (vault_authority, _) = derive_vault_authority(&config);

    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: accounts::Initialize {
            authority: payer.pubkey(),
            mint,
            founder_wallet,
            tech_team_wallet,
            config,
            vault_authority,
            vault: vault_keypair.pubkey(),
            token_program: spl_token::id(),
            system_program: system_program::id(),
            rent: sysvar::rent::id(),
        }
        .to_account_metas(None),
        data: instruction::Initialize {}.data(),
    };

    let signature = send_transaction(rpc, payer, vec![ix], &[&vault_keypair])?;
    println!("initialize signature: {signature}");
    println!("config: {config}");
    println!("vault: {}", vault_keypair.pubkey());
    println!("vault_authority: {vault_authority}");
    Ok(())
}

fn deposit_founder_allocation(
    rpc: &RpcClient,
    payer: &Keypair,
    mint: &str,
    source_token_account: Option<String>,
) -> Result<()> {
    let mint = parse_pubkey(mint, "mint")?;
    let (config, _) = derive_config_address(&mint);
    let config_state = fetch_release_config(rpc, &config)?;

    let source_token_account = match source_token_account {
        Some(value) => parse_pubkey(&value, "source_token_account")?,
        None => get_associated_token_address(&payer.pubkey(), &mint),
    };

    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: accounts::DepositFounderAllocation {
            authority: payer.pubkey(),
            config,
            vault: config_state.vault,
            source_token_account,
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
        data: instruction::DepositFounderAllocation {}.data(),
    };

    let signature = send_transaction(rpc, payer, vec![ix], &[])?;
    println!("deposit signature: {signature}");
    println!("config: {config}");
    println!("vault: {}", config_state.vault);
    println!("source_token_account: {source_token_account}");
    Ok(())
}

fn show_config(rpc: &RpcClient, mint: &str) -> Result<()> {
    let mint = parse_pubkey(mint, "mint")?;
    let (config, _) = derive_config_address(&mint);
    let config_state = fetch_release_config(rpc, &config)?;

    println!("program_id: {PROGRAM_ID}");
    println!("mint: {}", config_state.mint);
    println!("config: {config}");
    println!("authority: {}", config_state.authority);
    println!("vault: {}", config_state.vault);
    println!("founder_wallet: {}", config_state.founder_wallet);
    println!("tech_team_wallet: {}", config_state.tech_team_wallet);
    println!("vault_bump: {}", config_state.vault_bump);
    println!("decimals: {}", config_state.decimals);
    println!("next_tranche: {}", config_state.next_tranche);
    println!("last_release_started_at: {}", config_state.last_release_started_at);
    println!("total_released: {}", config_state.total_released);
    println!("total_deposited: {}", config_state.total_deposited);
    println!("pending.tranche: {}", config_state.pending.tranche);
    println!("pending.first_observed_at: {}", config_state.pending.first_observed_at);
    println!("pending.last_observed_at: {}", config_state.pending.last_observed_at);
    println!(
        "pending.observed_market_cap_usd: {}",
        config_state.pending.observed_market_cap_usd
    );
    println!("pending.observation_count: {}", config_state.pending.observation_count);
    Ok(())
}

fn fetch_release_config(rpc: &RpcClient, config: &Pubkey) -> Result<ReleaseConfig> {
    let account = rpc
        .get_account(config)
        .with_context(|| format!("Failed to fetch config account {config}"))?;
    let mut data = account.data.as_slice();
    ReleaseConfig::try_deserialize(&mut data)
        .with_context(|| format!("Failed to deserialize ReleaseConfig {config}"))
}
