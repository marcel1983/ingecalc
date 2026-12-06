// SPDX-License-Identifier: GPL-3.0-or-later

//! Vector and matrix results of a document as table columns, for the CSV
//! export and the "Resultados" sheet of the Excel export.

use doc_core::{DataCell, Dataset, Document, Region};
use math_ast::Expr;
use math_numeric::Value;

use crate::ExportError;

/// One exported column: a vector result, or one column of a matrix result.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ResultColumn {
    pub header: String,
    pub values: Vec<f64>,
}

/// Columns for every variable whose value is a vector or a matrix, in
/// document order. Vectors give one column named like the variable; a matrix
/// `M` gives `M[:,1]`, `M[:,2]`…
pub(crate) fn result_columns(document: &Document) -> Vec<ResultColumn> {
    let items = math_items(document);
    let constants = document
        .settings
        .custom_constants
        .iter()
        .map(|constant| (constant.name.clone(), constant.expression.clone()))
        .collect::<Vec<_>>();
    let preferences = math_eval::UnitPreferences::new(
        document.settings.units.clone(),
        document.settings.unit_overrides.clone(),
    );
    let results = math_eval::evaluate_document_with_data_and_preferences(
        &items,
        &constants,
        &data_import::dataset_variables(&document.datasets),
        &preferences,
    );

    let mut columns = Vec::new();
    for ((_, text), evaluation) in items.iter().zip(results) {
        let Ok(Expr::Assign { name, .. }) = math_parse::parse(text.trim()) else {
            continue;
        };
        let (rows, unit) = match evaluation.result {
            Ok(Value::Matrix(rows)) => (rows, String::new()),
            // Values with units are written in their display unit, which
            // goes in the header as the importer expects: "M (kN·m)".
            Ok(Value::UnitMatrix(matrix)) => {
                let unit = format!(" ({})", matrix.unit.symbol);
                (matrix.display_rows(), unit)
            }
            _ => continue,
        };
        let width = rows.first().map(Vec::len).unwrap_or(0);
        if rows.len() == 1 || width == 1 {
            columns.push(ResultColumn {
                header: format!("{name}{unit}"),
                values: rows.into_iter().flatten().collect(),
            });
        } else {
            for column in 0..width {
                columns.push(ResultColumn {
                    header: format!("{name}[:,{}]{unit}", column + 1),
                    values: rows.iter().map(|row| row[column]).collect(),
                });
            }
        }
    }
    columns
}

/// Math regions in reading order: page by page, top to bottom, left to right.
fn math_items(document: &Document) -> Vec<(String, String)> {
    let mut items = Vec::new();
    for page in &document.pages {
        let mut regions = page
            .regions
            .iter()
            .filter_map(|region| match region {
                Region::Math(math) if !math.ascii.trim().is_empty() => Some(math),
                _ => None,
            })
            .collect::<Vec<_>>();
        regions.sort_by(|left, right| {
            left.y
                .total_cmp(&right.y)
                .then_with(|| left.x.total_cmp(&right.x))
        });
        items.extend(
            regions
                .into_iter()
                .map(|math| (math.id.clone(), math.ascii.trim().to_string())),
        );
    }
    items
}

