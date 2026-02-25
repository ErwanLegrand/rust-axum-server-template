// Copyright (c) 2025 Erwan Patrick Legrand

//! Testing operations

use clap::Args;

#[derive(Args, Default)]
pub struct TestArgs {
    /// Run tests with coverage
    #[arg(long)]
    coverage: bool,

    /// Show coverage summary
    #[arg(long)]
    summary: bool,

    /// Generate HTML coverage report
    #[arg(long)]
    html: bool,

    /// Run examples along with tests
    #[arg(long)]
    examples: bool,

    /// Run doc tests
    #[arg(long)]
    doc: bool,

    /// Additional cargo arguments
    #[arg(last = true)]
    cargo_args: Vec<String>,
}

pub fn run(args: TestArgs) -> anyhow::Result<()> {
    println!(" Running tests...");

    let mut cmd_args = vec!["test"];

    if args.examples {
        cmd_args.push("--examples");
    }

    if args.doc {
        cmd_args.push("--doc");
    }

    // Add any additional cargo arguments
    cmd_args.extend(args.cargo_args.iter().map(String::as_str));

    let output = duct::cmd("cargo", cmd_args)
        .stdout_capture()
        .stderr_capture()
        .run()?;

    if output.status.success() {
        println!(" Tests passed");

        if args.coverage {
            run_coverage(args)?;
        }

        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Tests failed: {stderr}");
    }
}

fn run_coverage(args: TestArgs) -> anyhow::Result<()> {
    println!(" Generating test coverage...");

    // Try cargo-tarpaulin first
    let tarpaulin_output = duct::cmd!(
        "cargo",
        "tarpaulin",
        "--workspace",
        "--fail-under",
        "80",
        "--out",
        "Stdout"
    )
    .stdout_capture()
    .stderr_capture()
    .run();

    match tarpaulin_output {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            println!(" Coverage Report:");
            println!("{stdout}");

            if args.html {
                generate_html_coverage()?;
            }
        }
        _ => {
            // Fallback to llvm-cov if available
            println!(" cargo-tarpaulin not available, trying llvm-cov...");

            let llvm_output = duct::cmd!("cargo", "llvm-cov", "--workspace", "--fail-under", "80")
                .stdout_capture()
                .stderr_capture()
                .run()?;

            if llvm_output.status.success() {
                println!(" LLVM coverage completed");
            } else {
                println!(" Coverage tools not available");
                println!(" Install with: cargo install cargo-tarpaulin");
            }
        }
    }

    Ok(())
}

fn generate_html_coverage() -> anyhow::Result<()> {
    let output = duct::cmd!("cargo", "tarpaulin", "--workspace", "--out", "Html")
        .stdout_capture()
        .stderr_capture()
        .run()?;

    if output.status.success() {
        println!(" HTML coverage report generated");
        println!(" Open tarpaulin-report.html in your browser");
    }

    Ok(())
}
