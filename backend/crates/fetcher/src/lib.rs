use base64::{engine::general_purpose::STANDARD, Engine as _};
use solana_client::rpc_config::RpcTransactionConfig;
use solana_client::rpc_client::RpcClient;
use solana_program::pubkey::Pubkey;
use solana_sdk::signature::Signature;
use solana_sdk::transaction::VersionedTransaction;
use solana_transaction_status::UiTransactionEncoding;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxInput {
    Signature(String),
    Base64(String),
}

#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("empty input")]
    EmptyInput,
    #[error("unsupported input")]
    UnsupportedInput,
    #[error("bincode decode failed: {0}")]
    Bincode(String),
    #[error("rpc request failed: {0}")]
    Rpc(String),
    #[error("transaction was not present in the rpc response")]
    MissingTransaction,
    #[error("invalid signature: {0}")]
    InvalidSignature(String),
    #[error("base64 decode failed: {0}")]
    Base64(String),
}

#[derive(Debug, Clone)]
pub struct FetchedTransaction {
    pub source: TxInput,
    pub transaction: VersionedTransaction,
}

pub fn classify_input(input: &str) -> Result<TxInput, FetchError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(FetchError::EmptyInput);
    }

    if let Ok(bytes) = STANDARD.decode(trimmed) {
        if bincode::deserialize::<VersionedTransaction>(&bytes).is_ok() {
            return Ok(TxInput::Base64(trimmed.to_owned()));
        }
    }

    if Signature::from_str(trimmed).is_ok() {
        return Ok(TxInput::Signature(trimmed.to_owned()));
    }

    if STANDARD.decode(trimmed).is_ok() {
        return Ok(TxInput::Base64(trimmed.to_owned()));
    }

    Err(FetchError::UnsupportedInput)
}

pub fn deserialize_versioned_transaction(bytes: &[u8]) -> Result<VersionedTransaction, FetchError> {
    bincode::deserialize(bytes).map_err(|err| FetchError::Bincode(err.to_string()))
}

pub fn fetch_transaction(rpc_url: &str, input: &str) -> Result<FetchedTransaction, FetchError> {
    let source = classify_input(input)?;

    let transaction = match &source {
        TxInput::Base64(blob) => {
            let bytes = STANDARD
                .decode(blob)
                .map_err(|err| FetchError::Base64(err.to_string()))?;
            deserialize_versioned_transaction(&bytes)?
        }
        TxInput::Signature(signature) => {
            let signature = Signature::from_str(signature)
                .map_err(|err| FetchError::InvalidSignature(err.to_string()))?;
            let client = RpcClient::new(rpc_url.to_owned());
            let response = client
                .get_transaction_with_config(
                    &signature,
                    RpcTransactionConfig {
                        encoding: Some(UiTransactionEncoding::Base64),
                        max_supported_transaction_version: Some(0),
                        ..RpcTransactionConfig::default()
                    },
                )
                .map_err(|err| FetchError::Rpc(err.to_string()))?;

            response
                .transaction
                .transaction
                .decode()
                .ok_or(FetchError::MissingTransaction)?
        }
    };

    Ok(FetchedTransaction {
        source,
        transaction,
    })
}

pub fn fetch_program_account_data(
    rpc_url: &str,
    program_id: &Pubkey,
) -> Result<Vec<u8>, FetchError> {
    let client = RpcClient::new(rpc_url.to_owned());
    client
        .get_account(program_id)
        .map(|account| account.data)
        .map_err(|err| FetchError::Rpc(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::transaction::VersionedTransaction;

    #[test]
    fn classifies_base64_transactions() {
        let bytes = bincode::serialize(&VersionedTransaction::default()).unwrap();
        let input = STANDARD.encode(bytes);
        assert!(matches!(
            classify_input(&input).unwrap(),
            TxInput::Base64(_)
        ));
    }

    #[test]
    fn round_trips_versioned_transaction() {
        let tx = VersionedTransaction::default();
        let bytes = bincode::serialize(&tx).unwrap();
        let decoded = deserialize_versioned_transaction(&bytes).unwrap();
        assert_eq!(decoded, tx);
    }
}
