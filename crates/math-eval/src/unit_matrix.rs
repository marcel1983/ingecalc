// Vectors and matrices whose elements share one unit, such as a column of
// imported data in metres. Values are kept in SI base units, like scalar
// quantities, and the unit is only used to show them.

use math_numeric::UnitMatrix;

fn dimensionless_unit() -> Unit {
    Unit::new(String::new(), 1.0, 0.0, Dimension::default())
}

/// Wrap SI values with a unit. Dimensionless results become plain matrices.
fn with_unit(rows: Vec<Vec<f64>>, unit: Unit) -> Value {
    if unit.dimension.is_dimensionless() {
        Value::Matrix(rows)
    } else {
        Value::UnitMatrix(UnitMatrix { rows, unit })
    }
}

/// Wrap an SI scalar with a unit.
fn scalar_with_unit(value: f64, unit: Unit) -> Value {
    if unit.dimension.is_dimensionless() {
        Value::Real(value)
    } else {
        Value::Quantity(Quantity { value, unit })
    }
}

/// Parse a unit written in a column header, such as `m`, `kN/m`, `m²` or
/// `N/mm2`. Returns `None` for text that is not a known linear unit with a
/// dimension, so the column stays a plain number vector.
pub fn parse_unit(text: &str) -> Option<Unit> {
    let text = normalize_unit_text(text);
    if text.is_empty() {
        return None;
    }
    let expression = math_parse::parse(&text).ok()?;
    if !unit_expression(&expression) {
        return None;
    }
    let Ok(Value::Quantity(quantity)) = evaluate(&expression) else {
        return None;
    };
    let unit = quantity.unit;
    let one = (quantity.value - unit.offset) / unit.factor;
    if !unit.is_linear() || unit.dimension.is_dimensionless() || (one - 1.0).abs() > 1e-9 {
        return None;
    }
    Some(unit)
}

fn normalize_unit_text(text: &str) -> String {
    let mut normalized = String::new();
    let mut previous_letter = false;
    for character in text.trim().chars() {
        let mapped = match character {
            '²' => Some("^2"),
            '³' => Some("^3"),
            '·' | '×' => Some("*"),
            _ => None,
        };
        if let Some(mapped) = mapped {
            normalized.push_str(mapped);
            previous_letter = false;
            continue;
        }
        if character.is_ascii_digit() && previous_letter {
            normalized.push('^');
        }
        previous_letter = character.is_alphabetic() || character == 'µ';
        normalized.push(character);
    }
    normalized
}

/// Only symbols, products, quotients and integer powers are accepted, so a
/// header such as `2` or `x+1` is not read as a unit.
fn unit_expression(expression: &Expr) -> bool {
    match expression {
        Expr::Symbol(_) => true,
        Expr::Binary { op, lhs, rhs } => match op {
            BinaryOp::Mul | BinaryOp::Div => unit_expression(lhs) && unit_expression(rhs),
            BinaryOp::Pow => unit_expression(lhs) && matches!(**rhs, Expr::Number(_)),
            _ => false,
        },
        _ => false,
    }
}

/// Matrix operand of an operation that involves units.
enum UnitOperand {
    Matrix(Vec<Vec<f64>>, Unit),
    Scalar(Quantity),
}

fn unit_operand(value: &Value) -> Option<UnitOperand> {
    match value {
        Value::UnitMatrix(matrix) => Some(UnitOperand::Matrix(
            matrix.rows.clone(),
            matrix.unit.clone(),
        )),
        Value::Matrix(rows) => Some(UnitOperand::Matrix(rows.clone(), dimensionless_unit())),
        Value::Quantity(quantity) => Some(UnitOperand::Scalar(quantity.clone())),
        other => other.scalar().map(|value| {
            UnitOperand::Scalar(Quantity {
                value,
                unit: dimensionless_unit(),
            })
        }),
    }
}

/// True when an arithmetic operation must go through the unit-aware path:
/// one side is a matrix with units, or a plain matrix meets a quantity.
fn needs_unit_matrix(left: &Value, right: &Value) -> bool {
    let has_units = |value: &Value| match value {
        Value::Quantity(quantity) => !quantity.is_dimensionless(),
        _ => false,
    };
    matches!(left, Value::UnitMatrix(_))
        || matches!(right, Value::UnitMatrix(_))
        || (matches!(left, Value::Matrix(_)) && has_units(right))
        || (has_units(left) && matches!(right, Value::Matrix(_)))
}

