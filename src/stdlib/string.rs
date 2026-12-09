use std::collections::HashMap;

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

fn as_str(v: &Value, fname: &str) -> Result<String, KoronuError> {
    match v {
        Value::String(s) => Ok(s.clone()),
        _ => Err(KoronuError::Runtime(format!(
            "{}: expected string, got {}",
            fname,
            super::type_name(v)
        ))),
    }
}

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "string.upper".to_string(),
        (
            vec!["s".to_string()],
            |args| Ok(Value::String(as_str(&args[0], "string.upper")?.to_uppercase())),
        ),
    );

    m.insert(
        "string.lower".to_string(),
        (
            vec!["s".to_string()],
            |args| Ok(Value::String(as_str(&args[0], "string.lower")?.to_lowercase())),
        ),
    );

    m.insert(
        "string.len".to_string(),
        (
            vec!["s".to_string()],
            |args| Ok(Value::Integer(as_str(&args[0], "string.len")?.chars().count() as i64)),
        ),
    );

    m.insert(
        "string.trim".to_string(),
        (
            vec!["s".to_string()],
            |args| Ok(Value::String(as_str(&args[0], "string.trim")?.trim().to_string())),
        ),
    );

    m.insert(
        "string.split".to_string(),
        (
            vec!["s".to_string(), "sep".to_string()],
            |args| {
                let s = as_str(&args[0], "string.split")?;
                let sep = as_str(&args[1], "string.split")?;
                let parts: Vec<Value> = if sep.is_empty() {
                    s.chars().map(|c| Value::String(c.to_string())).collect()
                } else {
                    s.split(&sep).map(|p| Value::String(p.to_string())).collect()
                };
                Ok(Value::Array(parts))
            },
        ),
    );

    m.insert(
        "string.join".to_string(),
        (
            vec!["arr".to_string(), "sep".to_string()],
            |args| {
                let arr = match &args[0] {
                    Value::Array(a) => a.clone(),
                    _ => {
                        return Err(KoronuError::Runtime(
                            "string.join: expected array".to_string(),
                        ));
                    }
                };
                let sep = as_str(&args[1], "string.join")?;
                let parts: Vec<String> = arr.iter().map(|v| v.to_string()).collect();
                Ok(Value::String(parts.join(&sep)))
            },
        ),
    );

    m.insert(
        "string.replace".to_string(),
        (
            vec!["s".to_string(), "from".to_string(), "to".to_string()],
            |args| {
                let s = as_str(&args[0], "string.replace")?;
                let from = as_str(&args[1], "string.replace")?;
                let to = as_str(&args[2], "string.replace")?;
                Ok(Value::String(s.replace(&from, &to)))
            },
        ),
    );

    m.insert(
        "string.contains".to_string(),
        (
            vec!["s".to_string(), "sub".to_string()],
            |args| {
                let s = as_str(&args[0], "string.contains")?;
                let sub = as_str(&args[1], "string.contains")?;
                Ok(Value::Bool(s.contains(&sub)))
            },
        ),
    );

    m.insert(
        "string.starts_with".to_string(),
        (
            vec!["s".to_string(), "prefix".to_string()],
            |args| {
                let s = as_str(&args[0], "string.starts_with")?;
                let p = as_str(&args[1], "string.starts_with")?;
                Ok(Value::Bool(s.starts_with(&p)))
            },
        ),
    );

    m.insert(
        "string.ends_with".to_string(),
        (
            vec!["s".to_string(), "suffix".to_string()],
            |args| {
                let s = as_str(&args[0], "string.ends_with")?;
                let p = as_str(&args[1], "string.ends_with")?;
                Ok(Value::Bool(s.ends_with(&p)))
            },
        ),
    );

    m.insert(
        "string.slice".to_string(),
        (
            vec!["s".to_string(), "start".to_string(), "end".to_string()],
            |args| {
                let s = as_str(&args[0], "string.slice")?;
                let chars: Vec<char> = s.chars().collect();
                let start = match &args[1] {
                    Value::Integer(i) => *i as usize,
                    _ => {
                        return Err(KoronuError::Runtime(
                            "string.slice: start must be integer".to_string(),
                        ));
                    }
                };
                let end = match &args[2] {
                    Value::Integer(i) => *i as usize,
                    _ => {
                        return Err(KoronuError::Runtime(
                            "string.slice: end must be integer".to_string(),
                        ));
                    }
                };
                if start > chars.len() || end > chars.len() || start > end {
                    return Err(KoronuError::Runtime(
                        "string.slice: index out of range".to_string(),
                    ));
                }
                Ok(Value::String(chars[start..end].iter().collect()))
            },
        ),
    );

    m.insert(
        "string.char_at".to_string(),
        (
            vec!["s".to_string(), "i".to_string()],
            |args| {
                let s = as_str(&args[0], "string.char_at")?;
                let i = match &args[1] {
                    Value::Integer(i) => *i as usize,
                    _ => {
                        return Err(KoronuError::Runtime(
                            "string.char_at: index must be integer".to_string(),
                        ));
                    }
                };
                match s.chars().nth(i) {
                    Some(c) => Ok(Value::String(c.to_string())),
                    None => Ok(Value::Null),
                }
            },
        ),
    );

    m.insert(
        "string.reverse".to_string(),
        (
            vec!["s".to_string()],
            |args| Ok(Value::String(as_str(&args[0], "string.reverse")?.chars().rev().collect())),
        ),
    );

    m.insert(
        "string.repeat".to_string(),
        (
            vec!["s".to_string(), "n".to_string()],
            |args| {
                let s = as_str(&args[0], "string.repeat")?;
                let n = match &args[1] {
                    Value::Integer(i) => *i as usize,
                    _ => {
                        return Err(KoronuError::Runtime(
                            "string.repeat: n must be integer".to_string(),
                        ));
                    }
                };
                Ok(Value::String(s.repeat(n)))
            },
        ),
    );
}
