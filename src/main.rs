mod cli;
mod config;

use anyhow::{Result, bail};
use clap::Parser;
use log::{LevelFilter, debug, info};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use cli::{Cli, Subcommands};
use config::Config;

fn main() -> Result<()> {
    init_logger();

    debug!("loading configuration");
    let config = Config::load()?;
    let cli = Cli::parse();

    match cli.command {
        Subcommands::Import(args) => {
            import(&config.abbs, &args.package, &args.revision, &args.version)?
        }
        Subcommands::Rebase(args) => rebase(&args.revision, &args.version)?,
        Subcommands::Export(args) => export(&config.abbs, &args.package, &args.revision)?,
        Subcommands::Push(args) => push(&args.remote, args.branch.as_deref())?,
        Subcommands::Completions(args) => completions(&args.shell),
    }

    Ok(())
}

fn completions(shell: &Shell) {
    let mut stdout = std::io::stdout();

    let mut cmd = Cli::command();
    let app_name = &cmd.get_name().to_owned();
    debug!("generating completions for {}", shell);
    clap_complete::generate(*shell, &mut cmd, app_name, &mut stdout);
}

fn init_logger() {
    pretty_env_logger::formatted_builder()
        .filter_level(LevelFilter::Info)
        .parse_default_env()
        .init();
}

fn package_dir(abbs: &Path, package: &str) -> Result<PathBuf> {
    debug!("locating package {} in {}", &package, abbs.display());

    for category in fs::read_dir(&abbs)? {
        let category = category?.path();
        if category.is_dir() {
            for p in fs::read_dir(category)? {
                let p = p?;
                if p.file_name() == package {
                    return Ok(p.path());
                }
            }
        }
    }

    anyhow::bail!("Package {} not found in the ABBS tree.", package);
}

fn patch_dir(abbs: &Path, package: &str) -> Result<PathBuf> {
    let package_dir = package_dir(abbs, package)?;

    let mut subdirs = fs::read_dir(&package_dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect::<Vec<_>>();
    subdirs.sort();

    let subdir = subdirs.first().ok_or_else(|| {
        anyhow::anyhow!(
            "No autobuild directory found for package {} to hold patches.",
            &package
        )
    })?;

    let patch_dir = subdir.join("patches");
    debug!("using patch directory {}", patch_dir.display());

    Ok(patch_dir)
}

fn import(abbs: &Path, package: &str, revision: &str, version: &str) -> Result<()> {
    info!(
        "Importing upstream revision {} for package {} version {} ...",
        revision, package, version
    );

    let patch_dir = patch_dir(abbs, package)?;
    let tracking_branch = format!("aosc/v{}", &version);

    info!(
        "Checking out to {} based on upstream revision {} ...",
        &patch_dir.display(),
        &revision
    );

    let status = Command::new("git")
        .args(["checkout", "-b", &tracking_branch, &revision])
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to checkout to {}.", &tracking_branch);
    }

    if patch_dir.exists() && patch_dir.is_dir() {
        for entry in fs::read_dir(&patch_dir)? {
            let patch = entry?.path();
            if patch.is_file() && !patch.is_symlink() {
                info!("Applying patch {}", &patch.display());
                let status = Command::new("git")
                    .args(["am", patch.to_str().unwrap()])
                    .status()?;

                if !status.success() {
                    anyhow::bail!("Fail to apply patch {}", &patch.display());
                }
            }
        }
    } else {
        info!("Patch directory not found, skipping ...");
    }

    Ok(())
}

fn rebase(revision: &str, version: &str) -> Result<()> {
    let tracking_branch = format!("aosc/v{}", &version);

    info!(
        "Checking out to {} based on current branch ...",
        &tracking_branch
    );

    let status = Command::new("git")
        .args(["checkout", "-b", &tracking_branch])
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to checkout to {}.", &tracking_branch);
    }

    info!(
        "Rebasing current branch on top of the new upstream revision {} ...",
        &revision
    );

    let status = Command::new("git").args(["rebase", &revision]).status()?;

    if !status.success() {
        anyhow::bail!("Failed to rebase on top of {}.", &revision);
    }

    Ok(())
}

fn export(abbs: &Path, package: &str, revision: &str) -> Result<()> {
    info!(
        "Exporting patches based on upstream revision {} ...",
        revision
    );

    let patch_dir = patch_dir(abbs, package)?;

    if !patch_dir.exists() {
        info!("Creating {} ...", &patch_dir.display());
        fs::create_dir(&patch_dir)?;
    }

    let diff = format!("{}..HEAD", &revision);

    info!("Generating patches {} to {}", &diff, &patch_dir.display());

    let status = Command::new("git")
        .args(["format-patch", "-o", &patch_dir.to_str().unwrap(), &diff])
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to generate patches.");
    }

    Ok(())
}

fn push(remote: &str, branch: Option<&str>) -> Result<()> {
    let branch = if let Some(branch) = branch {
        branch
    } else {
        &current_branch()?
    };

    info!("Pushing {branch} to {remote} ...");
    let status = Command::new("git")
        .args(["push", "--set-upstream", remote, branch])
        .status()?;

    if !status.success() {
        bail!("`git push {remote} {branch}` failed");
    }

    info!("Pushed {branch} to {remote}.");
    Ok(())
}

fn current_branch() -> Result<String> {
    debug!("resolving the current branch");
    let output = Command::new("git")
        .args(["branch", "--show-current"])
        .output()?;

    if !output.status.success() {
        bail!("Failed to retrieve the current branch name.");
    }

    let branch = String::from_utf8(output.stdout)?;
    let branch = branch.trim();

    if branch.is_empty() {
        bail!("Not on a branch (detached HEAD?).");
    }

    Ok(branch.to_owned())
}
