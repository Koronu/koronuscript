use std::collections::HashMap;

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "json.parse".to_string(),
        (
            vec!["s".to_string()],
            |args| {
                let s = match &args[0] {
                    Value::String(s) => s.clone(),
                    _ => {
                        return Err(KoronuError::Runtime(
                            "json.parse: expected string".to_string(),
                        ));
                    }
                };
                parse_json(&s)
            },
        ),
    );

    m.insert(
        "json.stringify".to_string(),
        (
            vec!["v".to_string()],
            |args| Ok(Value::String(stringify(&args[0]))),
        ),
    );
}

fn parse_json(s: &str) -> Result<Value, KoronuError> {
    let mut chars: Vec<char> = s.chars().collect();
    let mut pos = 0usize;
    let v = parse_value(&mut chars, &mut pos)?;
    skip_ws(&mut chars, &mut pos);
    if pos < chars.len() {
        return Err(KoronuError::Runtime(
            "json.parse: trailing characters".to_string(),
        ));
    }
    Ok(v)
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_value(chars: &mut [char], pos: &mut usize) -> Result<Value, KoronuError> {
    skip_ws(chars, pos);
    if *pos >= chars.len() {
        return Err(KoronuError::Runtime("json.parse: unexpected end".to_string()));
    }
    match chars[*pos] {
        '"' => parse_string(chars, pos).map(Value::String),
        't' => {
            expect_lit(chars, pos, "true")?;
            Ok(Value::Bool(true))
        }
        'f' => {
            expect_lit(chars, pos, "false")?;
            Ok(Value::Bool(false))
        }
        'n' => {
            expect_lit(chars, pos, "null")?;
            Ok(Value::Null)
        }
        '[' => parse_array(chars, pos),
        '{' => parse_object(chars, pos),
        _ => parse_number(chars, pos),
    }
}

fn expect_lit(chars: &[char], pos: &mut usize, lit: &str) -> Result<(), KoronuError> {
    for (i, c) in lit.chars().enumerate() {
        if *pos + i >= chars.len() || chars[*pos + i] != c {
            return Err(KoronuError::Runtime(format!(
                "json.parse: expected '{}'",
                lit
            )));
        }
    }
    *pos += lit.chars().count();
    Ok(())
}

fn parse_string(chars: &[char], pos: &mut usize) -> Result<String, KoronuError> {
    if chars[*pos] != '"' {
        return Err(KoronuError::Runtime(
            "json.parse: expected string".to_string(),
        ));
    }
    *pos += 1;
    let mut s = String::new();
    while *pos < chars.len() {
        match chars[*pos] {
            '"' => {
                *pos += 1;
                return Ok(s);
            }
            '\\' => {
                *pos += 1;
                if *pos >= chars.len() {
                    return Err(KoronuError::Runtime(
                        "json.parse: bad escape".to_string(),
                    ));
                }
                match chars[*pos] {
                    '"' => s.push('"'),
                    '\\' => s.push('\\'),
                    '/' => s.push('/'),
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    'b' => s.push('\u{0008}'),
                    'f' => s.push('\u{000C}'),
                    'u' => {
                        if *pos + 4 >= chars.len() {
                            return Err(KoronuError::Runtime(
                                "json.parse: bad unicode escape".to_string(),
                            ));
                        }
                        let hex: String = chars[*pos + 1..*pos + 5].iter().collect();
                        *pos += 4;
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(c) = char::from_u32(code) {
                                s.push(c);
                            }
                        }
                    }
                    _ => {
                        return Err(KoronuError::Runtime(
                            "json.parse: bad escape".to_string(),
                        ));
                    }
                }
                *pos += 1;
            }
            c => {
                s.push(c);
                *pos += 1;
            }
        }
    }
    Err(KoronuError::Runtime(
        "json.parse: unterminated string".to_string(),
    ))
}

