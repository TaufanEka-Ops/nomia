use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use countimo_codegen::{check_outputs, generate_all, write_outputs};
use countimo_metadata::MetadataRegistry;

#[derive(Parser)]
#[command(
    name = "countimo-codegen",
    about = "Generator skema Clean-Room Countimo"
)]
struct Cli {
    #[arg(long, default_value = "specs")]
    specs_dir: PathBuf,

    #[arg(long, default_value = ".")]
    out_root: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate PostgreSQL migrations, Rust manifest, and React UI schemas.
    Generate,
    /// Verify generated outputs on disk match `specs/` with zero drift.
    Check,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let registry = match MetadataRegistry::load_from_dir(&cli.specs_dir) {
        Ok(reg) => reg,
        Err(err) => {
            eprintln!("Gagal memuat specs dari {}: {err}", cli.specs_dir.display());
            return ExitCode::FAILURE;
        }
    };

    let output = match generate_all(&registry) {
        Ok(out) => out,
        Err(err) => {
            eprintln!("Gagal membangkitkan output: {err}");
            return ExitCode::FAILURE;
        }
    };

    match cli.command {
        Commands::Generate => match write_outputs(&output, &cli.out_root) {
            Ok(()) => {
                println!(
                    "countimo-codegen: generated {} berkas ({}/{} DocType, {} tabel fisik, {} single)",
                    output.files.len(),
                    output.audit.doctype_count,
                    output.audit.doctype_count,
                    output.audit.physical_table_count,
                    output.audit.single_count,
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("Gagal menulis berkas output: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Check => match check_outputs(&output, &cli.out_root) {
            Ok(()) => {
                println!(
                    "{}/{} DocType up-to-date, 0 drift, 0 errors",
                    output.audit.doctype_count, output.audit.doctype_count
                );
                ExitCode::SUCCESS
            }
            Err(drifts) => {
                eprintln!("Terdeteksi {} drift pada hasil generator:", drifts.len());
                for d in drifts {
                    eprintln!("  - {}: {}", d.path, d.reason);
                }
                ExitCode::FAILURE
            }
        },
    }
}
