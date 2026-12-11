use super::*;
use std::fs;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ingecalc-data-import-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn options(name: &str) -> ImportOptions {
    ImportOptions {
        name: name.into(),
        ..ImportOptions::default()
    }
}

#[test]
fn reads_comma_csv_with_header_and_units() {
    let dir = temp_dir("comma");
    let path = dir.join("vigas.csv");
    fs::write(&path, "Luz libre (m),Carga [kN],Tipo\n4.5,12.5,A\n6,20,B\n").unwrap();

    let dataset = import_file(&path, &options("vigas"), Some(&dir)).expect("import");
    assert_eq!(dataset.source.path, "vigas.csv");
    assert_eq!(dataset.source.kind, KIND_CSV);
    assert!(dataset.source.modified.is_some());
    let keys: Vec<_> = dataset.columns.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["LuzLibre", "Carga", "Tipo"]);
    assert_eq!(dataset.columns[0].unit.as_deref(), Some("m"));
    assert_eq!(dataset.columns[1].unit.as_deref(), Some("kN"));
    assert_eq!(dataset.columns[2].unit, None);
    assert_eq!(dataset.rows.len(), 2);
    assert_eq!(non_numeric_columns(&dataset), ["Tipo"]);
}

#[test]
fn reads_semicolon_csv_with_decimal_comma_and_latin1() {
    // "Sección;Área" in Windows-1252, as saved by Excel in Spanish.
    let mut bytes = b"Secci\xf3n;\xc1rea\n".to_vec();
    bytes.extend_from_slice(b"1;1.234,5\n2;0,25\n\n;\n");
    let rows = read_csv(&bytes).expect("csv");
    assert_eq!(
        rows[0],
        [
            DataCell::Text("Sección".into()),
            DataCell::Text("Área".into())
        ]
    );
    assert_eq!(rows[1][1], DataCell::Number(1234.5));
    assert_eq!(rows[2][1], DataCell::Number(0.25));

    let dataset = build_dataset("secciones", rows, HeaderMode::Auto).expect("dataset");
    assert_eq!(dataset.columns[0].key, "Seccion");
    assert_eq!(dataset.columns[1].key, "Area");
    assert_eq!(dataset.rows.len(), 2, "trailing empty rows are dropped");
}

#[test]
fn reads_unit_row_under_header() {
    let rows = read_csv(b"P,L\nkN,m\n10,2\n20,3\n").expect("csv");
    let dataset = build_dataset("d", rows, HeaderMode::Auto).expect("dataset");
    assert_eq!(dataset.columns[0].unit.as_deref(), Some("kN"));
    assert_eq!(dataset.columns[1].unit.as_deref(), Some("m"));
    assert_eq!(dataset.rows.len(), 2);
}

#[test]
fn numeric_first_row_is_not_a_header() {
    let rows = read_csv(b"1,2\n3,4\n").expect("csv");
    let dataset = build_dataset("m", rows, HeaderMode::Auto).expect("dataset");
    assert_eq!(dataset.columns[0].key, "C1");
    assert_eq!(dataset.rows.len(), 2);
}

#[test]
fn duplicate_and_numeric_headers_get_unique_keys() {
    let rows = read_csv(b"x,x,2024,\n1,2,3,4\n").expect("csv");
    let dataset = build_dataset("d", rows, HeaderMode::Yes).expect("dataset");
    let keys: Vec<_> = dataset.columns.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["x", "x2", "C2024", "C4"]);
}

#[test]
fn rejects_invalid_names() {
    for name in ["", "1a", "mis datos", "a_b"] {
        assert!(validate_name(name).is_err(), "{name}");
    }
    assert!(validate_name("cargas2").is_ok());
}

#[test]
fn parses_ranges() {
    assert_eq!(parse_range("A1:D20").unwrap(), ((0, 0), (19, 3)));
    assert_eq!(parse_range("$b$4").unwrap(), ((3, 1), (3, 1)));
    assert_eq!(parse_range("D20:A1").unwrap(), ((0, 0), (19, 3)));
    assert_eq!(parse_range("AA10:AB11").unwrap(), ((9, 26), (10, 27)));
    assert!(parse_range("A0:B2").is_err());
    assert!(parse_range("hola").is_err());
}

