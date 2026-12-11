// Functions for working with data vectors and tables: statistics, filtering,
// lookups and interpolation. Spanish aliases follow the names engineers use
// in spreadsheets (BUSCARV, PROMEDIO, DESVEST...).

/// Names of the forms `name(variable, vector, condition)` that bind a local
/// variable while testing each element.
const CONDITION_FORMS: [&str; 6] = ["filter", "filtrar", "find", "buscarindices", "count", "contar"];

fn is_condition_form(lower: &str, args: &[Expr]) -> bool {
    args.len() == 3
        && matches!(args[0], Expr::Symbol(_))
        && CONDITION_FORMS.contains(&lower)
}

/// `filter(x, v, x > 5)` keeps the elements that meet the condition,
/// `find(x, v, x > 5)` returns their positions and `count(x, v, x > 5)`
/// counts them.
fn evaluate_condition_form(
    lower: &str,
    args: &[Expr],
    environment: &mut Environment,
) -> Result<Value, EvalError> {
    let Expr::Symbol(variable) = &args[0] else {
        return Err(EvalError::InvalidLoop(format!(
            "{lower} expects a variable as its first argument"
        )));
    };
    let vector = evaluate_with(&args[1], environment)?;
    let shape = match &vector {
        Value::Matrix(rows) => rows.as_slice(),
        Value::UnitMatrix(matrix) => matrix.rows.as_slice(),
        _ => {
            return Err(EvalError::Domain(format!(
                "{lower} expects a vector as its second argument"
            )))
        }
    };
    data_vector(shape, lower)?;
    let cells = loop_elements(vector, lower)?;
    if cells.len() > MAX_LOOP_ITERATIONS as usize {
        return Err(EvalError::InvalidLoop(format!(
            "the vector has more than {MAX_LOOP_ITERATIONS} elements"
        )));
    }

    let mut local = environment.clone();
    let mut kept = Vec::new();
    let mut positions = Vec::new();
    for (index, cell) in cells.into_iter().enumerate() {
        local.set(variable.clone(), cell.clone());
        if truthy(&evaluate_with(&args[2], &mut local)?)? {
            kept.push(vec![cell]);
            positions.push((index + 1) as f64);
        }
    }

    match lower {
        "count" | "contar" => Ok(Value::Real(kept.len() as f64)),
        _ if kept.is_empty() => Err(EvalError::Domain(format!(
            "{lower}: ningún elemento cumple la condición"
        ))),
        "find" | "buscarindices" => Ok(column_vector(positions)),
        _ => collect_matrix(kept),
    }
}

/// Built-in data functions. Returns `None` when the call is not one of them.
fn data_builtin(name: &str, values: &[Value]) -> Option<Result<Value, EvalError>> {
    let lower = name.to_ascii_lowercase();
    let result = match (lower.as_str(), values) {
        ("max" | "maximo", [Value::Matrix(matrix)]) => {
            present_values(matrix, "max").map(|v| real(v.iter().copied().fold(f64::MIN, f64::max)))
        }
        ("min" | "minimo", [Value::Matrix(matrix)]) => {
            present_values(matrix, "min").map(|v| real(v.iter().copied().fold(f64::MAX, f64::min)))
        }
        ("promedio", [Value::Matrix(matrix)]) => matrix_mean(matrix).map(real),
        ("median" | "mediana", [Value::Matrix(matrix)]) => {
            present_values(matrix, "median").map(|v| real(median(v)))
        }
        ("stdev" | "desvest", [Value::Matrix(matrix)]) => {
            present_values(matrix, "stdev").and_then(|v| sample_variance(&v).map(|var| real(var.sqrt())))
        }
        ("var", [Value::Matrix(matrix)]) => {
            present_values(matrix, "var").and_then(|v| sample_variance(&v).map(real))
        }
        ("cumsum" | "sumaacumulada", [Value::Matrix(matrix)]) => {
            data_vector(matrix, "cumsum").map(|v| {
                let mut total = 0.0;
                column_vector(
                    v.into_iter()
                        .map(|value| {
                            // Missing data stays missing; the total goes on.
                            if value.is_nan() {
                                return value;
                            }
                            total += value;
                            total
                        })
                        .collect(),
                )
            })
        }
        ("pick" | "elegir", [Value::Matrix(matrix), Value::Matrix(indices)]) => {
            pick(matrix, indices)
        }
        ("lookup" | "buscar", [key, Value::Matrix(keys), Value::Matrix(results)]) => {
            lookup(key, keys, results)
        }
        ("vlookup" | "buscarv", [key, Value::Matrix(table), column]) => {
            vlookup(key, table, column)
        }
        ("interp" | "interpolar", [x, Value::Matrix(xs), Value::Matrix(ys)]) => {
            interpolate(x, xs, ys)
        }
        ("interp2" | "interpolar2", [x, y, Value::Matrix(xs), Value::Matrix(ys), Value::Matrix(table)]) => {
            interpolate2(x, y, xs, ys, table)
        }
        _ => return None,
    };
    Some(result)
}

