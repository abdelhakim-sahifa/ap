use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "ap",
    version,
    about = "Local-first asset specifications and collection"
)]
pub struct Cli {
    #[arg(long, global = true)]
    pub verbose: bool,

    #[arg(long, global = true)]
    pub quiet: bool,

    #[arg(long, global = true)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Init(InitArgs),
    New(SpecArgs),
    Add(AddArgs),
    Instructions(InstructionsArgs),
    List(ListArgs),
    Show(AssetArgs),
    Status,
    Remove(RemoveArgs),
    Source(SourceArgs),
    Collect(CollectArgs),
    Check,
}

#[derive(Debug, Args)]
pub struct InitArgs {
    #[arg(long)]
    pub name: Option<String>,

    #[arg(long)]
    pub force: bool,

    #[arg(long)]
    pub yes: bool,

    #[arg(long, value_name = "DIR", default_value = "assets")]
    pub destination_root: PathBuf,
}

#[derive(Debug, Args)]
pub struct SpecArgs {
    pub filename: String,
    #[arg(long = "in", conflicts_with = "absolute_dir")]
    pub in_dir: Option<PathBuf>,
    #[arg(short = 'p', long = "absolute-dir", conflicts_with = "in_dir")]
    pub absolute_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct AddArgs {
    pub filename: String,
    #[arg(long = "in", required = true, conflicts_with = "absolute_dir")]
    pub in_dir: Option<PathBuf>,
    #[arg(short = 'p', long = "absolute-dir", conflicts_with = "in_dir")]
    pub absolute_dir: Option<PathBuf>,
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct InstructionsArgs {
    #[arg(long)]
    pub with_context: bool,
}

#[derive(Debug, Args)]
pub struct ListArgs {
    #[arg(long = "type")]
    pub extension: Option<String>,
    #[arg(long)]
    pub group: Option<String>,
    #[arg(long)]
    pub pending: bool,
    #[arg(long)]
    pub collected: bool,
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct AssetArgs {
    pub filename: String,
}

#[derive(Debug, Args)]
pub struct RemoveArgs {
    pub filename: String,
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Subcommand)]
pub enum SourceCommand {
    Set(SourcePathArgs),
    Reset,
}

#[derive(Debug, Args)]
pub struct SourceArgs {
    #[command(subcommand)]
    pub command: Option<SourceCommand>,
}

#[derive(Debug, Args)]
pub struct SourcePathArgs {
    pub path: PathBuf,
}

#[derive(Debug, Args)]
pub struct CollectArgs {
    #[arg(short = 'p', long = "path")]
    pub source_override: Option<PathBuf>,
    #[arg(long)]
    pub dry_run: bool,
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    pub overwrite: Option<String>,
    #[arg(long = "move")]
    pub move_files: bool,
    #[arg(long)]
    pub yes: bool,
}
