use std::collections::HashMap;

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

fn as_array(v: &Value, fname: &str) -> Result<Vec<Value>, KoronuError> {
    match v {
        Value::Array(a) => Ok(a.clone()),
        _ => Err(KoronuError::Runtime(format!(
            "{}: expected array, got {}",
            fname,
            super::type_name(v)
        ))),
    }
}

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "array.push".to_string(),
        (vec!["arr".to_string(), "v".to_string()], |args| {
            let mut a = as_array(&args[0], "array.push")?;
            a.push(args[1].clone());
            Ok(Value::Array(a))
        }),
    );

    m.insert(
        "array.pop".to_string(),
        (vec!["arr".to_string()], |args| {
            let mut a = as_array(&args[0], "array.pop")?;
            a.pop();
            Ok(Value::Array(a))
        }),
    );

    m.insert(
        "array.first".to_string(),
        (vec!["arr".to_string()], |args| {
            let a = as_array(&args[0], "array.first")?;
            Ok(a.first().cloned().unwrap_or(Value::Null))
        }),
    );

    m.insert(
        "array.last".to_string(),
        (vec!["arr".to_string()], |args| {
            let a = as_array(&args[0], "array.last")?;
            Ok(a.last().cloned().unwrap_or(Value::Null))
        }),
    );

    m.insert(
        "array.slice".to_string(),
        (vec!["arr".to_string(), "start".to_string(), "end".to_string()], |args| {
            let a = as_array(&args[0], "array.slice")?;
            let s = match &args[1] {
                Value::Integer(i) => *i as usize,
                _ => return Err(KoronuError::Runtime("array.slice: start must be integer".to_string())),
            };
            let e = match &args[2] {
                Value::Integer(i) => *i as usize,
                _ => return Err(KoronuError::Runtime("array.slice: end must be integer".to_string())),
            };
            if s > a.len() || e > a.len() || s > e {
                return Err(KoronuError::Runtime("array.slice: index out of range".to_string()));
            }
            Ok(Value::Array(a[s..e].to_vec()))
        }),
    );

    m.insert(
        "array.contains".to_string(),
        (vec!["arr".to_string(), "v".to_string()], |args| {
            let a = as_array(&args[0], "array.contains")?;
            Ok(Value::Bool(a.contains(&args[1])))
        }),
    );

    m.insert(
        "array.index_of".to_string(),
        (vec!["arr".to_string(), "v".to_string()], |args| {
            let a = as_array(&args[0], "array.index_of")?;
            match a.iter().position(|x| x == &args[1]) {
                Some(i) => Ok(Value::Integer(i as i64)),
                None => Ok(Value::Integer(-1)),
            }
        }),
    );

    m.insert(
        "array.reverse".to_string(),
        (vec!["arr".to_string()], |args| {
            let mut a = as_array(&args[0], "array.reverse")?;
            a.reverse();
            Ok(Value::Array(a))
        }),
    );

    m.insert(
        "array.join".to_string(),
        (vec!["arr".to_string(), "sep".to_string()], |args| {
            let a = as_array(&args[0], "array.join")?;
            let sep = match &args[1] {
                Value::String(s) => s.clone(),
                _ => return Err(KoronuError::Runtime("array.join: sep must be string".to_string())),
            };
            let parts: Vec<String> = a.iter().map(|v| v.to_string()).collect();
            Ok(Value::String(parts.join(&sep)))
        }),
    );

    m.insert(
        "array.sort".to_string(),
        (vec!["arr".to_string()], |args| {
            let a = as_array(&args[0], "array.sort")?;
            if a.is_empty() {
                return Ok(Value::Array(a));
            }
            let first_is_int = matches!(a[0], Value::Integer(_));
            let first_is_float = matches!(a[0], Value::Float(_));
            let first_is_str = matches!(a[0], Value::String(_));
            if first_is_str {
                let mut strs: Vec<String> = Vec::new();
                for v in &a {
                    match v {
                        Value::String(s) => strs.push(s.clone()),
                        _ => return Err(KoronuError::Runtime("array.sort: mixed types".to_string())),
                    }
                }
                strs.sort();
                Ok(Value::Array(strs.into_iter().map(Value::String).collect()))
            } else if first_is_int || first_is_float {
                // Pure-integer arrays sort as i64 to preserve precision
                // (an f64 round-trip corrupts integers beyond 2^53).
                if first_is_int {
                    let mut all_int = true;
                    let mut ints: Vec<i64> = Vec::with_capacity(a.len());
                    for v in &a {
                        match v {
                            Value::Integer(i) => ints.push(*i),
                            _ => {
                                all_int = false;
                                break;
                            }
                        }
                    }
                    if all_int {
                        ints.sort();
                        return Ok(Value::Array(
                            ints.into_iter().map(Value::Integer).collect(),
                        ));
                    }
                }
                let mut nums: Vec<f64> = Vec::new();
                for v in &a {
                    match v {
                        Value::Integer(i) => nums.push(*i as f64),
                        Value::Float(f) => nums.push(*f),
                        _ => return Err(KoronuError::Runtime("array.sort: mixed types".to_string())),
                    }
                }
                nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                if first_is_int {
                    Ok(Value::Array(nums.into_iter().map(|f| Value::Integer(f as i64)).collect()))
                } else {
                    Ok(Value::Array(nums.into_iter().map(Value::Float).collect()))
                }
            } else {
                Err(KoronuError::Runtime("array.sort: unsupported type".to_string()))
            }
        }),
    );

    m.insert(
        "array.clear".to_string(),
        (Vec::new(), |_args| Ok(Value::Array(Vec::new()))),
    );
}
