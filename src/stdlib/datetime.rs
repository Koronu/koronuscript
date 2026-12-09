use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::KoronuError;
use crate::interpreter::eval::NativeFunc;
use crate::value::Value;

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "datetime.now".to_string(),
        (Vec::new(), |_args| Ok(Value::Integer(now_secs()))),
    );

    m.insert(
        "datetime.year".to_string(),
        (
            vec!["ts".to_string()],
            |args| {
                let ts = as_i64(&args[0])?;
                Ok(Value::Integer(secs_to_date(ts).0))
            },
        ),
    );
    m.insert(
        "datetime.month".to_string(),
        (
            vec!["ts".to_string()],
            |args| {
                let ts = as_i64(&args[0])?;
                Ok(Value::Integer(secs_to_date(ts).1))
            },
        ),
    );
    m.insert(
        "datetime.day".to_string(),
        (
            vec!["ts".to_string()],
            |args| {
                let ts = as_i64(&args[0])?;
                Ok(Value::Integer(secs_to_date(ts).2))
            },
        ),
    );
    m.insert(
        "datetime.hour".to_string(),
        (
            vec!["ts".to_string()],
            |args| {
                let ts = as_i64(&args[0])?;
                Ok(Value::Integer((ts % 86400) / 3600))
            },
        ),
    );
    m.insert(
        "datetime.minute".to_string(),
        (
            vec!["ts".to_string()],
            |args| {
                let ts = as_i64(&args[0])?;
                Ok(Value::Integer((ts % 3600) / 60))
            },
        ),
    );
    m.insert(
        "datetime.second".to_string(),
        (
            vec!["ts".to_string()],
            |args| {
                let ts = as_i64(&args[0])?;
                Ok(Value::Integer(ts % 60))
            },
        ),
    );
}

fn as_i64(v: &Value) -> Result<i64, KoronuError> {
    match v {
        Value::Integer(i) => Ok(*i),
        _ => Err(KoronuError::Runtime(
            "datetime: expected integer timestamp".to_string(),
        )),
    }
}

fn secs_to_date(ts: i64) -> (i64, i64, i64) {
    let days = ts / 86400;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
