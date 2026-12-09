use std::collections::HashMap;

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

fn as_dict(v: &Value, fname: &str) -> Result<HashMap<String, Value>, KoronuError> {
    match v {
        Value::Dict(d) => Ok(d.clone()),
        _ => Err(KoronuError::Runtime(format!(
            "{}: expected dict, got {}",
            fname,
            super::type_name(v)
        ))),
    }
}

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "dict.keys".to_string(),
        (vec!["d".to_string()], |args| {
            let d = as_dict(&args[0], "dict.keys")?;
            let mut keys: Vec<String> = d.keys().cloned().collect();
            keys.sort();
            Ok(Value::Array(keys.into_iter().map(Value::String).collect()))
        }),
    );

    m.insert(
        "dict.values".to_string(),
        (vec!["d".to_string()], |args| {
            let d = as_dict(&args[0], "dict.values")?;
            let mut keys: Vec<String> = d.keys().cloned().collect();
            keys.sort();
            let vals: Vec<Value> = keys.iter().map(|k| d.get(k).cloned().unwrap_or(Value::Null)).collect();
            Ok(Value::Array(vals))
        }),
    );

    m.insert(
        "dict.has".to_string(),
        (vec!["d".to_string(), "k".to_string()], |args| {
            let d = as_dict(&args[0], "dict.has")?;
            let k = match &args[1] {
                Value::String(s) => s.clone(),
                _ => return Err(KoronuError::Runtime("dict.has: key must be string".to_string())),
            };
            Ok(Value::Bool(d.contains_key(&k)))
        }),
    );

    m.insert(
        "dict.get".to_string(),
        (vec!["d".to_string(), "k".to_string(), "default".to_string()], |args| {
            let d = as_dict(&args[0], "dict.get")?;
            let k = match &args[1] {
                Value::String(s) => s.clone(),
                _ => return Err(KoronuError::Runtime("dict.get: key must be string".to_string())),
            };
            Ok(d.get(&k).cloned().unwrap_or_else(|| args[2].clone()))
        }),
    );

    m.insert(
        "dict.set".to_string(),
        (vec!["d".to_string(), "k".to_string(), "v".to_string()], |args| {
            let mut d = as_dict(&args[0], "dict.set")?;
            let k = match &args[1] {
                Value::String(s) => s.clone(),
                _ => return Err(KoronuError::Runtime("dict.set: key must be string".to_string())),
            };
            d.insert(k, args[2].clone());
            Ok(Value::Dict(d))
        }),
    );

    m.insert(
        "dict.remove".to_string(),
        (vec!["d".to_string(), "k".to_string()], |args| {
            let mut d = as_dict(&args[0], "dict.remove")?;
            let k = match &args[1] {
                Value::String(s) => s.clone(),
                _ => return Err(KoronuError::Runtime("dict.remove: key must be string".to_string())),
            };
            d.remove(&k);
            Ok(Value::Dict(d))
        }),
    );

    m.insert(
        "dict.len".to_string(),
        (vec!["d".to_string()], |args| {
            let d = as_dict(&args[0], "dict.len")?;
            Ok(Value::Integer(d.len() as i64))
        }),
    );

    m.insert(
        "dict.clear".to_string(),
        (Vec::new(), |_args| Ok(Value::Dict(HashMap::new()))),
    );
}
