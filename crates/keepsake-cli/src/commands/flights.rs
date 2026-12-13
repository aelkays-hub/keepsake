//! `keepsake flights export|preview|import|status` (ADR-075): the flight
//! matching export and import, as in Tools → Flight matching.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::json;

use keepsake_core::flights::export::{self, ExportOptions};
use keepsake_core::flights::import;
use keepsake_core::probe::{ExifTool, ToolPaths};

use super::common::{cancel_flag, path_str, Ctx, EXIT_OK, EXIT_PROBLEMS};

#[derive(Subcommand)]
pub enum FlightsAction {
    /// Write the CSV for flight matching (EXIF read from the originals;
    /// they are only read).
    Export {
        /// Where to write (default: keepsake_flight_export_YYYYMMDD.csv here).
        #[arg(long, value_name = "PATH")]
        out: Option<PathBuf>,
        /// Every photo, not only aircraft photos.
        #[arg(long)]
        all_photos: bool,
        /// First capture day.
        #[arg(long, default_value = export::SINCE, value_name = "YYYY-MM-DD")]
        since: String,
    },
    /// The dry run of an import: what it would do. Writes nothing.
    Preview { file: PathBuf },
    /// Import a matches file (backs the catalog up first).
    Import {
        file: PathBuf,
        /// Write: without it, only the dry run is shown.
        #[arg(long)]
        yes: bool,
    },
    /// Kept matches by status and review.
    Status,
}

pub fn run(ctx: &Ctx, action: FlightsAction) -> Result<u8> {
    let lib = ctx.library()?;
    match action {
        FlightsAction::Export {
            out,
            all_photos,
            since,
        } => {
            let since = super::common::day(&since)?;
            let cat = lib.open_catalog()?;
            let tools = ToolPaths::discover();
            let et = ExifTool::start(&tools.exiftool, std::time::Duration::from_secs(60))
                .context("ExifTool is needed to read the photos (run scripts/setup)")?;
            let out = out.unwrap_or_else(|| {
                PathBuf::from(export::default_file_name(chrono::Local::now().date_naive()))
            });
            let opts = ExportOptions {
                since,
                aviation_only: !all_photos,
            };
            let quiet = ctx.json;
            let (rows, s) = export::build(
                &cat,
                &lib,
                &et,
                &opts,
                &mut |done, total| {
                    if !quiet {
                        eprint!("\rread {done} of {total}");
                    }
                },
                cancel_flag(),
            )?;
            if !quiet {
                eprintln!();
            }
            export::write_csv(&rows, &out)
                .with_context(|| format!("could not write {}", out.display()))?;
            ctx.emit(
                &json!({
                    "path": path_str(&out),
                    "rows": s.rows,
                    "with_registration": s.with_registration,
                    "missing_capture_time": s.missing_capture_time,
                    "from_catalog": s.from_catalog,
                    "first_date": s.first_date,
                    "last_date": s.last_date,
                    "by_camera": s.by_camera,
                }),
                || {
                    println!("wrote {}", path_str(&out));
                    println!("rows exported:          {}", s.rows);
                    println!("with a registration:    {}", s.with_registration);
                    println!("missing capture time:   {}", s.missing_capture_time);
                    println!("drive offline (catalog): {}", s.from_catalog);
                    println!(
                        "dates:                  {} to {}",
                        s.first_date.as_deref().unwrap_or("-"),
                        s.last_date.as_deref().unwrap_or("-")
                    );
                    for (camera, n) in &s.by_camera {
                        println!("  {n:>7}  {camera}");
                    }
                },
            )?;
            Ok(EXIT_OK)
        }
        FlightsAction::Preview { file } => {
            let bytes = std::fs::read(&file)
                .with_context(|| format!("could not read {}", file.display()))?;
            let cat = lib.open_catalog()?;
            let p = import::preview(&cat, &bytes)?;
            print_preview(ctx, &p)?;
            Ok(if p.problems.is_empty() {
                EXIT_OK
            } else {
                EXIT_PROBLEMS
            })
        }
        FlightsAction::Import { file, yes } => {
            let bytes = std::fs::read(&file)
                .with_context(|| format!("could not read {}", file.display()))?;
            let mut cat = lib.open_catalog()?;
            let p = import::preview(&cat, &bytes)?;
            print_preview(ctx, &p)?;
            if !yes {
                bail!("dry run only: run again with --yes to write");
            }
            let name = file
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let backup = import::backup_path(lib.root(), chrono::Utc::now());
            let done = import::apply(&mut cat, &bytes, &name, &p.file_blake3, &backup)?;
            ctx.emit(
                &json!({ "imported": done.preview.to_write, "backup": path_str(&done.backup) }),
                || {
                    println!(
                        "imported {} matches; the catalog was copied to {}",
                        done.preview.to_write,
                        path_str(&done.backup)
                    );
                },
            )?;
            Ok(EXIT_OK)
        }
        FlightsAction::Status => {
            let cat = lib.open_catalog()?;
            let c = cat.read(|tx| tx.flight_match().counts())?;
            ctx.emit(
                &json!({
                    "by_status": c.by_status,
                    "by_review": c.by_review,
                    "conflicts": c.conflicts,
                }),
                || {
                    for (s, n) in &c.by_status {
                        println!("{s:<10} {n:>7}");
                    }
                    for (s, n) in &c.by_review {
                        println!("{s:<10} {n:>7}  (review)");
                    }
                    println!("conflicts  {:>7}", c.conflicts);
                },
            )?;
            Ok(EXIT_OK)
        }
    }
}

fn print_preview(ctx: &Ctx, p: &import::Preview) -> Result<()> {
    ctx.emit(
        &json!({
            "rows_in_file": p.rows_in_file,
            "to_write": p.to_write,
            "by_status": p.by_status,
            "new": p.new,
            "changed": p.changed,
            "unchanged": p.unchanged,
            "conflicts": p.conflicts.iter().map(|c| json!({
                "photo_id": c.asset_id.to_string(),
                "line": c.line,
                "file_name": c.file_name,
                "why": c.why,
            })).collect::<Vec<_>>(),
            "unknown_ids": p.unknown_ids,
            "problems": p.problems,
            "warnings": p.warnings,
        }),
        || {
            println!("rows in file:   {}", p.rows_in_file);
            println!(
                "to write:       {} ({} new, {} changed, {} unchanged)",
                p.to_write, p.new, p.changed, p.unchanged
            );
            for (s, n) in &p.by_status {
                println!("  {s:<10} {n:>7}");
            }
            println!("conflicts:      {}", p.conflicts.len());
            for c in &p.conflicts {
                println!(
                    "  line {}: {} — {}",
                    c.line,
                    c.file_name.as_deref().unwrap_or("?"),
                    c.why
                );
            }
            println!("unknown photo_ids: {}", p.unknown_ids.len());
            for u in &p.unknown_ids {
                println!("  {u}");
            }
            for x in p.problems.iter().chain(&p.warnings) {
                println!("! {x}");
            }
        },
    )
}
