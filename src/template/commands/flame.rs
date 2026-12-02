use std::process::{Command, Stdio};

use crate::template::Day;

/// Profiles a day with `cargo flamegraph` and writes the graph to `target/flamegraph/<day>.svg`.
///
/// The `dhat` profile is used because it is release plus line-table debug info, so frames get
/// real function names. `--time` makes the runner loop the solution for about a second, which
/// gives perf enough samples for solutions that finish in microseconds.
pub fn handle(day: Day) {
    let out_dir = "target/flamegraph";
    std::fs::create_dir_all(out_dir).unwrap();
    let output = format!("{out_dir}/{day}.svg");

    let status = Command::new("cargo")
        .args([
            "flamegraph",
            "--profile",
            "dhat",
            "--bin",
            &day.to_string(),
            "--output",
            &output,
            "--",
            "--time",
        ])
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .unwrap();

    if status.success() {
        println!("🔥 Wrote flamegraph to \"{output}\".");
    } else {
        std::process::exit(status.code().unwrap_or(1));
    }
}
