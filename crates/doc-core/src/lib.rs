// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

pub const FORMAT_NAME: &str = "ingecalc-json";
pub const LEGACY_FORMAT_NAME: &str = "mathdoc-json";
pub const FORMAT_VERSION: u32 = 1;

pub fn is_supported_format(format: &str) -> bool {
    format == FORMAT_NAME || format == LEGACY_FORMAT_NAME
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub format: String,
    pub version: u32,
    pub metadata: Metadata,
    pub settings: Settings,
    pub pages: Vec<Page>,
    /// Tables imported from CSV or spreadsheet files. A copy of the data is
    /// kept in the document so it still evaluates without the source file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub datasets: Vec<Dataset>,
}

/// Table imported from an external file and stored inside the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dataset {
    /// Identifier used in formulas, e.g. `cargas`.
    pub name: String,
    pub source: DatasetSource,
    pub columns: Vec<DatasetColumn>,
    /// Data rows, without the header and unit rows.
    pub rows: Vec<Vec<DataCell>>,
}

/// Where a dataset was read from, so it can be refreshed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetSource {
    /// Path to the file, relative to the document folder when possible.
    pub path: String,
    /// `csv` or `spreadsheet`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// Cell range such as `A1:D20`; the whole used area when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    /// Last modification of the source file, in seconds since the Unix epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetColumn {
    /// Header text as it appears in the source file.
    pub header: String,
    /// Identifier used in formulas: `<dataset>_<key>`.
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// One cell of an imported table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DataCell {
    Number(f64),
    Text(String),
    Empty,
}

impl DataCell {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }
}

impl Dataset {
    /// Values of one column, or `None` when a cell is not a number.
    pub fn numeric_column(&self, index: usize) -> Option<Vec<f64>> {
        self.rows
            .iter()
            .map(|row| row.get(index).and_then(DataCell::as_number))
            .collect()
    }

