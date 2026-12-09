use std::collections::HashMap;

use rand::seq::SliceRandom;
use rand::Rng;

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "random.int".to_string(),
        (
            vec!["min".to_string(), "max".to_string()],
            |args| {
                let min = match &args[0] {
                    Value::Integer(i) => *i,
                    _ => {
                        return Err(KoronuError::Runtime(
                            "random.int: min must be integer".to_string(),
                        ));
                    }
                };
                let max = match &args[1] {
                    Value::Integer(i) => *i,
                    _ => {
                        return Err(KoronuError::Runtime(
                            "random.int: max must be integer".to_string(),
                        ));
                    }
                };
                if min > max {
                    return Err(KoronuError::Runtime(
                        "random.int: min > max".to_string(),
                    ));
                }
                let mut rng = rand::thread_rng();
                Ok(Value::Integer(rng.gen_range(min..=max)))
            },
        ),
    );

    m.insert(
        "random.float".to_string(),
        (Vec::new(), |_args| {
            let mut rng = rand::thread_rng();
            let f: f64 = rng.gen();
            Ok(Value::Float(f))
        }),
    );

    m.insert(
        "random.bool".to_string(),
        (Vec::new(), |_args| {
            let mut rng = rand::thread_rng();
            let b: bool = rng.gen();
            Ok(Value::Bool(b))
        }),
    );

    m.insert(
        "random.choice".to_string(),
        (
            vec!["arr".to_string()],
            |args| match &args[0] {
                Value::Array(arr) => {
                    if arr.is_empty() {
                        return Err(KoronuError::Runtime(
                            "random.choice: empty array".to_string(),
                        ));
                    }
                    let mut rng = rand::thread_rng();
                    Ok(arr.choose(&mut rng).cloned().unwrap_or(Value::Null))
                }
                _ => Err(KoronuError::Runtime(
                    "random.choice: expected array".to_string(),
                )),
            },
        ),
    );

    m.insert(
        "random.shuffle".to_string(),
        (
            vec!["arr".to_string()],
            |args| match &args[0] {
                Value::Array(arr) => {
                    let mut v = arr.clone();
                    let mut rng = rand::thread_rng();
                    v.shuffle(&mut rng);
                    Ok(Value::Array(v))
                }
                _ => Err(KoronuError::Runtime(
                    "random.shuffle: expected array".to_string(),
                )),
            },
        ),
    );
}
