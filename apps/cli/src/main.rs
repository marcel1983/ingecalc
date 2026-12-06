// SPDX-License-Identifier: GPL-3.0-or-later

use clap::{Parser, Subcommand};
use serde_json::json;

#[derive(Parser)]
#[command(name = "ingecalc", version, about = "IngeCalc command line interface")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Evaluate a MathJSON expression.
    Eval {
        /// MathJSON value, for example: '["Add", 2, 2]'
        mathjson: String,
    },
    /// Evaluate a compact ASCII-math expression.
    EvalText {
        /// Expression, for example: '2 + 3 * 4'
        expression: String,
    },
    /// Validate a .smj document.
    Validate {
        /// Path to the document.
        path: String,
    },
    /// Evaluate all math regions in document order.
    EvalDocument {
        /// Path to the .smj document.
        input: String,
    },
    /// Import a CSV or spreadsheet table into a document. A copy of the data
    /// is stored in the document and is available in formulas by its name.
    ImportData {
        /// Path to the .smj document (it is updated in place).
        input: String,
        /// CSV, TSV, XLSX, XLSM, XLS or ODS file to import.
        file: String,
        /// Name used in formulas, for example "cargas".
        #[arg(long)]
        name: String,
        /// Worksheet name (spreadsheets only; first sheet by default).
        #[arg(long)]
        sheet: Option<String>,
        /// Cell range such as A1:D20 (spreadsheets only).
        #[arg(long)]
        range: Option<String>,
    },
    /// Read again the source files of every imported table in a document.
    RefreshData {
        /// Path to the .smj document (it is updated in place).
        input: String,
    },
    /// Export a document to LaTeX, ODT or PDF.
    Export {
        /// Path to the .smj document.
        input: String,
        /// Output format: "latex", "odt", "xlsx", "csv" (vector results) or "pdf".
        format: String,
        /// Output file path.
        output: String,
        /// Optional LaTeX engine path for PDF export.
        #[arg(long)]
        engine: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Eval { mathjson } => {
            let value: serde_json::Value = match serde_json::from_str(&mathjson) {
                Ok(value) => value,
                Err(error) => {
                    eprintln!(
                        "{}",
                        json!({"ok": false, "error": format!("invalid JSON: {error}")})
                    );
                    std::process::exit(2);
                }
            };

            let result = math_json::from_value(&value)
                .map_err(|error| error.to_string())
                .and_then(|expr| math_eval::evaluate(&expr).map_err(|error| error.to_string()));

            match result {
                Ok(value) => println!(
                    "{}",
                    json!({"ok": true, "value": value.display(), "raw": value})
                ),
                Err(error) => {
                    eprintln!("{}", json!({"ok": false, "error": error}));
                    std::process::exit(1);
                }
            }
        }
        Commands::EvalText { expression } => {
            let result = math_parse::parse(&expression)
                .map_err(|error| error.to_string())
                .and_then(|expr| math_eval::evaluate(&expr).map_err(|error| error.to_string()));

            match result {
                Ok(value) => println!(
                    "{}",
                    json!({"ok": true, "value": value.display(), "raw": value})
                ),
                Err(error) => {
                    eprintln!("{}", json!({"ok": false, "error": error}));
                    std::process::exit(1);
                }
            }
        }
        Commands::Validate { path } => match doc_json::load(&path) {
            Ok(document) => println!(
                "{}",
                json!({
                    "ok": true,
                    "title": document.metadata.title,
                    "pages": document.pages.len()
                })
            ),
            Err(error) => {
                eprintln!("{}", json!({"ok": false, "error": error.to_string()}));
                std::process::exit(1);
            }
        },
        Commands::ImportData {
            input,
            file,
            name,
            sheet,
            range,
        } => {
            let mut document = load_or_exit(&input);
            let options = data_import::ImportOptions {
                name: name.clone(),
                sheet,
                range,
                header: data_import::HeaderMode::Auto,
            };
            let document_dir = document_dir(&input);
            match data_import::import_file(
                std::path::Path::new(&file),
                &options,
                document_dir.as_deref(),
            ) {
                Ok(dataset) => {
                    let skipped = data_import::non_numeric_columns(&dataset);
                    let summary = json!({
                        "ok": true,
                        "name": dataset.name,
                        "rows": dataset.rows.len(),
                        "columns": dataset
                            .columns
                            .iter()
                            .map(|column| json!({
                                "header": column.header,
                                "variable": format!("{}_{}", dataset.name, column.key),
                                "unit": column.unit,
                            }))
                            .collect::<Vec<_>>(),
                        "nonNumericColumns": skipped,
                    });
                    document.datasets.retain(|existing| existing.name != name);
                    document.datasets.push(dataset);
                    save_or_exit(&input, &document);
                    println!("{summary}");
                }
                Err(error) => {
                    eprintln!("{}", json!({"ok": false, "error": error.to_string()}));
                    std::process::exit(1);
                }
            }
        }
        Commands::RefreshData { input } => {
            let mut document = load_or_exit(&input);
            let document_dir = document_dir(&input);
            let mut report = Vec::new();
            for dataset in &mut document.datasets {
                match data_import::refresh_dataset(dataset, document_dir.as_deref()) {
                    Ok(fresh) => {
                        *dataset = fresh;
                        report.push(json!({"name": dataset.name, "ok": true}));
                    }
                    Err(error) => report.push(json!({
                        "name": dataset.name,
                        "ok": false,
                        "error": error.to_string(),
                    })),
                }
            }
            save_or_exit(&input, &document);
            println!("{}", json!({"ok": true, "datasets": report}));
        }
        Commands::EvalDocument { input } => {
            let document = match doc_json::load(&input) {
                Ok(document) => document,
                Err(error) => {
                    eprintln!("{}", json!({"ok": false, "error": error.to_string()}));
                    std::process::exit(1);
                }
            };

            let mut items = Vec::new();
            for page in &document.pages {
                let mut regions = page
                    .regions
                    .iter()
                    .filter_map(|region| match region {
                        doc_core::Region::Math(math) => Some(math),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                regions.sort_by(|left, right| {
                    left.y
                        .total_cmp(&right.y)
                        .then_with(|| left.x.total_cmp(&right.x))
                });
                for math in regions {
                    if !math.ascii.trim().is_empty() {
                        items.push((math.id.clone(), math.ascii.trim().to_string()));
                    }
                }
            }

            let numbers = math_eval::NumberFormat::from_settings(
                &document.settings.notation,
                document.settings.precision,
                document.settings.trim_zeros,
                &document.settings.fractions,
            );
            let constants = document
                .settings
                .custom_constants
                .iter()
                .map(|constant| (constant.name.clone(), constant.expression.clone()))
                .collect::<Vec<_>>();
            let results = math_eval::evaluate_document_with_data_and_preferences(
                &items,
                &constants,
                &data_import::dataset_variables(&document.datasets),
                &math_eval::UnitPreferences::new(
                    document.settings.units.clone(),
                    document.settings.unit_overrides.clone(),
                ),
            )
            .into_iter()
            .map(|evaluation| match evaluation.result {
                Ok(value) => json!({
                    "id": evaluation.id,
                    "value": value.display_with_format(&numbers),
                    "error": null
                }),
                Err(error) => json!({
                    "id": evaluation.id,
                    "value": null,
                    "error": error.to_string()
                }),
            })
            .collect::<Vec<_>>();

            println!("{}", json!({"ok": true, "results": results}));
        }
        Commands::Export {
            input,
            format,
            output,
            engine,
        } => {
            let document = match doc_json::load(&input) {
                Ok(document) => document,
                Err(error) => {
                    eprintln!("{}", json!({"ok": false, "error": error.to_string()}));
                    std::process::exit(1);
                }
            };

            let result = match format.to_ascii_lowercase().as_str() {
                "latex" | "tex" => export::export_latex(&document, std::path::Path::new(&output)),
                "odt" => export::export_odt(&document).and_then(|bytes| {
                    std::fs::write(&output, bytes).map_err(export::ExportError::from)
                }),
                "xlsx" => export::export_xlsx(&document).and_then(|bytes| {
                    std::fs::write(&output, bytes).map_err(export::ExportError::from)
                }),
                "csv" => export::export_results_csv(&document).and_then(|bytes| {
                    std::fs::write(&output, bytes).map_err(export::ExportError::from)
                }),
                "pdf" | "pdf-latex" => export::export_pdf_latex(
                    &document,
                    std::path::Path::new(&output),
                    engine.as_deref().map(std::path::Path::new),
                ),
                other => {
                    eprintln!(
                        "{}",
                        json!({"ok": false, "error": format!("unsupported format: {other}")})
                    );
                    std::process::exit(2);
                }
            };

            match result {
                Ok(()) => println!(
                    "{}",
                    json!({"ok": true, "format": format, "output": output})
                ),
                Err(error) => {
                    eprintln!("{}", json!({"ok": false, "error": error.to_string()}));
                    std::process::exit(1);
                }
            }
        }
    }
}

fn load_or_exit(path: &str) -> doc_core::Document {
    doc_json::load(path).unwrap_or_else(|error| {
        eprintln!("{}", json!({"ok": false, "error": error.to_string()}));
        std::process::exit(1);
    })
}

fn save_or_exit(path: &str, document: &doc_core::Document) {
    if let Err(error) = doc_json::save(path, document) {
        eprintln!("{}", json!({"ok": false, "error": error.to_string()}));
        std::process::exit(1);
    }
}

fn document_dir(path: &str) -> Option<std::path::PathBuf> {
    std::fs::canonicalize(path)
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
}