fn real(value: f64) -> Value {
    Value::Real(value)
}

fn column_vector(values: Vec<f64>) -> Value {
    Value::Matrix(values.into_iter().map(|value| vec![value]).collect())
}

/// Elements of a row or column vector, in order.
fn data_vector(matrix: &[Vec<f64>], name: &str) -> Result<Vec<f64>, EvalError> {
    let (rows, columns) = matrix_shape(matrix)?;
    if rows != 1 && columns != 1 {
        return Err(EvalError::Domain(format!(
            "{name} expects a vector (one row or one column), not a {rows}x{columns} matrix"
        )));
    }
    Ok(matrix.iter().flatten().copied().collect())
}

/// Elements of a vector without the missing data (`NaN`, empty cells of an
/// imported table), as spreadsheets skip empty cells in statistics.
fn present_values(matrix: &[Vec<f64>], name: &str) -> Result<Vec<f64>, EvalError> {
    let values: Vec<f64> = data_vector(matrix, name)?
        .into_iter()
        .filter(|value| !value.is_nan())
        .collect();
    if values.is_empty() {
        return Err(EvalError::Domain(format!("{name}: el vector no tiene datos")));
    }
    Ok(values)
}

/// A value taken from a table must be there: an empty cell is an error.
fn present(value: f64, name: &str, position: usize) -> Result<f64, EvalError> {
    if value.is_nan() {
        Err(EvalError::Domain(format!(
            "{name}: la fila {position} no tiene dato (celda vacía)"
        )))
    } else {
        Ok(value)
    }
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

fn sample_variance(values: &[f64]) -> Result<f64, EvalError> {
    if values.len() < 2 {
        return Err(EvalError::Domain(
            "the standard deviation needs at least two values".into(),
        ));
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    Ok(values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64)
}

fn pick(matrix: &[Vec<f64>], indices: &[Vec<f64>]) -> Result<Value, EvalError> {
    let values = data_vector(matrix, "pick")?;
    let picked = data_vector(indices, "pick")?
        .into_iter()
        .map(|index| {
            let position = index_value(&Value::Real(index))?;
            let value = values.get(position - 1).copied().ok_or_else(|| {
                EvalError::IndexOutOfBounds(format!(
                    "element {position} is outside 1..={}",
                    values.len()
                ))
            })?;
            present(value, "pick", position)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(column_vector(picked))
}

/// Value in `results` at the position where `keys` equals `key`.
fn lookup(key: &Value, keys: &[Vec<f64>], results: &[Vec<f64>]) -> Result<Value, EvalError> {
    let key = value_as_real(key)?;
    let keys = data_vector(keys, "lookup")?;
    let results = data_vector(results, "lookup")?;
    if keys.len() != results.len() {
        return Err(EvalError::IncompatibleValues(format!(
            "lookup: the key vector has {} elements and the result vector {}",
            keys.len(),
            results.len()
        )));
    }
    let position = keys
        .iter()
        .position(|candidate| same_number(*candidate, key))
        .ok_or_else(|| EvalError::Domain(format!("lookup: the value {key} is not in the table")))?;
    present(results[position], "lookup", position + 1).map(real)
}

/// Like Excel's VLOOKUP with an exact match: finds `key` in the first column
/// and returns the value in `column` of that row.
fn vlookup(key: &Value, table: &[Vec<f64>], column: &Value) -> Result<Value, EvalError> {
    let key = value_as_real(key)?;
    let column = index_value(column)?;
    let (_, columns) = matrix_shape(table)?;
    if column > columns {
        return Err(EvalError::IndexOutOfBounds(format!(
            "vlookup: column {column} is outside 1..={columns}"
        )));
    }
    let row = table
        .iter()
        .position(|row| same_number(row[0], key))
        .ok_or_else(|| {
            EvalError::Domain(format!("vlookup: the value {key} is not in the first column"))
        })?;
    present(table[row][column - 1], "vlookup", row + 1).map(real)
}

fn same_number(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-9 * left.abs().max(right.abs()).max(1.0)
}

/// Linear interpolation in a table of points with increasing `xs`.
fn interpolate(x: &Value, xs: &[Vec<f64>], ys: &[Vec<f64>]) -> Result<Value, EvalError> {
    let x = value_as_real(x)?;
    let xs = data_vector(xs, "interp")?;
    let ys = data_vector(ys, "interp")?;
    if xs.len() != ys.len() {
        return Err(EvalError::IncompatibleValues(format!(
            "interp: x has {} points and y has {}",
            xs.len(),
            ys.len()
        )));
    }
    // Points with missing data (an empty cell in either column) are left out.
    let (xs, ys): (Vec<f64>, Vec<f64>) = xs
        .into_iter()
        .zip(ys)
        .filter(|(x, y)| !x.is_nan() && !y.is_nan())
        .unzip();
    if xs.is_empty() {
        return Err(EvalError::Domain("interp: la tabla no tiene datos".into()));
    }
    let (lower, weight) = bracket(x, &xs, "interp")?;
    Ok(real(if weight == 0.0 {
        ys[lower]
    } else {
        ys[lower] + weight * (ys[lower + 1] - ys[lower])
    }))
}

/// Bilinear interpolation in a table with `xs` along the rows and `ys`
/// along the columns: `table[i][j]` is the value at `(xs[i], ys[j])`.
fn interpolate2(
    x: &Value,
    y: &Value,
    xs: &[Vec<f64>],
    ys: &[Vec<f64>],
    table: &[Vec<f64>],
) -> Result<Value, EvalError> {
    let x = value_as_real(x)?;
    let y = value_as_real(y)?;
    let xs = data_vector(xs, "interp2")?;
    let ys = data_vector(ys, "interp2")?;
    let (rows, columns) = matrix_shape(table)?;
    if rows != xs.len() || columns != ys.len() {
        return Err(EvalError::IncompatibleValues(format!(
            "interp2: the table is {rows}x{columns}, expected {}x{}",
            xs.len(),
            ys.len()
        )));
    }
    let (row, tx) = bracket(x, &xs, "interp2")?;
    let (column, ty) = bracket(y, &ys, "interp2")?;
    let at = |r: usize, c: usize| table[r.min(rows - 1)][c.min(columns - 1)];
    let top = at(row, column) + tx * (at(row + 1, column) - at(row, column));
    let bottom = at(row, column + 1) + tx * (at(row + 1, column + 1) - at(row, column + 1));
    Ok(real(top + ty * (bottom - top)))
}

/// Index of the interval that holds `x` and the position inside it (0..=1).
fn bracket(x: f64, points: &[f64], name: &str) -> Result<(usize, f64), EvalError> {
    if points.len() < 2 {
        return Err(EvalError::Domain(format!("{name} needs at least two points")));
    }
    if points.windows(2).any(|pair| pair[1] <= pair[0]) {
        return Err(EvalError::Domain(format!(
            "{name}: the table values must be strictly increasing"
        )));
    }
    let first = points[0];
    let last = points[points.len() - 1];
    if x < first || x > last {
        return Err(EvalError::Domain(format!(
            "{name}: {x} is outside the table range [{first}, {last}]"
        )));
    }
    let index = points
        .windows(2)
        .position(|pair| x <= pair[1])
        .unwrap_or(points.len() - 2);
    let weight = (x - points[index]) / (points[index + 1] - points[index]);
    Ok((index, weight))
}