fn unit_product(left: &Unit, right: &Unit, divide: bool) -> Result<Unit, EvalError> {
    if !left.is_linear() || !right.is_linear() {
        return Err(UnitError::OffsetUnit.into());
    }
    if right.dimension.is_dimensionless() && right.symbol.is_empty() {
        return Ok(left.clone());
    }
    if !divide && left.dimension.is_dimensionless() && left.symbol.is_empty() {
        return Ok(right.clone());
    }
    let one = |unit: &Unit| Quantity {
        value: 1.0,
        unit: unit.clone(),
    };
    let result = if divide {
        one(left).div(&one(right))?
    } else {
        one(left).mul(&one(right))?
    };
    Ok(result.unit)
}

fn unit_matrix_binary(op: BinaryOp, left: &Value, right: &Value) -> Result<Value, EvalError> {
    let (Some(left_operand), Some(right_operand)) = (unit_operand(left), unit_operand(right))
    else {
        let action = match op {
            BinaryOp::Add => "add",
            BinaryOp::Sub => "subtract",
            BinaryOp::Mul => "multiply",
            _ => "divide",
        };
        return Err(incompatible(action, left, right));
    };
    match (op, left_operand, right_operand) {
        (BinaryOp::Add | BinaryOp::Sub, UnitOperand::Matrix(a, unit_a), UnitOperand::Matrix(b, unit_b)) => {
            if unit_a.dimension != unit_b.dimension {
                return Err(EvalError::Unit(
                    "cannot add or subtract matrices with different units".into(),
                ));
            }
            let rows = if op == BinaryOp::Add {
                matrix_add(&a, &b)?
            } else {
                matrix_sub(&a, &b)?
            };
            let unit = if unit_a.symbol.is_empty() { unit_b } else { unit_a };
            Ok(with_unit(rows, unit))
        }
        (BinaryOp::Mul, UnitOperand::Matrix(a, unit_a), UnitOperand::Matrix(b, unit_b)) => {
            Ok(with_unit(matrix_mul(&a, &b)?, unit_product(&unit_a, &unit_b, false)?))
        }
        (BinaryOp::Mul, UnitOperand::Matrix(rows, unit), UnitOperand::Scalar(scalar))
        | (BinaryOp::Mul, UnitOperand::Scalar(scalar), UnitOperand::Matrix(rows, unit)) => {
            let unit = unit_product(&unit, &scalar.unit, false)?;
            Ok(with_unit(matrix_scalar(&rows, scalar.value), unit))
        }
        (BinaryOp::Div, UnitOperand::Matrix(rows, unit), UnitOperand::Scalar(scalar)) => {
            if scalar.value == 0.0 {
                return Err(EvalError::DivisionByZero);
            }
            let unit = unit_product(&unit, &scalar.unit, true)?;
            Ok(with_unit(matrix_scalar(&rows, 1.0 / scalar.value), unit))
        }
        _ => Err(EvalError::Unit(
            "this operation is not available for matrices with units; \
             divide by the unit first, for example v/(1 m)"
                .into(),
        )),
    }
}

/// Element-wise view of a matrix with units, used when indexing.
fn index_unit_matrix(matrix: &UnitMatrix, indices: &[usize]) -> Result<Value, EvalError> {
    Ok(match index_matrix(&Value::Matrix(matrix.rows.clone()), indices)? {
        Value::Real(value) => Value::Quantity(matrix.quantity(value)),
        Value::Matrix(rows) => with_unit(rows, matrix.unit.clone()),
        other => other,
    })
}

/// Elements of a vector or matrix as values that a loop variable can take.
fn loop_elements(value: Value, name: &str) -> Result<Vec<Value>, EvalError> {
    match value {
        Value::Matrix(rows) => Ok(rows.into_iter().flatten().map(Value::Real).collect()),
        Value::UnitMatrix(matrix) => Ok(matrix
            .rows
            .iter()
            .flatten()
            .map(|value| Value::Quantity(matrix.quantity(*value)))
            .collect()),
        _ => Err(EvalError::Domain(format!(
            "{name} over a matrix expects a matrix as its second argument"
        ))),
    }
}

