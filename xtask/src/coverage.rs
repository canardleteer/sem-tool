// SPDX-License-Identifier: Apache-2.0

use std::{fs, io, path::Path, process::Command};

use clap::{Args, ValueEnum};

use super::{FeatureArgs, cargo, repository_root, require_cargo_tool, run_command};

#[derive(Args)]
pub(super) struct CoverageArgs {
    #[command(flatten)]
    pub(super) options: CoverageOptions,
    /// Open the generated report in the default browser.
    #[arg(long)]
    pub(super) open: bool,
}

#[derive(Args)]
pub(super) struct CoverageOptions {
    /// Select the coverage tool.
    #[arg(long, value_enum, default_value = "llvm-cov")]
    engine: CoverageEngine,
    #[command(flatten)]
    features: FeatureArgs,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum CoverageEngine {
    #[value(name = "llvm-cov")]
    LlvmCov,
    Tarpaulin,
}

impl CoverageOptions {
    pub(super) fn run(&self, open: bool) -> Result<(), String> {
        let root = repository_root().join("target/coverage");
        let (tool, install, output, index, args) = match self.engine {
            CoverageEngine::LlvmCov => (
                "llvm-cov",
                "cargo install --locked cargo-llvm-cov",
                "llvm-cov",
                "html/index.html",
                &["--html", "--package", "sem-tool"][..],
            ),
            CoverageEngine::Tarpaulin => (
                "tarpaulin",
                "cargo install --locked cargo-tarpaulin",
                "tarpaulin",
                "tarpaulin-report.html",
                &[
                    "--engine",
                    "llvm",
                    "--out",
                    "Html",
                    "--packages",
                    "sem-tool",
                ][..],
            ),
        };
        require_cargo_tool(tool, install)?;

        let output = root.join(output);
        let report = output.join(index);
        match fs::remove_file(&report) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!("Could not replace {}: {error}", report.display()));
            }
        }

        let mut command = cargo(tool, args);
        command
            .args(["--locked", "--output-dir"])
            .arg(&output)
            .env("INSTA_UPDATE", "no");
        self.features.apply(&mut command);
        run_command(command)?;
        if !report.is_file() {
            return Err(format!("Coverage tool did not create {}", report.display()));
        }
        println!("Coverage report written to {}", report.display());
        if open {
            open_report(&report)?;
        }
        Ok(())
    }
}

fn open_report(report: &Path) -> Result<(), String> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("rundll32.exe");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    command.arg(report);
    run_command(command)
        .map_err(|error| format!("{error}\nOpen {} in a browser.", report.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Task};
    use clap::Parser;

    #[test]
    fn both_open_forms_accept_the_same_coverage_options() {
        let options = [
            "--engine=tarpaulin",
            "--no-default-features",
            "--features=plain-yaml-scalars",
        ];
        let report =
            Cli::try_parse_from(["xtask", "coverage", "--open"].into_iter().chain(options))
                .unwrap();
        let alias =
            Cli::try_parse_from(["xtask", "coverage-open"].into_iter().chain(options)).unwrap();

        let Task::Coverage(CoverageArgs {
            open: true,
            options: report,
        }) = report.task
        else {
            panic!("expected coverage --open");
        };
        let Task::CoverageOpen(alias) = alias.task else {
            panic!("expected coverage-open");
        };
        for options in [report, alias] {
            assert!(matches!(options.engine, CoverageEngine::Tarpaulin));
            let mut command = cargo("tarpaulin", &[]);
            options.features.apply(&mut command);
            assert_eq!(
                command.get_args().collect::<Vec<_>>(),
                [
                    "tarpaulin",
                    "--no-default-features",
                    "--features",
                    "plain-yaml-scalars"
                ]
            );
        }
    }
}
