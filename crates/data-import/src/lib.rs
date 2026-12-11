// SPDX-License-Identifier: GPL-3.0-or-later

//! Import of tabular data (CSV, XLSX, XLS, ODS) into IngeCalc documents.
//!
//! A table is read once from its source file and stored inside the document
//! as a [`Dataset`]. Formulas use the stored copy, so a document keeps
//! evaluating when the source file is moved or missing. [`refresh_dataset`]
//! reads the source again with the same options.
//!
//! In formulas a dataset named `cargas` becomes:
//! - `cargas`: matrix with every numeric column, in file order;
//! - `cargas_Carga`: column vector for the column whose header is `Carga`.

use calamine::{open_workbook_auto, Data, Reader};
use doc_core::{DataCell, Dataset, DatasetColumn, DatasetSource};
use math_numeric::{UnitMatrix, Value};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use thiserror::Error;

pub const KIND_CSV: &str = "csv";
pub const KIND_SPREADSHEET: &str = "spreadsheet";

#[derive(Debug, Error)]
pub enum ImportError {
    #[error("no se pudo leer el archivo {path}: {message}")]
    Io { path: String, message: String },
    #[error(
        "formato de archivo no soportado: {0}; usa .csv, .tsv, .txt, .xlsx, .xlsm, .xls u .ods"
    )]
    UnsupportedFormat(String),
    #[error("el nombre «{0}» no es válido; usa letras y números, empezando por una letra (sin espacios ni _)")]
    InvalidName(String),
    #[error("la hoja «{0}» no existe en el libro")]
    MissingSheet(String),
    #[error("el libro no tiene hojas")]
    NoSheets,
    #[error("rango no válido: {0}; usa la forma A1:D20")]
    InvalidRange(String),
    #[error("CSV no válido: {0}")]
    Csv(String),
    #[error("hoja de cálculo no válida: {0}")]
    Spreadsheet(String),
    #[error("la tabla importada está vacía")]
    Empty,
}

/// Whether the first row holds column names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HeaderMode {
    /// Use the first row as header when it holds only text.
    #[default]
    Auto,
    Yes,
    No,
}

#[derive(Debug, Clone, Default)]
pub struct ImportOptions {
    /// Name used in formulas.
    pub name: String,
    /// Worksheet name; the first sheet when absent. Ignored for CSV.
    pub sheet: Option<String>,
    /// Cell range such as `A1:D20`; the used area when absent. Ignored for CSV.
    pub range: Option<String>,
    pub header: HeaderMode,
}

/// Read a file and build a dataset. `document_dir` is the folder of the
/// document; the source path is stored relative to it when possible.
pub fn import_file(
    path: &Path,
    options: &ImportOptions,
    document_dir: Option<&Path>,
) -> Result<Dataset, ImportError> {
    validate_name(&options.name)?;
    let kind = kind_for_path(path)?;
    let (cells, sheet) = if kind == KIND_CSV {
        let bytes = std::fs::read(path).map_err(|error| io_error(path, error))?;
        (read_csv(&bytes)?, None)
    } else {
        let (cells, sheet) =
            read_spreadsheet(path, options.sheet.as_deref(), options.range.as_deref())?;
        (cells, Some(sheet))
    };

    let mut dataset = build_dataset(&options.name, cells, options.header)?;
    dataset.source = DatasetSource {
        path: stored_path(path, document_dir),
        kind: kind.into(),
        sheet,
        range: if kind == KIND_CSV {
            None
        } else {
            options
                .range
                .clone()
                .map(|range| range.trim().to_ascii_uppercase())
        },
        modified: modified_seconds(path),
    };
    Ok(dataset)
}

/// Read the source file of a dataset again, keeping its name and options.
pub fn refresh_dataset(
    dataset: &Dataset,
    document_dir: Option<&Path>,
) -> Result<Dataset, ImportError> {
    let path = resolve_source_path(&dataset.source.path, document_dir);
    let options = ImportOptions {
        name: dataset.name.clone(),
        sheet: dataset.source.sheet.clone(),
        range: dataset.source.range.clone(),
        header: HeaderMode::Auto,
    };
    import_file(&path, &options, document_dir)
}

