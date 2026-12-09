use std::collections::HashMap;

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

use super::expect_num;

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "math.sqrt".to_string(),
        (
            vec!["x".to_string()],
            |args| {
                let x = expect_num(&args[0], "math.sqrt")?;
                if x < 0.0 {
                    return Err(KoronuError::Runtime(
                        "math.sqrt: negative number".to_string(),
                    ));
                }
                Ok(Value::Float(x.sqrt()))
            },
        ),
    );

    m.insert(
        "math.floor".to_string(),
        (
            vec!["x".to_string()],
            |args| {
                let x = expect_num(&args[0], "math.floor")?;
                Ok(Value::Float(x.floor()))
            },
        ),
    );

    m.insert(
        "math.ceil".to_string(),
        (
            vec!["x".to_string()],
            |args| {
                let x = expect_num(&args[0], "math.ceil")?;
                Ok(Value::Float(x.ceil()))
            },
        ),
    );

    m.insert(
        "math.round".to_string(),
        (
            vec!["x".to_string()],
            |args| {
                let x = expect_num(&args[0], "math.round")?;
                Ok(Value::Float(x.round()))
            },
        ),
    );

    m.insert(
        "math.sin".to_string(),
        (
            vec!["x".to_string()],
            |args| {
                let x = expect_num(&args[0], "math.sin")?;
                Ok(Value::Float(x.sin()))
            },
        ),
    );

    m.insert(
        "math.cos".to_string(),
        (
            vec!["x".to_string()],
            |args| {
                let x = expect_num(&args[0], "math.cos")?;
                Ok(Value::Float(x.cos()))
            },
        ),
    );

    m.insert(
        "math.tan".to_string(),
        (
            vec!["x".to_string()],
            |args| {
                let x = expect_num(&args[0], "math.tan")?;
                Ok(Value::Float(x.tan()))
            },
        ),
    );

    m.insert(
        "math.pow".to_string(),
        (
            vec!["base".to_string(), "exp".to_string()],
            |args| {
                let b = expect_num(&args[0], "math.pow")?;
                let e = expect_num(&args[1], "math.pow")?;
                Ok(Value::Float(b.powf(e)))
            },
        ),
    );

    m.insert(
        "math.abs".to_string(),
        (
            vec!["x".to_string()],
            |args| match &args[0] {
                Value::Integer(i) => Ok(Value::Integer(i.abs())),
                Value::Float(f) => Ok(Value::Float(f.abs())),
                _ => Err(KoronuError::Runtime(
                    "math.abs: expected number".to_string(),
                )),
            },
        ),
    );
}
