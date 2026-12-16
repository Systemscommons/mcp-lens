mod analyzer;
mod schema;
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use serde_json::Value;
use std::{
    fs::File,
    io::{self, Read, Write},
    process::ExitCode,
};

#[derive(Parser)]
#[command(version, about, propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Inspect a JSON file or - for stdin
    Check {
        file: String,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
        /// Fail on warnings too
        #[arg(long, conflicts_with = "fail_on")]
        strict: bool,
        #[arg(long, value_enum, default_value = "error")]
        fail_on: Threshold,
        /// Print counts only
        #[arg(long)]
        quiet: bool,
    },
}
#[derive(Clone, ValueEnum)]
enum Format {
    Text,
    Json,
}
#[derive(Clone, ValueEnum)]
enum Threshold {
    Error,
    Warning,
    Never,
}
#[derive(Serialize, Default)]
struct Report {
    tools: usize,
    errors: usize,
    warnings: usize,
    info: usize,
    failed: bool,
    findings: Vec<Finding>,
}
#[derive(Serialize)]
struct Finding {
    rule: String,
    severity: &'static str,
    title: &'static str,
    explanation: String,
    remediation: &'static str,
    tool: Option<String>,
    pointer: String,
}
fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let Command::Check {
        file,
        format,
        strict,
        fail_on,
        quiet,
    } = Cli::parse().command;
    let reader: Box<dyn Read> = if file == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(&file).map_err(|e| format!("{file:?}: {e}"))?)
    };
    let mut bytes = Vec::new();
    reader.take(4194305).read_to_end(&mut bytes)?;
    if bytes.len() > 4194304 {
        return Err("input exceeds 4 MiB".into());
    }
    let doc: Value = serde_json::from_slice(&bytes)?;
    let (tools, path) = ["", "/tools", "/result/tools"]
        .into_iter()
        .find_map(|p| Some((doc.pointer(p)?.as_array()?, p)))
        .ok_or("expected an array, tools array or result.tools array")?;
    if tools.len() > 4096 {
        return Err("maximum 4096 tools".into());
    }
    let mut r = Report {
        tools: tools.len(),
        ..Default::default()
    };
    analyzer::inspect(tools, path, &mut r)?;
    r.failed = !matches!(fail_on, Threshold::Never)
        && (r.errors > 0 || r.warnings > 0 && (strict || matches!(fail_on, Threshold::Warning)));
    if quiet {
        r.findings.clear()
    }
    let mut out = io::stdout().lock();
    match format {
        Format::Json => serde_json::to_writer_pretty(&mut out, &r)?,
        Format::Text => {
            for f in r.findings {
                writeln!(
                    out,
                    "{} {} {} at {:?} ({:?})\n  {}. {}",
                    f.severity,
                    f.rule,
                    f.title,
                    f.pointer,
                    f.tool.as_deref().unwrap_or("unnamed"),
                    f.explanation,
                    f.remediation
                )?;
            }
            write!(
                out,
                "Tools inspected: {} | {} errors | {} warnings | {} info | {}",
                r.tools,
                r.errors,
                r.warnings,
                r.info,
                if r.failed { "FAILED" } else { "PASSED" }
            )?;
        }
    }
    writeln!(out)?;
    Ok(r.failed)
}
fn main() -> ExitCode {
    match run() {
        Ok(f) => ExitCode::from(u8::from(f)),
        Err(e) => {
            eprintln!("mcp-lens: {e}");
            ExitCode::from(2)
        }
    }
}