/// True when the source file exists and changed since the dataset was read.
pub fn source_changed(dataset: &Dataset, document_dir: Option<&Path>) -> bool {
    let path = resolve_source_path(&dataset.source.path, document_dir);
    match (modified_seconds(&path), dataset.source.modified) {
        (Some(current), Some(stored)) => current != stored,
        (Some(_), None) => true,
        _ => false,
    }
}

pub fn resolve_source_path(stored: &str, document_dir: Option<&Path>) -> PathBuf {
    let path = PathBuf::from(stored);
    match document_dir {
        Some(dir) if path.is_relative() => dir.join(path),
        _ => path,
    }
}

/// Variables that a set of datasets adds to the evaluation environment.
pub fn dataset_variables(datasets: &[Dataset]) -> Vec<(String, Value)> {
    let mut variables = Vec::new();
    for dataset in datasets {
        if dataset.rows.is_empty() {
            continue;
        }
        let numeric: Vec<(usize, Vec<f64>)> = (0..dataset.columns.len())
            .filter_map(|index| {
                dataset
                    .numeric_column_with_gaps(index)
                    .map(|values| (index, values))
            })
            .collect();
        if numeric.is_empty() {
            continue;
        }

        let rows = (0..dataset.rows.len())
            .map(|row| numeric.iter().map(|(_, values)| values[row]).collect())
            .collect::<Vec<Vec<f64>>>();
        variables.push((dataset.name.clone(), Value::Matrix(rows)));

        for (index, values) in &numeric {
            let column: Vec<Vec<f64>> = values.iter().map(|value| vec![*value]).collect();
            let info = &dataset.columns[*index];
            // A column with a known unit in its header ("Luz (m)") carries
            // it into the calculations; unknown units keep plain numbers.
            let value = match info
                .unit
                .as_deref()
                .filter(|unit| !is_ambiguous_header_unit(unit))
                .and_then(math_eval::parse_unit)
            {
                Some(unit) => Value::UnitMatrix(UnitMatrix::from_display(column, unit)),
                None => Value::Matrix(column),
            };
            variables.push((format!("{}_{}", dataset.name, info.key), value));
        }
    }
    variables
}

/// Headers of the columns that hold text (or no numbers at all). They are
/// kept in the document but are not available in formulas yet. Empty cells
/// in a column of numbers are missing data (`NaN`) and do not exclude it.
pub fn non_numeric_columns(dataset: &Dataset) -> Vec<String> {
    (0..dataset.columns.len())
        .filter(|&index| dataset.numeric_column_with_gaps(index).is_none())
        .map(|index| dataset.columns[index].header.clone())
        .collect()
}

pub fn validate_name(name: &str) -> Result<(), ImportError> {
    let mut chars = name.chars();
    let valid = matches!(chars.next(), Some(first) if first.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric());
    if valid {
        Ok(())
    } else {
        Err(ImportError::InvalidName(name.into()))
    }
}

fn kind_for_path(path: &Path) -> Result<&'static str, ImportError> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "csv" | "tsv" | "txt" => Ok(KIND_CSV),
        "xlsx" | "xlsm" | "xlsb" | "xls" | "ods" => Ok(KIND_SPREADSHEET),
        _ => Err(ImportError::UnsupportedFormat(path.display().to_string())),
    }
}

fn io_error(path: &Path, error: impl std::fmt::Display) -> ImportError {
    ImportError::Io {
        path: path.display().to_string(),
        message: error.to_string(),
    }
}

