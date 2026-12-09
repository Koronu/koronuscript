pub mod array;
pub mod datetime;
pub mod dict;
pub mod http;
pub mod json;
pub mod math;
pub mod os;
pub mod random;
pub mod string;

use std::collections::HashMap;

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

pub fn all_natives() -> HashMap<String, (Vec<String>, NativeFunc)> {
    let mut m = HashMap::new();
    math::register(&mut m);
    datetime::register(&mut m);
    array::register(&mut m);
    dict::register(&mut m);
    json::register(&mut m);
    string::register(&mut m);
    random::register(&mut m);
    os::register(&mut m);
    http::register(&mut m);
    m
}

pub fn expect_num(v: &Value, fname: &str) -> Result<f64, KoronuError> {
    match v {
        Value::Integer(i) => Ok(*i as f64),
        Value::Float(f) => Ok(*f),
        _ => Err(KoronuError::Runtime(format!(
            "{}: expected number, got {}",
            fname,
            type_name(v)
        ))),
    }
}

pub fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Integer(_) => "integer",
        Value::Float(_) => "float",
        Value::String(_) => "string",
        Value::Bool(_) => "bool",
        Value::Array(_) => "array",
        Value::Dict(_) => "dict",
    }
}
