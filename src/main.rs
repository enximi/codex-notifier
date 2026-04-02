use clap::Parser;

use codex_notifier::{Cli, run};

fn main() -> std::process::ExitCode {
    run(Cli::parse())
}