fn stored_path(path: &Path, document_dir: Option<&Path>) -> String {
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if let Some(dir) = document_dir {
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        if let Ok(relative) = path.strip_prefix(&dir) {
            return relative.to_string_lossy().replace('\\', "/");
        }
    }
    let text = path.to_string_lossy().into_owned();
    // Windows canonical paths start with \\?\; keep the familiar form.
    text.strip_prefix(r"\\?\")
        .map(str::to_owned)
        .unwrap_or(text)
}

fn modified_seconds(path: &Path) -> Option<u64> {
    std::fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs())
}

// ---------------------------------------------------------------------------
// CSV

/// Parse CSV bytes. The delimiter (`,`, `;` or tab) is detected from the
/// first line. With `;` or tab, a decimal comma is accepted (`12,5`), as in
/// files saved by Excel with Spanish regional settings. Text that is not
/// UTF-8 is read as Windows-1252/Latin-1.
pub fn read_csv(bytes: &[u8]) -> Result<Vec<Vec<DataCell>>, ImportError> {
    let text = decode_text(bytes);
    let text = text.trim_start_matches('\u{feff}');
    let delimiter = detect_delimiter(text);
    let decimal_comma = delimiter != b',';

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());

    let mut fields: Vec<Vec<String>> = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|error| ImportError::Csv(error.to_string()))?;
        fields.push(record.iter().map(str::to_owned).collect());
    }

    let width = fields.iter().map(Vec::len).max().unwrap_or(0);
    let thousands = (0..width)
        .map(|column| decimal_comma && dots_group_thousands(&fields, column))
        .collect::<Vec<_>>();
    Ok(fields
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(column, field)| {
                    if thousands[column] && is_thousands_grouped(field.trim()) {
                        parse_cell(&field.replace('.', ""), decimal_comma)
                    } else {
                        parse_cell(field, decimal_comma)
                    }
                })
                .collect()
        })
        .collect())
}

/// In a file with a decimal comma, a dot in `1.500` groups thousands. The
/// column decides: the dots group thousands when the column also has
/// numbers with a decimal comma, or when every number with a dot is written
/// in groups of three (`1.500`, `12.000`). A column such as `5.2` or `0.125`
/// keeps the dot as the decimal point.
fn dots_group_thousands(rows: &[Vec<String>], column: usize) -> bool {
    let numbers = rows
        .iter()
        .filter_map(|row| row.get(column))
        .map(|field| field.trim())
        .filter(|field| parse_number(field, true).is_some());
    let mut with_dot = 0;
    for field in numbers {
        if field.contains(',') {
            return true;
        }
        if field.contains('.') {
            if !is_thousands_grouped(field) {
                return false;
            }
            with_dot += 1;
        }
    }
    with_dot > 0
}

/// `1.500`, `-12.000.000`: digits in groups of three after a first group of
/// one to three digits that does not start with zero.
fn is_thousands_grouped(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let mut groups = digits.split('.');
    let Some(first) = groups.next() else {
        return false;
    };
    let mut rest = groups.peekable();
    rest.peek().is_some()
        && (1..=3).contains(&first.len())
        && !first.starts_with('0')
        && first.chars().all(|c| c.is_ascii_digit())
        && rest.all(|group| group.len() == 3 && group.chars().all(|c| c.is_ascii_digit()))
}

fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().map(|&byte| windows_1252(byte)).collect(),
    }
}

fn windows_1252(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    match byte {
        0x80..=0x9f => HIGH[(byte - 0x80) as usize],
        _ => byte as char,
    }
}

fn detect_delimiter(text: &str) -> u8 {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    let mut counts = [(b';', 0usize), (b'\t', 0), (b',', 0)];
    let mut quoted = false;
    for c in line.chars() {
        if c == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        for (delimiter, count) in counts.iter_mut() {
            if c as u32 == *delimiter as u32 {
                *count += 1;
            }
        }
    }
    counts
        .iter()
        .max_by_key(|(_, count)| *count)
        .filter(|(_, count)| *count > 0)
        .map(|(delimiter, _)| *delimiter)
        // A single column: use `;` so that `4,5` reads as a decimal comma.
        .unwrap_or(b';')
}

