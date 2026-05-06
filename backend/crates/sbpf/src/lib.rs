use solana_rbpf::{
    elf::Executable, error::EbpfError, program::BuiltinProgram, static_analysis::Analysis,
    vm::TestContextObject,
};
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum SbpfError {
    #[error("rbpf load failed: {0}")]
    Load(String),
    #[error("rbpf analysis failed: {0}")]
    Analysis(String),
    #[error("rbpf disassembly failed: {0}")]
    Disassembly(String),
}

fn ebpf_error_to_string(err: EbpfError) -> String {
    err.to_string()
}

pub fn disassemble(program_bytes: &[u8]) -> Result<Vec<String>, SbpfError> {
    let loader = Arc::new(BuiltinProgram::new_mock());
    let executable = Executable::<TestContextObject>::from_elf(program_bytes, loader)
        .map_err(ebpf_error_to_string)
        .map_err(SbpfError::Load)?;
    let analysis = Analysis::from_executable(&executable)
        .map_err(ebpf_error_to_string)
        .map_err(SbpfError::Analysis)?;

    let mut output = Vec::new();
    analysis
        .disassemble(&mut output)
        .map_err(|err| SbpfError::Disassembly(err.to_string()))?;

    let text = String::from_utf8_lossy(&output);
    Ok(text.lines().map(|line| line.to_owned()).collect())
}