fn parse_number(chars: &[char], pos: &mut usize) -> Result<Value, KoronuError> {
    let start = *pos;
    if *pos < chars.len() && (chars[*pos] == '-' || chars[*pos] == '+') {
        *pos += 1;
    }
    while *pos < chars.len() && chars[*pos].is_ascii_digit() {
        *pos += 1;
    }
    let mut is_float = false;
    if *pos < chars.len() && chars[*pos] == '.' {
        is_float = true;
        *pos += 1;
        while *pos < chars.len() && chars[*pos].is_ascii_digit() {
            *pos += 1;
        }
    }
    if *pos < chars.len() && (chars[*pos] == 'e' || chars[*pos] == 'E') {
        is_float = true;
        *pos += 1;
        if *pos < chars.len() && (chars[*pos] == '-' || chars[*pos] == '+') {
            *pos += 1;
        }
        while *pos < chars.len() && chars[*pos].is_ascii_digit() {
            *pos += 1;
        }
    }
    let s: String = chars[start..*pos].iter().collect();
    if is_float {
        s.parse::<f64>()
            .map(Value::Float)
            .map_err(|_| KoronuError::Runtime("json.parse: bad number".to_string()))
    } else {
        s.parse::<i64>()
            .map(Value::Integer)
            .map_err(|_| KoronuError::Runtime("json.parse: bad number".to_string()))
    }
}

fn parse_array(chars: &mut [char], pos: &mut usize) -> Result<Value, KoronuError> {
    *pos += 1;
    skip_ws(chars, pos);
    let mut arr = Vec::new();
    if *pos < chars.len() && chars[*pos] == ']' {
        *pos += 1;
        return Ok(Value::Array(arr));
    }
    loop {
        arr.push(parse_value(chars, pos)?);
        skip_ws(chars, pos);
        if *pos >= chars.len() {
            return Err(KoronuError::Runtime(
                "json.parse: unterminated array".to_string(),
            ));
        }
        match chars[*pos] {
            ',' => {
                *pos += 1;
            }
            ']' => {
                *pos += 1;
                return Ok(Value::Array(arr));
            }
            _ => {
                return Err(KoronuError::Runtime(
                    "json.parse: expected ',' or ']'".to_string(),
                ));
            }
        }
    }
}

fn parse_object(chars: &mut [char], pos: &mut usize) -> Result<Value, KoronuError> {
    *pos += 1;
    skip_ws(chars, pos);
    let mut d = HashMap::new();
    if *pos < chars.len() && chars[*pos] == '}' {
        *pos += 1;
        return Ok(Value::Dict(d));
    }
    loop {
        skip_ws(chars, pos);
        let key = parse_string(chars, pos)?;
        skip_ws(chars, pos);
        if *pos >= chars.len() || chars[*pos] != ':' {
            return Err(KoronuError::Runtime(
                "json.parse: expected ':'".to_string(),
            ));
        }
        *pos += 1;
        let v = parse_value(chars, pos)?;
        d.insert(key, v);
        skip_ws(chars, pos);
        if *pos >= chars.len() {
            return Err(KoronuError::Runtime(
                "json.parse: unterminated object".to_string(),
            ));
        }
        match chars[*pos] {
            ',' => {
                *pos += 1;
            }
            '}' => {
                *pos += 1;
                return Ok(Value::Dict(d));
            }
            _ => {
                return Err(KoronuError::Runtime(
                    "json.parse: expected ',' or '}'".to_string(),
                ));
            }
        }
    }
}

fn stringify(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Integer(i) => i.to_string(),
        Value::Float(f) => {
            if f.fract() == 0.0 {
                format!("{:.1}", f)
            } else {
                f.to_string()
            }
        }
        Value::String(s) => format!("\"{}\"", escape_json(s)),
        Value::Bool(b) => b.to_string(),
        Value::Array(arr) => {
            let parts: Vec<String> = arr.iter().map(stringify).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Dict(d) => {
            let parts: Vec<String> = d
                .iter()
                .map(|(k, v)| format!("\"{}\":{}", escape_json(k), stringify(v)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}
