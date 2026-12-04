use clap::{Args, Parser, Subcommand as ClapSubcommand};
use clap_complete::Shell;

/// Manage a patch queue on top of an upstream revision.
#[derive(Debug, Parser)]
#[command(name = "apq", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Subcommands,
}

#[derive(Debug, ClapSubcommand)]
pub enum Subcommands {
    /// Import an upstream revision as the patchset base.
    Import(ImportArgs),
    /// Rebase current tracking branch on a new upstream revision.
    Rebase(RebaseArgs),
    /// Export the patchset on top of an upstream revision.
    Export(ExportArgs),
    /// Push to AOSC-Tracking
    Push(PushArgs),
    /// Generate shell completions.
    Completions(CompletionsArgs),
}

#[derive(Debug, Args)]
pub struct ImportArgs {
    /// Package name.
    #[arg(short, long)]
    pub package: String,
    /// Upstream revision to import.
    #[arg(short, long)]
    pub revision: String,
    /// Working AOSC package version.
    #[arg(short, long)]
    pub version: String,
}

#[derive(Debug, Args)]
pub struct RebaseArgs {
    /// Upstream revision to import.
    #[arg(short, long)]
    pub revision: String,
    /// Working AOSC package version.
    #[arg(short, long)]
    pub version: String,
}

#[derive(Debug, Args)]
pub struct ExportArgs {
    /// Package name.
    #[arg(short, long)]
    pub package: String,
    /// Upstream revision the patches are based on.
    #[arg(short, long)]
    pub revision: String,
}

#[derive(Debug, Args)]
pub struct PushArgs {
    /// Tracking remote name.
    #[arg(default_value = "aosc", short, long)]
    pub remote: String,
    /// Branch name.
    #[arg(short, long)]
    pub branch: Option<String>,
}

#[derive(Debug, Args)]
pub struct CompletionsArgs {
    /// Shell to generate completions for.
    pub shell: Shell,
}