    /// Values of a column of numbers that may have empty cells, which are
    /// `NaN` (no data). `None` when a cell holds text or no cell is a number.
    pub fn numeric_column_with_gaps(&self, index: usize) -> Option<Vec<f64>> {
        let mut any_number = false;
        let values = self
            .rows
            .iter()
            .map(|row| match row.get(index) {
                Some(DataCell::Number(value)) => {
                    any_number = true;
                    Some(*value)
                }
                Some(DataCell::Empty) | None => Some(f64::NAN),
                Some(DataCell::Text(_)) => None,
            })
            .collect::<Option<Vec<f64>>>()?;
        any_number.then_some(values)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Metadata {
    pub title: String,
    pub author: String,
    pub language: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomConstant {
    pub name: String,
    pub expression: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub units: String,
    pub precision: u32,
    pub fractions: String,
    #[serde(default = "default_notation")]
    pub notation: String,
    #[serde(default = "default_true", rename = "trimZeros")]
    pub trim_zeros: bool,
    #[serde(
        default,
        rename = "unitOverrides",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub unit_overrides: BTreeMap<String, String>,
    #[serde(
        default,
        rename = "customConstants",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub custom_constants: Vec<CustomConstant>,
    #[serde(
        default,
        rename = "personalDictionary",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub personal_dictionary: Vec<String>,
    #[serde(default)]
    pub page: PageSetup,
}

fn default_notation() -> String {
    "auto".into()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetup {
    pub margin_top: f64,
    pub margin_right: f64,
    pub margin_bottom: f64,
    pub margin_left: f64,
    pub header: String,
    pub footer: String,
}

impl Default for PageSetup {
    fn default() -> Self {
        Self {
            margin_top: 48.0,
            margin_right: 48.0,
            margin_bottom: 48.0,
            margin_left: 48.0,
            header: String::new(),
            footer: String::new(),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            units: "structural".into(),
            precision: 4,
            fractions: "auto".into(),
            notation: "auto".into(),
            trim_zeros: true,
            unit_overrides: BTreeMap::new(),
            custom_constants: Vec::new(),
            personal_dictionary: Vec::new(),
            page: PageSetup::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub width: f64,
    pub height: f64,
    pub regions: Vec<Region>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Region {
    Math(MathRegion),
    Text(TextRegion),
    Image(ImageRegion),
    Plot(PlotRegion),
    Table(TableRegion),
}

/// Shows an imported dataset as a table on the page.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableRegion {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// Name of the dataset in `Document::datasets`.
    pub dataset: String,
    /// Rows shown on the page and in exports.
    #[serde(default = "default_table_rows")]
    pub max_rows: usize,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
}

fn default_table_rows() -> usize {
    10
}

impl Document {
    pub fn dataset(&self, name: &str) -> Option<&Dataset> {
        self.datasets.iter().find(|dataset| dataset.name == name)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MathRegion {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub source: String,
    pub ascii: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextRegion {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub html: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageRegion {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub src: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotSeries {
    pub expression: String,
    #[serde(default)]
    pub expression2: String,
    #[serde(default = "default_plot_kind")]
    pub kind: String,
    #[serde(default = "default_parameter_min")]
    pub parameter_min: f64,
    #[serde(default = "default_parameter_max")]
    pub parameter_max: f64,
    #[serde(default = "default_plot_color")]
    pub color: String,
    #[serde(default = "default_visible")]
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotRegion {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub series: Vec<PlotSeries>,
    pub x_min: f64,
    pub x_max: f64,
    #[serde(default)]
    pub y_min: Option<f64>,
    #[serde(default)]
    pub y_max: Option<f64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn default_plot_color() -> String {
    "#2563eb".into()
}

fn default_plot_kind() -> String {
    "explicit".into()
}

fn default_parameter_min() -> f64 {
    -10.0
}

fn default_parameter_max() -> f64 {
    10.0
}

fn default_visible() -> bool {
    true
}

impl Region {
    pub fn id(&self) -> &str {
        match self {
            Region::Math(region) => &region.id,
            Region::Text(region) => &region.id,
            Region::Image(region) => &region.id,
            Region::Plot(region) => &region.id,
            Region::Table(region) => &region.id,
        }
    }
}

impl Default for Document {
    fn default() -> Self {
        let math_id = Uuid::new_v4().to_string();
        let text_id = Uuid::new_v4().to_string();

        Self {
            format: FORMAT_NAME.into(),
            version: FORMAT_VERSION,
            datasets: Vec::new(),
            metadata: Metadata {
                title: "Sin título".into(),
                author: String::new(),
                language: "es".into(),
            },
            settings: Settings::default(),
            pages: vec![Page {
                id: Uuid::new_v4().to_string(),
                width: 850.0,
                height: 1100.0,
                regions: vec![
                    Region::Math(MathRegion {
                        id: math_id,
                        x: 60.0,
                        y: 60.0,
                        w: 360.0,
                        h: 48.0,
                        source: "2+2".into(),
                        ascii: "2+2".into(),
                        pinned: false,
                    }),
                    Region::Text(TextRegion {
                        id: text_id,
                        x: 60.0,
                        y: 140.0,
                        w: 500.0,
                        h: 100.0,
                        html: "<p>Escribe aquí...</p>".into(),
                        role: None,
                        pinned: false,
                    }),
                ],
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_pinned_region_state() {
        let mut document = Document::default();
        if let Region::Math(math) = &mut document.pages[0].regions[0] {
            math.pinned = true;
        }

        let json = serde_json::to_string(&document).expect("serialize document");
        assert!(json.contains("\"pinned\":true"));

        let loaded: Document = serde_json::from_str(&json).expect("deserialize document");
        assert!(matches!(
            &loaded.pages[0].regions[0],
            Region::Math(math) if math.pinned
        ));
    }

    #[test]
    fn preserves_number_format_settings() {
        let mut document = Document::default();
        document.settings.notation = "scientific".into();
        document.settings.precision = 6;
        document.settings.trim_zeros = false;

        let json = serde_json::to_string(&document).expect("serialize document");
        assert!(json.contains("\"trimZeros\":false"));

        let loaded: Document = serde_json::from_str(&json).expect("deserialize document");
        assert_eq!(loaded.settings.notation, "scientific");
        assert_eq!(loaded.settings.precision, 6);
        assert!(!loaded.settings.trim_zeros);
    }

    #[test]
    fn datasets_round_trip_and_stay_optional() {
        let mut document = Document::default();
        let json = serde_json::to_string(&document).expect("serialize document");
        assert!(!json.contains("datasets"));

        document.datasets.push(Dataset {
            name: "cargas".into(),
            source: DatasetSource {
                path: "cargas.csv".into(),
                kind: "csv".into(),
                ..DatasetSource::default()
            },
            columns: vec![DatasetColumn {
                header: "Carga [kN]".into(),
                key: "Carga".into(),
                unit: Some("kN".into()),
            }],
            rows: vec![
                vec![DataCell::Number(12.5)],
                vec![DataCell::Text("n/a".into())],
                vec![DataCell::Empty],
            ],
        });
        let json = serde_json::to_string(&document).expect("serialize document");
        let loaded: Document = serde_json::from_str(&json).expect("deserialize document");
        assert_eq!(loaded.datasets, document.datasets);
        assert_eq!(loaded.datasets[0].numeric_column(0), None);
    }
}
