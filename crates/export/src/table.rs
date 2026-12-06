// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns a table region into text blocks that every exporter already renders.

use crate::html::{Block, Run, Table, TableCell, TableRow};
use doc_core::{DataCell, Document, TableRegion};

pub(crate) fn table_region_blocks(document: &Document, region: &TableRegion) -> Vec<Block> {
    let Some(dataset) = document.dataset(&region.dataset) else {
        return vec![Block::Paragraph(vec![italic(format!(
            "[Tabla de datos no encontrada: {}]",
            region.dataset
        ))])];
    };

    let mut caption = format!("Tabla {} · {}", dataset.name, dataset.source.path);
    if let Some(sheet) = &dataset.source.sheet {
        caption.push_str(&format!(" · {sheet}"));
    }
    if let Some(range) = &dataset.source.range {
        caption.push_str(&format!(" · {range}"));
    }

    let header = TableRow {
        cells: dataset
            .columns
            .iter()
            .map(|column| TableCell {
                runs: vec![plain(column.header.clone())],
                header: true,
            })
            .collect(),
    };
    let shown = region.max_rows.min(dataset.rows.len());
    let mut rows = vec![header];
    rows.extend(dataset.rows.iter().take(shown).map(|row| {
        TableRow {
            cells: (0..dataset.columns.len())
                .map(|index| TableCell {
                    runs: vec![plain(cell_text(row.get(index)))],
                    header: false,
                })
                .collect(),
        }
    }));

    let mut blocks = vec![
        Block::Paragraph(vec![italic(caption)]),
        Block::Table(Table { rows }),
    ];
    let hidden = dataset.rows.len() - shown;
    if hidden > 0 {
        let rows = if hidden == 1 { "fila" } else { "filas" };
        blocks.push(Block::Paragraph(vec![italic(format!(
            "… y {hidden} {rows} más ({} en total)",
            dataset.rows.len()
        ))]));
    }
    blocks
}

pub(crate) fn cell_text(cell: Option<&DataCell>) -> String {
    match cell {
        Some(DataCell::Number(value)) => value.to_string(),
        Some(DataCell::Text(text)) => text.clone(),
        Some(DataCell::Empty) | None => String::new(),
    }
}

fn plain(text: String) -> Run {
    Run {
        text,
        ..Run::default()
    }
}

fn italic(text: String) -> Run {
    Run {
        text,
        italic: true,
        ..Run::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use doc_core::{Dataset, DatasetColumn, DatasetSource, Region};

    fn document_with_table(max_rows: usize) -> (Document, TableRegion) {
        let mut document = Document::default();
        document.datasets.push(Dataset {
            name: "vigas".into(),
            source: DatasetSource {
                path: "datos/vigas.csv".into(),
                kind: "csv".into(),
                ..DatasetSource::default()
            },
            columns: vec![
                DatasetColumn {
                    header: "Viga".into(),
                    key: "Viga".into(),
                    unit: None,
                },
                DatasetColumn {
                    header: "Luz (m)".into(),
                    key: "Luz".into(),
                    unit: Some("m".into()),
                },
            ],
            rows: vec![
                vec![DataCell::Text("V-101".into()), DataCell::Number(4.5)],
                vec![DataCell::Text("V-102".into()), DataCell::Number(6.0)],
                vec![DataCell::Text("V-103".into()), DataCell::Empty],
            ],
        });
        let region = TableRegion {
            id: "t1".into(),
            x: 60.0,
            y: 400.0,
            w: 400.0,
            h: 200.0,
            dataset: "vigas".into(),
            max_rows,
            pinned: false,
        };
        document.pages[0]
            .regions
            .push(Region::Table(region.clone()));
        (document, region)
    }

    #[test]
    fn builds_caption_table_and_hidden_row_note() {
        let (document, region) = document_with_table(2);
        let blocks = table_region_blocks(&document, &region);
        assert_eq!(blocks.len(), 3);
        let Block::Table(table) = &blocks[1] else {
            panic!("expected a table");
        };
        assert_eq!(table.rows.len(), 3, "header and two rows");
        assert_eq!(table.rows[1].cells[1].runs[0].text, "4.5");
        let Block::Paragraph(note) = &blocks[2] else {
            panic!("expected the note");
        };
        assert!(note[0].text.contains("1 fila más"));
    }

    #[test]
    fn missing_dataset_is_reported_in_the_export() {
        let (document, mut region) = document_with_table(10);
        region.dataset = "otra".into();
        let blocks = table_region_blocks(&document, &region);
        assert!(matches!(&blocks[0], Block::Paragraph(runs) if runs[0].text.contains("otra")));
    }

    #[test]
    fn exports_table_regions() {
        let (document, _) = document_with_table(10);
        let odt = crate::export_odt(&document).expect("odt export");
        assert!(!odt.is_empty());
        let xlsx = crate::export_xlsx(&document).expect("xlsx export");
        assert!(!xlsx.is_empty());
    }
}