#[test]
fn reads_xlsx_sheet_and_range() {
    use rust_xlsxwriter::Workbook;

    let dir = temp_dir("xlsx");
    let path = dir.join("libro.xlsx");
    let mut workbook = Workbook::new();
    let first = workbook.add_worksheet();
    first.set_name("Portada").unwrap();
    first.write_string(0, 0, "nada").unwrap();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Cargas").unwrap();
    sheet.write_string(1, 1, "Elemento").unwrap();
    sheet.write_string(1, 2, "Carga (kN)").unwrap();
    for (row, (element, load)) in [("V1", 10.0), ("V2", 12.5), ("V3", 7.25)]
        .iter()
        .enumerate()
    {
        sheet.write_string(row as u32 + 2, 1, *element).unwrap();
        sheet.write_number(row as u32 + 2, 2, *load).unwrap();
    }
    workbook.save(&path).unwrap();

    let mut opts = options("cargas");
    opts.sheet = Some("cargas".into());
    let dataset = import_file(&path, &opts, Some(&dir)).expect("import sheet");
    assert_eq!(dataset.source.sheet.as_deref(), Some("Cargas"));
    assert_eq!(dataset.columns[1].key, "Carga");
    assert_eq!(dataset.columns[1].unit.as_deref(), Some("kN"));
    assert_eq!(dataset.numeric_column(1), Some(vec![10.0, 12.5, 7.25]));

    opts.range = Some("c4:c5".into());
    let ranged = import_file(&path, &opts, Some(&dir)).expect("import range");
    assert_eq!(ranged.source.range.as_deref(), Some("C4:C5"));
    assert_eq!(ranged.numeric_column(0), Some(vec![12.5, 7.25]));

    opts.sheet = Some("NoExiste".into());
    assert!(matches!(
        import_file(&path, &opts, Some(&dir)),
        Err(ImportError::MissingSheet(_))
    ));
}

#[test]
fn builds_variables_for_numeric_columns() {
    let rows = read_csv(b"Elemento,Carga,Luz\nV1,10,4\nV2,20,5\n").expect("csv");
    let dataset = build_dataset("cargas", rows, HeaderMode::Auto).expect("dataset");
    let variables = dataset_variables(&[dataset]);
    let names: Vec<_> = variables.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["cargas", "cargas_Carga", "cargas_Luz"]);
    assert_eq!(
        variables[0].1,
        Value::Matrix(vec![vec![10.0, 4.0], vec![20.0, 5.0]])
    );
    assert_eq!(variables[1].1, Value::Matrix(vec![vec![10.0], vec![20.0]]));
}

#[test]
fn refresh_detects_and_reads_changes() {
    let dir = temp_dir("refresh");
    let path = dir.join("datos.csv");
    fs::write(&path, "a\n1\n").unwrap();
    let mut dataset = import_file(&path, &options("datos"), Some(&dir)).expect("import");
    assert!(!source_changed(&dataset, Some(&dir)));

    fs::write(&path, "a\n1\n2\n").unwrap();
    dataset.source.modified = Some(0);
    assert!(source_changed(&dataset, Some(&dir)));
    let refreshed = refresh_dataset(&dataset, Some(&dir)).expect("refresh");
    assert_eq!(refreshed.numeric_column(0), Some(vec![1.0, 2.0]));

    fs::remove_file(&path).unwrap();
    assert!(
        !source_changed(&dataset, Some(&dir)),
        "a missing file keeps the stored copy"
    );
}

