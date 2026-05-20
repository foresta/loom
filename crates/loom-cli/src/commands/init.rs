use anyhow::{bail, Result};

pub async fn run(personal: bool) -> Result<()> {
    if !personal {
        bail!("Only `--personal` is supported in Phase 1. Run `loom init --personal`.");
    }
    tracing::info!("loom init --personal: scaffold-only, M1 implementation pending");
    println!("loom init --personal: not yet implemented (scaffold only)");
    Ok(())
}
