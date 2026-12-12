// SPDX-License-Identifier: Apache-2.0

use std::{env, path::Path, process::Command};

use clap::{Args, Parser, Subcommand, ValueEnum};

mod coverage;
use coverage::{CoverageArgs, CoverageOptions};

#[derive(Parser)]
#[command(about = "Development commands for sem-tool")]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Run the workspace quality checks in order.
    #[command(visible_alias = "ci")]
    Check(CheckArgs),

    /// Generate an HTML coverage report for sem-tool.
    Coverage(CoverageArgs),

    /// Generate and open a fresh HTML coverage report.
    CoverageOpen(CoverageOptions),
}

#[derive(Args)]
struct CheckArgs {
    /// Run just these steps.
    #[arg(long, value_delimiter = ',', conflicts_with = "exclude")]
    only: Vec<CheckStep>,

    /// Skip these steps.
    #[arg(long, value_delimiter = ',')]
    exclude: Vec<CheckStep>,

    #[command(flatten)]
    features: FeatureArgs,
}

#[derive(Args)]
struct FeatureArgs {
    /// Enable all features [default when no feature option is given].
    #[arg(long, conflicts_with_all = ["features", "no_default_features"])]
    all_features: bool,

    /// Enable the given Cargo features.
    #[arg(long, value_name = "FEATURES")]
    features: Vec<String>,

    /// Disable the default Cargo features.
    #[arg(long)]
    no_default_features: bool,
}

impl FeatureArgs {
    fn apply(&self, command: &mut Command) {
        if self.all_features || (self.features.is_empty() && !self.no_default_features) {
            command.arg("--all-features");
        }
        if self.no_default_features {
            command.arg("--no-default-features");
        }
        for features in &self.features {
            command.args(["--features", features]);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum CheckStep {
    Fmt,
    Check,
    Clippy,
    Audit,
    Test,
    Build,
}

impl CheckStep {
    const ORDER: [Self; 6] = [
        Self::Fmt,
        Self::Check,
        Self::Clippy,
        Self::Audit,
        Self::Test,
        Self::Build,
    ];

    fn command(self, features: &FeatureArgs) -> Command {
        let mut command = match self {
            Self::Fmt => return cargo("fmt", &["--all", "--", "--check"]),
            Self::Audit => return cargo("audit", &["--deny", "warnings"]),
            Self::Check => cargo("check", &["--all-targets"]),
            Self::Clippy => cargo("clippy", &["--all-targets"]),
            Self::Test => cargo("test", &[]),
            Self::Build => cargo("build", &[]),
        };
        command.args(["--locked", "--workspace"]);
        features.apply(&mut command);
        if self == Self::Clippy {
            command.args(["--", "-D", "warnings"]);
        }
        if self == Self::Test {
            command.env("INSTA_UPDATE", "no");
        }
        command
    }
}

impl CheckArgs {
    fn selected_steps(&self) -> impl Iterator<Item = CheckStep> + '_ {
        CheckStep::ORDER.into_iter().filter(|step| {
            (self.only.is_empty() || self.only.contains(step)) && !self.exclude.contains(step)
        })
    }

    fn run(&self) -> Result<(), String> {
        let mut steps = self.selected_steps().peekable();
        if steps.peek().is_none() {
            return Err("Select at least one check step".into());
        }
        for step in steps {
            if step == CheckStep::Audit {
                require_cargo_tool("audit", "cargo install --locked cargo-audit")?;
            }
            run_command(step.command(&self.features))?;
        }
        Ok(())
    }
}

fn repository_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is a member of the root workspace")
}

fn cargo(subcommand: &str, args: &[&str]) -> Command {
    let mut command = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .current_dir(repository_root())
        .arg(subcommand)
        .args(args);
    command
}

fn require_cargo_tool(subcommand: &str, install: &str) -> Result<(), String> {
    let output = cargo(subcommand, &["--version"])
        .output()
        .map_err(|error| format!("Could not run cargo {subcommand} --version: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    if diagnostic.contains("no such command") {
        return Err(format!(
            "cargo {subcommand} is missing. Install it with `{install}`."
        ));
    }
    Err(format!(
        "cargo {subcommand} --version failed ({})\n{}\nInstall or reinstall with `{install}`.",
        output.status,
        diagnostic.trim()
    ))
}

fn run_command(mut command: Command) -> Result<(), String> {
    eprintln!("Running {command:?}");
    let status = command
        .status()
        .map_err(|error| format!("Could not start {command:?}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?} failed ({status})"))
    }
}

pub fn run() -> Result<(), String> {
    match Cli::parse().task {
        Task::Check(args) => args.run(),
        Task::Coverage(args) => args.options.run(args.open),
        Task::CoverageOpen(options) => options.run(true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    fn check_args(arguments: &[&str]) -> CheckArgs {
        let Task::Check(args) = Cli::try_parse_from(arguments).unwrap().task else {
            panic!("expected check command");
        };
        args
    }

    #[test]
    fn cli_builds() {
        Cli::command().debug_assert();
    }

    #[test]
    fn aliases_and_selectors_use_check_order() {
        let args = check_args(&["xtask", "ci", "--only=build,test,fmt,test"]);
        assert_eq!(
            args.selected_steps().collect::<Vec<_>>(),
            [CheckStep::Fmt, CheckStep::Test, CheckStep::Build]
        );

        let args = check_args(&["xtask", "check", "--exclude=clippy,audit"]);
        assert_eq!(
            args.selected_steps().collect::<Vec<_>>(),
            [
                CheckStep::Fmt,
                CheckStep::Check,
                CheckStep::Test,
                CheckStep::Build
            ]
        );
    }

    #[test]
    fn rejects_invalid_options() {
        for arguments in [
            &["xtask", "check", "--only="][..],
            &["xtask", "check", "--exclude=unknown"],
            &["xtask", "check", "--only=test", "--exclude=fmt"],
            &[
                "xtask",
                "check",
                "--all-features",
                "--features=plain-yaml-scalars",
            ],
        ] {
            assert!(Cli::try_parse_from(arguments).is_err());
        }

        let args = check_args(&[
            "xtask",
            "check",
            "--exclude=fmt,check,clippy,audit,test,build",
        ]);
        assert!(args.run().is_err());
    }

    #[test]
    fn features_reach_only_feature_aware_commands() {
        let default = check_args(&["xtask", "check"]);
        let explicit = check_args(&[
            "xtask",
            "check",
            "--no-default-features",
            "--features=plain-yaml-scalars",
        ]);

        let command = CheckStep::Build.command(&default.features);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["build", "--locked", "--workspace", "--all-features"]
        );
        let command = CheckStep::Test.command(&explicit.features);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [
                "test",
                "--locked",
                "--workspace",
                "--no-default-features",
                "--features",
                "plain-yaml-scalars"
            ]
        );
        let command = CheckStep::Fmt.command(&explicit.features);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["fmt", "--all", "--", "--check"]
        );
        let command = CheckStep::Audit.command(&explicit.features);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["audit", "--deny", "warnings"]
        );
    }
}
