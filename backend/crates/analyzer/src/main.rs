use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use solana_program::{pubkey::Pubkey, system_instruction::SystemInstruction, system_program};
use solana_sdk::{
    instruction::CompiledInstruction, message::VersionedMessage, transaction::VersionedTransaction,
};
use std::{net::SocketAddr, str::FromStr};
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
struct AppState {
    default_rpc_url: String,
}

#[derive(Debug, Serialize)]
struct ApiInfo {
    name: &'static str,
    health: &'static str,
    analyze: &'static str,
}

#[derive(Debug, Deserialize)]
struct AnalyzeRequest {
    input: String,
    rpc_url: Option<String>,
}

#[derive(Debug, Serialize)]
struct AnalyzeResponse {
    vibe_score: u8,
    verdict: scoring::Verdict,
    flags: Vec<heuristics::Flag>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

fn known_program_ids() -> Vec<Pubkey> {
    let ids = [
        "11111111111111111111111111111111",
        "ComputeBudget111111111111111111111111111111",
        "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr",
        "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL",
        "Stake11111111111111111111111111111111111111",
        "Vote111111111111111111111111111111111111111",
        "BPFLoader1111111111111111111111111111111111",
        "BPFLoader2111111111111111111111111111111111",
        "BPFLoaderUpgradeab1e11111111111111111111111",
        "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
        "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
    ];

    ids.iter()
        .filter_map(|id| Pubkey::from_str(id).ok())
        .collect()
}

fn account_keys(message: &VersionedMessage) -> Vec<Pubkey> {
    message
        .static_account_keys()
        .iter()
        .map(|address| Pubkey::from(address.to_bytes()))
        .collect()
}

fn analyze_instruction(
    instruction: &CompiledInstruction,
    account_keys: &[Pubkey],
    known_programs: &[Pubkey],
) -> Vec<heuristics::Flag> {
    let mut flags = Vec::new();

    if let Some(flag) = heuristics::check_set_authority(instruction, account_keys) {
        flags.push(flag);
    }

    if let Some(flag) = heuristics::check_close_account(instruction, account_keys) {
        flags.push(flag);
    }

    let Some(program_id) = account_keys.get(instruction.program_id_index as usize) else {
        return flags;
    };

    if system_program::check_id(program_id) {
        if let Ok(system_instruction) = bincode::deserialize::<SystemInstruction>(&instruction.data)
        {
            match system_instruction {
                SystemInstruction::Transfer { lamports }
                | SystemInstruction::TransferWithSeed { lamports, .. }
                | SystemInstruction::CreateAccount { lamports, .. }
                | SystemInstruction::CreateAccountWithSeed { lamports, .. }
                | SystemInstruction::WithdrawNonceAccount(lamports) => {
                    if let Some(flag) = heuristics::check_large_lamport_transfer(lamports) {
                        flags.push(flag);
                    }
                }
                _ => {}
            }
        }
    }

    if let Some(flag) = heuristics::check_unknown_program(program_id, known_programs) {
        flags.push(flag);
    }

    flags
}

fn analyze_transaction(transaction: &VersionedTransaction) -> AnalyzeResponse {
    let known_programs = known_program_ids();
    let account_keys = account_keys(&transaction.message);
    let mut flags = Vec::new();

    for instruction in transaction.message.instructions() {
        flags.extend(analyze_instruction(
            instruction,
            &account_keys,
            &known_programs,
        ));
    }

    let summary = scoring::summarize(&flags);
    AnalyzeResponse {
        vibe_score: summary.vibe_score,
        verdict: summary.verdict,
        flags,
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let state = AppState {
        default_rpc_url: "https://api.mainnet-beta.solana.com".to_owned(),
    };

    let app = Router::new()
        .route("/", get(api_info))
        .route("/healthz", get(healthz))
        .route("/analyze", post(analyze_handler))
        .with_state(state);

    let addr: SocketAddr = "0.0.0.0:3030".parse()?;
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn api_info() -> Json<ApiInfo> {
    Json(ApiInfo {
        name: "sol-sniffer-api",
        health: "/healthz",
        analyze: "/analyze",
    })
}

async fn healthz() -> &'static str {
    "ok"
}

async fn analyze_handler(
    State(state): State<AppState>,
    Json(request): Json<AnalyzeRequest>,
) -> Result<Json<AnalyzeResponse>, (StatusCode, Json<ErrorResponse>)> {
    let rpc_url = request
        .rpc_url
        .unwrap_or_else(|| state.default_rpc_url.clone());
    let input = request.input;

    let result = tokio::task::spawn_blocking(move || {
        let fetched =
            fetcher::fetch_transaction(&rpc_url, &input).map_err(|err| err.to_string())?;
        Ok::<_, String>(analyze_transaction(&fetched.transaction))
    })
    .await
    .map_err(|err| internal_error(err.to_string()))?;

    let response = result.map_err(bad_request)?;
    Ok(Json(response))
}

fn bad_request(error: String) -> (StatusCode, Json<ErrorResponse>) {
    (StatusCode::BAD_REQUEST, Json(ErrorResponse { error }))
}

fn internal_error(error: String) -> (StatusCode, Json<ErrorResponse>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ErrorResponse { error }),
    )
}