/// Parse a text cell into a number when it is one.
pub fn parse_cell(field: &str, decimal_comma: bool) -> DataCell {
    let trimmed = field.trim();
    if trimmed.is_empty() {
        return DataCell::Empty;
    }
    match parse_number(trimmed, decimal_comma) {
        Some(value) => DataCell::Number(value),
        None => DataCell::Text(trimmed.to_owned()),
    }
}

fn parse_number(text: &str, decimal_comma: bool) -> Option<f64> {
    let looks_numeric = text
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | ',' | 'e' | 'E'))
        && text.chars().any(|c| c.is_ascii_digit());
    if !looks_numeric {
        return None;
    }
    let normalized = if decimal_comma && text.contains(',') {
        if text.matches(',').count() > 1 {
            return None;
        }
        text.replace('.', "").replace(',', ".")
    } else if text.contains(',') {
        return None;
    } else {
        text.to_owned()
    };
    normalized
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

// ---------------------------------------------------------------------------
// Spreadsheets

fn read_spreadsheet(
    path: &Path,
    sheet: Option<&str>,
    range: Option<&str>,
) -> Result<(Vec<Vec<DataCell>>, String), ImportError> {
    let mut workbook = open_workbook_auto(path).map_err(|error| io_error(path, error))?;
    let names = workbook.sheet_names().to_vec();
    let sheet_name = match sheet.map(str::trim).filter(|sheet| !sheet.is_empty()) {
        Some(sheet) => names
            .iter()
            .find(|name| name.as_str() == sheet)
            .or_else(|| names.iter().find(|name| name.eq_ignore_ascii_case(sheet)))
            .cloned()
            .ok_or_else(|| ImportError::MissingSheet(sheet.into()))?,
        None => names.first().cloned().ok_or(ImportError::NoSheets)?,
    };
    let data = workbook
        .worksheet_range(&sheet_name)
        .map_err(|error| ImportError::Spreadsheet(error.to_string()))?;

    let ((row_start, col_start), (row_end, col_end)) =
        match range.map(str::trim).filter(|range| !range.is_empty()) {
            Some(range) => parse_range(range)?,
            None => match (data.start(), data.end()) {
                (Some(start), Some(end)) => (start, end),
                _ => return Err(ImportError::Empty),
            },
        };

    let rows = (row_start..=row_end)
        .map(|row| {
            (col_start..=col_end)
                .map(|col| {
                    data.get_value((row, col))
                        .map(spreadsheet_cell)
                        .unwrap_or(DataCell::Empty)
                })
                .collect()
        })
        .collect();
    Ok((rows, sheet_name))
}

fn spreadsheet_cell(value: &Data) -> DataCell {
    match value {
        Data::Int(value) => DataCell::Number(*value as f64),
        Data::Float(value) if value.is_finite() => DataCell::Number(*value),
        Data::Float(_) => DataCell::Empty,
        Data::DateTime(value) => DataCell::Number(value.as_f64()),
        Data::String(text) | Data::DateTimeIso(text) | Data::DurationIso(text) => {
            parse_cell(text, false)
        }
        Data::Bool(value) => DataCell::Number(if *value { 1.0 } else { 0.0 }),
        Data::Error(error) => DataCell::Text(format!("#{error:?}")),
        Data::Empty => DataCell::Empty,
    }
}

/// Zero-based (row, column) of a cell.
pub type CellPosition = (u32, u32);

/// Parse `A1:D20` (or a single cell `B4`) into zero-based corners.
pub fn parse_range(range: &str) -> Result<(CellPosition, CellPosition), ImportError> {
    let invalid = || ImportError::InvalidRange(range.into());
    let cleaned = range.replace('$', "");
    let mut parts = cleaned.split(':');
    let start = parse_cell_ref(parts.next().ok_or_else(invalid)?).ok_or_else(invalid)?;
    let end = match parts.next() {
        Some(part) => parse_cell_ref(part).ok_or_else(invalid)?,
        None => start,
    };
    if parts.next().is_some() {
        return Err(invalid());
    }
    Ok((
        (start.0.min(end.0), start.1.min(end.1)),
        (start.0.max(end.0), start.1.max(end.1)),
    ))
}