#[test]
fn columns_with_known_units_carry_them() {
    let rows = read_csv(b"Viga;Luz (m);Carga (kN/m);Cuenta (uds)\nV1;4,5;12,5;1\nV2;6;18;2\n")
        .expect("csv");
    let dataset = build_dataset("vigas", rows, HeaderMode::Auto).expect("dataset");
    let variables = dataset_variables(&[dataset]);
    let shown = |name: &str| {
        variables
            .iter()
            .find(|(variable, _)| variable == name)
            .map(|(_, value)| value.display())
            .unwrap()
    };
    assert_eq!(shown("vigas_Luz"), "[4.5; 6] m");
    assert_eq!(shown("vigas_Carga"), "[12.5; 18] kN/m");
    // An unknown unit keeps plain numbers.
    assert_eq!(shown("vigas_Cuenta"), "[1; 2]");
    // The whole table mixes units, so it stays a plain matrix.
    assert_eq!(shown("vigas"), "[4.5, 12.5, 1; 6, 18, 2]");
}

#[test]
fn single_column_reads_decimal_comma() {
    let rows = read_csv("M (kN·m)\n31,5\n81\n".as_bytes()).expect("csv");
    let dataset = build_dataset("res", rows, HeaderMode::Auto).expect("dataset");
    assert_eq!(dataset.numeric_column(0), Some(vec![31.5, 81.0]));
}

#[test]
fn semicolon_csv_reads_thousands_with_dots() {
    let rows = read_csv(
        b"Viga;Peso;Luz;Coef;Mixta\nV1;1.500;5.2;0.125;1.250\nV2;12.000;6;0.250;2,5\nV3;800;4.5;1;3\n",
    )
    .expect("csv");
    let column = |index: usize| {
        rows[1..]
            .iter()
            .map(|row| row[index].clone())
            .collect::<Vec<_>>()
    };
    let numbers = |values: &[f64]| {
        values
            .iter()
            .map(|&v| DataCell::Number(v))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        column(1),
        numbers(&[1500.0, 12000.0, 800.0]),
        "groups of three"
    );
    assert_eq!(column(2), numbers(&[5.2, 6.0, 4.5]), "a decimal dot stays");
    assert_eq!(column(3), numbers(&[0.125, 0.25, 1.0]), "0.125 is not 125");
    assert_eq!(
        column(4),
        numbers(&[1250.0, 2.5, 3.0]),
        "decimal comma in the column"
    );
}

#[test]
fn comma_csv_keeps_the_decimal_dot() {
    let rows = read_csv(b"Peso,Luz\n1.500,5.2\n").expect("csv");
    assert_eq!(rows[1], [DataCell::Number(1.5), DataCell::Number(5.2)]);
}

#[test]
fn empty_cells_are_missing_data() {
    let rows =
        read_csv(b"Viga;Luz (m);Carga (kN/m);Nota\nV1;5;12;ok\nV2;6;;\nV3;;8;x\n").expect("csv");
    let dataset = build_dataset("vigas", rows, HeaderMode::Auto).expect("dataset");
    assert_eq!(non_numeric_columns(&dataset), ["Viga", "Nota"]);
    let carga = dataset.numeric_column_with_gaps(2).expect("numeric");
    assert_eq!(carga[0], 12.0);
    assert!(carga[1].is_nan());

    let variables = dataset_variables(&[dataset]);
    let names: Vec<_> = variables.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["vigas", "vigas_Luz", "vigas_Carga"]);
}

#[test]
fn ambiguous_single_letter_units_are_ignored() {
    let rows = read_csv(b"Peso (T);Temp (C);Carga (N);Masa (t)\n1;20;3;4\n").expect("csv");
    let dataset = build_dataset("datos", rows, HeaderMode::Auto).expect("dataset");
    let keys: Vec<_> = dataset.columns.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["Peso", "Temp", "Carga", "Masa"]);
    let units: Vec<_> = dataset.columns.iter().map(|c| c.unit.as_deref()).collect();
    assert_eq!(units, [None, None, Some("N"), Some("t")]);

    // Documents saved before keep the stored unit but use plain numbers.
    let mut stored = dataset.clone();
    stored.columns[0].unit = Some("T".into());
    let variables = dataset_variables(&[stored]);
    let peso = variables
        .iter()
        .find(|(name, _)| name == "datos_Peso")
        .expect("peso");
    assert!(matches!(peso.1, Value::Matrix(_)));
}
