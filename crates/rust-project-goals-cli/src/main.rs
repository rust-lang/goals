use clap::Parser;
use regex::Regex;
use rust_project_goals::{
    gh::issue_id::Repository,
    spanned::{Result, Spanned},
    util::MILESTONE_REGEX,
};
use std::path::PathBuf;
use walkdir::WalkDir;

mod issues;
mod team_repo;

#[derive(clap::Parser, Debug)]
#[structopt(about = "Project goal preprocessor")]
struct Opt {
    #[command(subcommand)]
    cmd: Command,

    /// Repository to use if applicable
    #[arg(long, default_value = "rust-lang/goals")]
    repository: Repository,
}

#[derive(clap::Subcommand, Debug)]
#[allow(dead_code)]
enum Command {
    /// Use `gh` CLI tool to create issues on the rust-lang/goals repository
    Issues {
        path: PathBuf,

        /// Number of milliseconds to pause between github commands
        /// to avoid rate limiting
        #[arg(long, default_value = "500")]
        sleep: u64,

        /// Without this option, no action is taken.
        #[arg(long)]
        commit: bool,
    },

    /// Generate the project-goal-owners team based on the owners found in `paths`.
    TeamRepo {
        /// Paths to the directories containing the goals (e.g., `src/2024h2`)
        #[arg(required = true /* , min_values = 1  */)]
        path: Vec<PathBuf>,

        /// Paths to the teams repository checkout
        #[arg(required = true, long = "team-repo")]
        team_repo_path: PathBuf,
    },

    /// Checks that the goal documents are well-formed, intended for use within CI
    Check {},
}

fn main() -> Result<()> {
    let opt: Opt = Opt::parse();

    match &opt.cmd {
        Command::Check {} => {
            check()?;
        }

        Command::Issues {
            path,
            commit,
            sleep,
        } => {
            issues::generate(&opt.repository, path, *commit, *sleep).map_err(|e| {
                e.wrap_str(Spanned::here(
                    "failed to adjust issues; rerun command to resume",
                ))
            })?;
        }

        Command::TeamRepo {
            path,
            team_repo_path,
        } => {
            team_repo::generate_team_repo(path, team_repo_path)?;
        }
    }

    Ok(())
}

fn check() -> Result<()> {
    // Let's find directories named like goal periods (`2024h2` or `2026`), and load goals from
    // them.
    let regex = Regex::new(MILESTONE_REGEX)?;

    for entry in WalkDir::new("src") {
        let entry = entry?;

        if !entry.file_type().is_dir() {
            continue;
        }

        let Some(name) = entry.file_name().to_str() else {
            continue;
        };

        if !regex.is_match(name) {
            continue;
        }

        let goals = rust_project_goals::goal::goals_in_dir(entry.path())?;
        let roadmaps = rust_project_goals::goal::roadmaps_in_dir(entry.path())?;
        rust_project_goals::goal::validate_username_consistency(&goals)?;
        rust_project_goals::goal::validate_unique_tracking_issues(&goals)?;
        rust_project_goals::goal::validate_roadmap_references(&goals, &roadmaps)?;
    }

    Ok(())
}