fn parse_cell_ref(text: &str) -> Option<(u32, u32)> {
    let text = text.trim().to_ascii_uppercase();
    let split = text.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = text.split_at(split);
    if letters.is_empty() || letters.len() > 3 || !letters.chars().all(|c| c.is_ascii_uppercase()) {
        return None;
    }
    let row: u32 = digits.parse().ok()?;
    if row == 0 {
        return None;
    }
    let col = letters
        .chars()
        .fold(0u32, |acc, c| acc * 26 + (c as u32 - 'A' as u32 + 1));
    Some((row - 1, col - 1))
}

// ---------------------------------------------------------------------------
// Table shape, headers and units

fn build_dataset(
    name: &str,
    mut cells: Vec<Vec<DataCell>>,
    header: HeaderMode,
) -> Result<Dataset, ImportError> {
    trim_table(&mut cells);
    if cells.is_empty() {
        return Err(ImportError::Empty);
    }
    let width = cells.iter().map(Vec::len).max().unwrap_or(0);
    for row in &mut cells {
        row.resize(width, DataCell::Empty);
    }

    let has_header = match header {
        HeaderMode::Yes => true,
        HeaderMode::No => false,
        HeaderMode::Auto => {
            cells.len() > 1 && is_text_row(&cells[0]) && cells[0].iter().any(is_text)
        }
    };

    let mut headers: Vec<String> = (1..=width).map(|index| format!("C{index}")).collect();
    let mut units: Vec<Option<String>> = vec![None; width];
    let mut body_start = 0;
    if has_header {
        for (index, cell) in cells[0].iter().enumerate() {
            match cell {
                DataCell::Text(text) => {
                    headers[index] = text.clone();
                    units[index] = split_header_unit(text)
                        .1
                        .filter(|unit| !is_ambiguous_header_unit(unit));
                }
                DataCell::Number(value) => headers[index] = value.to_string(),
                DataCell::Empty => {}
            }
        }
        body_start = 1;
        if is_unit_row(&cells, 1) {
            for (index, cell) in cells[1].iter().enumerate() {
                if let DataCell::Text(text) = cell {
                    let unit = text
                        .trim()
                        .trim_matches(|c| matches!(c, '[' | ']' | '(' | ')'));
                    if !unit.is_empty() && !is_ambiguous_header_unit(unit) {
                        units[index] = Some(unit.to_owned());
                    }
                }
            }
            body_start = 2;
        }
    }

    let mut used = Vec::new();
    let columns = headers
        .iter()
        .zip(units)
        .enumerate()
        .map(|(index, (header, unit))| {
            let label = split_header_unit(header).0;
            let mut key = column_key(&label, index);
            let base = key.clone();
            let mut suffix = 2;
            while used.contains(&key) {
                key = format!("{base}{suffix}");
                suffix += 1;
            }
            used.push(key.clone());
            DatasetColumn {
                header: header.clone(),
                key,
                unit,
            }
        })
        .collect();

    Ok(Dataset {
        name: name.into(),
        source: DatasetSource::default(),
        columns,
        rows: cells.split_off(body_start),
    })
}

fn is_text(cell: &DataCell) -> bool {
    matches!(cell, DataCell::Text(_))
}

fn is_text_row(row: &[DataCell]) -> bool {
    row.iter().all(|cell| !matches!(cell, DataCell::Number(_)))
}

