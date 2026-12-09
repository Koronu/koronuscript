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

fn make_response(status: u16, body: String) -> Value {
    let mut d = HashMap::new();
    d.insert("status".to_string(), Value::Integer(status as i64));
    d.insert("body".to_string(), Value::String(body));
    Value::Dict(d)
}

pub fn register(m: &mut HashMap<String, (Vec<String>, NativeFunc)>) {
    m.insert(
        "http.get".to_string(),
        (
            vec!["url".to_string()],
            |args| {
                let url = as_str(&args[0], "http.get")?;
                match ureq::get(&url).call() {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(status, body))
                    }
                    Err(ureq::Error::Status(code, resp)) => {
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(code, body))
                    }
                    Err(e) => Err(KoronuError::Runtime(format!("http.get: {}", e))),
                }
            },
        ),
    );

    m.insert(
        "http.post".to_string(),
        (
            vec!["url".to_string(), "body".to_string()],
            |args| {
                let url = as_str(&args[0], "http.post")?;
                let b = as_str(&args[1], "http.post")?;
                match ureq::post(&url)
                    .set("Content-Type", "application/json")
                    .send_string(&b)
                {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(status, body))
                    }
                    Err(ureq::Error::Status(code, resp)) => {
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(code, body))
                    }
                    Err(e) => Err(KoronuError::Runtime(format!("http.post: {}", e))),
                }
            },
        ),
    );

    m.insert(
        "http.put".to_string(),
        (
            vec!["url".to_string(), "body".to_string()],
            |args| {
                let url = as_str(&args[0], "http.put")?;
                let b = as_str(&args[1], "http.put")?;
                match ureq::put(&url)
                    .set("Content-Type", "application/json")
                    .send_string(&b)
                {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(status, body))
                    }
                    Err(ureq::Error::Status(code, resp)) => {
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(code, body))
                    }
                    Err(e) => Err(KoronuError::Runtime(format!("http.put: {}", e))),
                }
            },
        ),
    );

    m.insert(
        "http.delete".to_string(),
        (
            vec!["url".to_string()],
            |args| {
                let url = as_str(&args[0], "http.delete")?;
                match ureq::delete(&url).call() {
                    Ok(resp) => {
                        let status = resp.status();
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(status, body))
                    }
                    Err(ureq::Error::Status(code, resp)) => {
                        let body = resp.into_string().unwrap_or_default();
                        Ok(make_response(code, body))
                    }
                    Err(e) => Err(KoronuError::Runtime(format!("http.delete: {}", e))),
                }
            },
        ),
    );
}
