use std::fs;

use anyhow::{Context, Result};

use crate::cli::InstructionsArgs;
use crate::core::project::Project;

pub fn run(args: &InstructionsArgs) -> Result<()> {
    let current = std::env::current_dir().context("could not determine the current directory")?;
    let project = Project::discover(&current).ok_or_else(|| {
        anyhow::anyhow!("no AssetPrompt project found; run `ap init` in this directory or a parent")
    })?;
    let instructions = fs::read_to_string(project.ap_dir().join("AGENT_INSTRUCTIONS.md"))
        .context("could not read .ap/AGENT_INSTRUCTIONS.md")?;
    print!("{instructions}");
    if args.with_context {
        let context = fs::read_to_string(project.ap_dir().join("context.md"))
            .context("could not read .ap/context.md")?;
        print!("\n{context}");
    }
    Ok(())
}