/// A second row of text under the header, above numbers, holds units.
fn is_unit_row(cells: &[Vec<DataCell>], index: usize) -> bool {
    let Some(row) = cells.get(index) else {
        return false;
    };
    let Some(next) = cells.get(index + 1) else {
        return false;
    };
    is_text_row(row)
        && row.iter().zip(next).any(|(unit, value)| {
            matches!(unit, DataCell::Text(text) if looks_like_unit(text))
                && matches!(value, DataCell::Number(_))
        })
        && row
            .iter()
            .all(|cell| !matches!(cell, DataCell::Text(text) if !looks_like_unit(text)))
}

fn trim_table(cells: &mut Vec<Vec<DataCell>>) {
    let empty = |cell: &DataCell| matches!(cell, DataCell::Empty);
    while cells.last().is_some_and(|row| row.iter().all(empty)) {
        cells.pop();
    }
    while cells.first().is_some_and(|row| row.iter().all(empty)) {
        cells.remove(0);
    }
    let width = cells.iter().map(Vec::len).max().unwrap_or(0);
    let last_used = (0..width).rev().find(|&col| {
        cells
            .iter()
            .any(|row| row.get(col).is_some_and(|cell| !empty(cell)))
    });
    let first_used = (0..width).find(|&col| {
        cells
            .iter()
            .any(|row| row.get(col).is_some_and(|cell| !empty(cell)))
    });
    match (first_used, last_used) {
        (Some(first), Some(last)) => {
            for row in cells.iter_mut() {
                row.truncate(last + 1);
                row.drain(..first.min(row.len()));
            }
        }
        _ => cells.clear(),
    }
}

/// Split `Carga [kN]` or `Carga (kN)` into the label and the unit.
pub fn split_header_unit(header: &str) -> (String, Option<String>) {
    let header = header.trim();
    for (open, close) in [('[', ']'), ('(', ')')] {
        if header.ends_with(close) {
            if let Some(start) = header.rfind(open) {
                let unit = header[start + 1..header.len() - 1].trim();
                if !unit.is_empty() && looks_like_unit(unit) {
                    return (header[..start].trim().to_owned(), Some(unit.to_owned()));
                }
            }
        }
    }
    (header.to_owned(), None)
}

/// Single letters that a header uses as a label or with another meaning:
/// `Peso (T)` is tonnes, not tesla, and `Temperatura (C)` is degrees
/// Celsius, not coulombs. Such columns stay plain numbers.
fn is_ambiguous_header_unit(unit: &str) -> bool {
    matches!(unit.trim(), "T" | "C")
}

fn looks_like_unit(text: &str) -> bool {
    let text = text
        .trim()
        .trim_matches(|c| matches!(c, '[' | ']' | '(' | ')'));
    !text.is_empty()
        && text.chars().count() <= 12
        && text.chars().all(|c| {
            c.is_alphanumeric()
                || matches!(c, '/' | '^' | '·' | '*' | '°' | '%' | '.' | '-' | '²' | '³')
        })
}

/// Turn a header into an identifier: `Luz libre` → `LuzLibre`.
pub fn column_key(label: &str, index: usize) -> String {
    let mut key = String::new();
    for word in label.split(|c: char| !c.is_alphanumeric()) {
        let mut chars = word.chars().filter_map(fold_ascii);
        if let Some(first) = chars.next() {
            key.push(if key.is_empty() {
                first
            } else {
                first.to_ascii_uppercase()
            });
            key.extend(chars);
        }
    }
    if key.is_empty() {
        return format!("C{}", index + 1);
    }
    if key.starts_with(|c: char| c.is_ascii_digit()) {
        key.insert(0, 'C');
    }
    key
}

fn fold_ascii(c: char) -> Option<char> {
    if c.is_ascii_alphanumeric() {
        return Some(c);
    }
    let folded = match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
        'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'A',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'É' | 'È' | 'Ë' | 'Ê' => 'E',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'O',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
        'ñ' => 'n',
        'Ñ' => 'N',
        'ç' => 'c',
        'Ç' => 'C',
        _ => return None,
    };
    Some(folded)
}

#[cfg(test)]
mod tests;