/// CSV with one column per vector result, separated by `;` and with a
/// decimal comma, as Excel expects with Spanish regional settings. Starts
/// with a UTF-8 byte order mark so Excel reads accents correctly.
pub fn export_results_csv(document: &Document) -> Result<Vec<u8>, ExportError> {
    let columns = result_columns(document);
    if columns.is_empty() {
        return Err(ExportError::Unsupported(
            "el documento no tiene resultados vectoriales para exportar a CSV; \
             define un vector o una matriz con :="
                .into(),
        ));
    }

    let mut csv = String::from("\u{feff}");
    csv.push_str(
        &columns
            .iter()
            .map(|column| csv_text(&column.header))
            .collect::<Vec<_>>()
            .join(";"),
    );
    csv.push_str("\r\n");
    let rows = columns
        .iter()
        .map(|column| column.values.len())
        .max()
        .unwrap_or(0);
    for row in 0..rows {
        let line = columns
            .iter()
            .map(|column| {
                column
                    .values
                    .get(row)
                    .map(|value| csv_number(*value))
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(";");
        csv.push_str(&line);
        csv.push_str("\r\n");
    }
    Ok(csv.into_bytes())
}

/// Number with a decimal comma and no thousands separator.
pub(crate) fn csv_number(value: f64) -> String {
    if value.is_finite() {
        value.to_string().replace('.', ",")
    } else {
        String::new()
    }
}

fn csv_text(text: &str) -> String {
    if text.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

/// Cells of an imported dataset, header row first.
pub(crate) fn dataset_rows(dataset: &Dataset) -> Vec<Vec<DataCell>> {
    let mut rows = vec![dataset
        .columns
        .iter()
        .map(|column| DataCell::Text(column.header.clone()))
        .collect::<Vec<_>>()];
    rows.extend(dataset.rows.iter().cloned());
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use doc_core::MathRegion;

    fn document(lines: &[&str]) -> Document {
        let mut document = Document::default();
        document.pages[0].regions = lines
            .iter()
            .enumerate()
            .map(|(index, ascii)| {
                Region::Math(MathRegion {
                    id: format!("m{index}"),
                    x: 60.0,
                    y: 60.0 + index as f64 * 50.0,
                    w: 300.0,
                    h: 40.0,
                    source: String::new(),
                    ascii: (*ascii).into(),
                    pinned: false,
                })
            })
            .collect();
        document
    }

    #[test]
    fn collects_vector_and_matrix_results() {
        let document = document(&[
            "a := 3",
            "v := [1;2;3]",
            "w := for(i, 1, 2, i*a)",
            "M := [1,2;3,4]",
            "v[2]",
        ]);
        let columns = result_columns(&document);
        let headers: Vec<_> = columns.iter().map(|c| c.header.as_str()).collect();
        assert_eq!(headers, ["v", "w", "M[:,1]", "M[:,2]"]);
        assert_eq!(columns[1].values, [3.0, 6.0]);
        assert_eq!(columns[3].values, [2.0, 4.0]);
    }

    #[test]
    fn writes_spanish_csv() {
        let document = document(&["v := [1.5;2]", "w := [10]"]);
        let csv = String::from_utf8(export_results_csv(&document).unwrap()).unwrap();
        assert_eq!(csv, "\u{feff}v;w\r\n1,5;10\r\n2;\r\n");
    }

    #[test]
    fn csv_without_vectors_is_an_error() {
        let document = document(&["a := 3"]);
        assert!(export_results_csv(&document).is_err());
    }
}

#[cfg(test)]
mod round_trip {
    use doc_core::{Document, MathRegion, Region};

    /// A full case: import a Spanish CSV, compute with the new functions,
    /// export the results and read them back.
    #[test]
    fn csv_in_results_out_and_back() {
        let dir = std::env::temp_dir().join(format!("ingecalc-round-trip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("vigas.csv");
        std::fs::write(
            &source,
            "Viga;Luz (m);Carga (kN/m)\nV-101;4,50;12,5\nV-102;6,00;18,0\nV-103;5,25;15,75\n",
        )
        .unwrap();

        let mut document = Document::default();
        document.settings.units = "original".into();
        document.datasets.push(
            data_import::import_file(
                &source,
                &data_import::ImportOptions {
                    name: "vigas".into(),
                    ..Default::default()
                },
                Some(&dir),
            )
            .unwrap(),
        );
        document.pages[0].regions = [
            "n := length(vigas_Luz)",
            "M := for(i, 1, n, vigas_Carga[i]*vigas_Luz[i]^2/8)",
            "largas := find(x, vigas_Luz, x > 5 m)",
        ]
        .iter()
        .enumerate()
        .map(|(index, ascii)| {
            Region::Math(MathRegion {
                id: format!("m{index}"),
                x: 60.0,
                y: 60.0 + index as f64 * 50.0,
                w: 300.0,
                h: 40.0,
                source: String::new(),
                ascii: (*ascii).into(),
                pinned: false,
            })
        })
        .collect();

        let output = dir.join("resultados.csv");
        std::fs::write(&output, crate::export_results_csv(&document).unwrap()).unwrap();
        let back = data_import::import_file(
            &output,
            &data_import::ImportOptions {
                name: "res".into(),
                ..Default::default()
            },
            Some(&dir),
        )
        .unwrap();
        assert_eq!(back.columns[0].key, "M");
        assert_eq!(back.columns[0].unit.as_deref(), Some("kN·m"));
        assert_eq!(
            back.numeric_column(0),
            Some(vec![31.640625, 81.0, 54.263671875])
        );
        assert_eq!(back.rows[1][1], doc_core::DataCell::Number(3.0));

        let workbook = crate::export_xlsx(&document).unwrap();
        let path = dir.join("resultados.xlsx");
        std::fs::write(&path, workbook).unwrap();
        let sheet = data_import::import_file(
            &path,
            &data_import::ImportOptions {
                name: "hoja".into(),
                sheet: Some("Resultados".into()),
                ..Default::default()
            },
            Some(&dir),
        )
        .unwrap();
        assert_eq!(sheet.numeric_column(0), back.numeric_column(0));
        let copy = data_import::import_file(
            &path,
            &data_import::ImportOptions {
                name: "copia".into(),
                sheet: Some("Datos vigas".into()),
                ..Default::default()
            },
            Some(&dir),
        )
        .unwrap();
        assert_eq!(copy.rows, document.datasets[0].rows);
    }
}