/// Build a matrix from evaluated elements. Plain numbers give a plain
/// matrix; quantities with the same dimension give a matrix with units.
fn collect_matrix(rows: Vec<Vec<Value>>) -> Result<Value, EvalError> {
    let first_quantity = rows.iter().flatten().find_map(|value| match value {
        Value::Quantity(quantity) if !quantity.is_dimensionless() => Some(quantity.unit.clone()),
        _ => None,
    });
    let Some(unit) = first_quantity else {
        let values = rows
            .iter()
            .map(|row| row.iter().map(value_as_real).collect::<Result<Vec<_>, _>>())
            .collect::<Result<Vec<_>, _>>()?;
        return Value::matrix(values).map_err(EvalError::InvalidMatrix);
    };
    if !unit.is_linear() {
        return Err(UnitError::OffsetUnit.into());
    }
    let values = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|value| match value {
                    Value::Quantity(quantity) if quantity.unit.dimension == unit.dimension => {
                        Ok(quantity.value)
                    }
                    _ => Err(EvalError::Unit(
                        "all the elements of a matrix must have the same units".into(),
                    )),
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    Value::matrix(values.clone()).map_err(EvalError::InvalidMatrix)?;
    Ok(with_unit(values, unit))
}

/// Functions called with a matrix that has units. Statistics and reordering
/// keep the unit, sizes and positions drop it, and the rest are refused with
/// a hint instead of silently losing the unit.
fn unit_matrix_builtin(name: &str, values: &[Value]) -> Result<Value, EvalError> {
    let lower = name.to_ascii_lowercase();
    let plain = |value: &Value| match value {
        Value::UnitMatrix(matrix) => Value::Matrix(matrix.rows.clone()),
        other => other.clone(),
    };
    let first_unit = values.iter().find_map(|value| match value {
        Value::UnitMatrix(matrix) => Some(matrix.unit.clone()),
        _ => None,
    });
    let unit = first_unit.unwrap_or_else(dimensionless_unit);
    match lower.as_str() {
        "size" | "length" | "rows" | "cols" => {
            let stripped = values.iter().map(plain).collect::<Vec<_>>();
            evaluate_builtin(&lower, &stripped)
        }
        "max" | "maximo" | "min" | "minimo" | "sum" | "sumatoria" | "mean" | "promedio"
        | "median" | "mediana" | "stdev" | "desvest" | "cumsum" | "sumaacumulada" | "sort"
        | "sorting" | "transpose" | "row" | "col" | "flatten" | "reshape" | "abs" | "norm"
            if matches!(values.first(), Some(Value::UnitMatrix(_))) =>
        {
            let stripped = values.iter().map(plain).collect::<Vec<_>>();
            restore_unit(evaluate_builtin(&lower, &stripped)?, unit)
        }
        "var" if values.len() == 1 => {
            let squared = unit_product(&unit, &unit, false)?;
            restore_unit(evaluate_builtin(&lower, &[plain(&values[0])])?, squared)
        }
        "pick" | "elegir" if matches!(values.first(), Some(Value::UnitMatrix(_))) => {
            let stripped = values.iter().map(plain).collect::<Vec<_>>();
            restore_unit(evaluate_builtin(&lower, &stripped)?, unit)
        }
        "lookup" | "buscar" | "interp" | "interpolar" if values.len() == 3 => {
            let key = strip_key(&values[0], &values[1])?;
            let result_unit = match &values[2] {
                Value::UnitMatrix(matrix) => Some(matrix.unit.clone()),
                _ => None,
            };
            let result = evaluate_builtin(&lower, &[key, plain(&values[1]), plain(&values[2])])?;
            match result_unit {
                Some(unit) => restore_unit(result, unit),
                None => Ok(result),
            }
        }
        _ => Err(EvalError::Unit(format!(
            "{name} does not accept matrices with units; \
             divide by the unit first, for example v/(1 m)"
        ))),
    }
}

/// Key for a lookup or interpolation in a vector with units: it must have
/// the same dimension and is passed on as its SI value.
fn strip_key(key: &Value, keys: &Value) -> Result<Value, EvalError> {
    match (key, keys) {
        (Value::Quantity(quantity), Value::UnitMatrix(matrix)) => {
            if quantity.unit.dimension != matrix.unit.dimension {
                return Err(EvalError::Unit(
                    "the value and the table have different units".into(),
                ));
            }
            Ok(Value::Real(quantity.value))
        }
        (Value::Quantity(quantity), _) if !quantity.is_dimensionless() => Err(EvalError::Unit(
            "the table has no units; divide the value by its unit".into(),
        )),
        (other, Value::UnitMatrix(matrix)) if other.scalar().is_some() => {
            Err(EvalError::Unit(format!(
                "the table is in {}; give the value with units",
                matrix.unit.symbol
            )))
        }
        (other, _) => Ok(other.clone()),
    }
}

fn restore_unit(value: Value, unit: Unit) -> Result<Value, EvalError> {
    Ok(match value {
        Value::Real(value) => scalar_with_unit(value, unit),
        Value::Rational(value) => scalar_with_unit(value.to_f64(), unit),
        Value::Matrix(rows) => with_unit(rows, unit),
        other => other,
    })
}
