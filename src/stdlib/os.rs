use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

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
        "os.cwd".to_string(),
        (Vec::new(), |_args| {
            let p = std::env::current_dir()
                .map_err(|e| KoronuError::Runtime(format!("os.cwd: {}", e)))?;
            Ok(Value::String(p.display().to_string()))
        }),
    );

    m.insert(
        "os.chdir".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.chdir")?;
                std::env::set_current_dir(&p)
                    .map_err(|e| KoronuError::Runtime(format!("os.chdir: {}", e)))?;
                Ok(Value::Null)
            },
        ),
    );

    m.insert(
        "os.listdir".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.listdir")?;
                let base = if p.is_empty() { PathBuf::from(".") } else { PathBuf::from(p) };
                let mut names = Vec::new();
                let entries = fs::read_dir(&base)
                    .map_err(|e| KoronuError::Runtime(format!("os.listdir: {}", e)))?;
                for entry in entries {
                    if let Ok(e) = entry {
                        if let Some(n) = e.file_name().to_str() {
                            names.push(Value::String(n.to_string()));
                        }
                    }
                }
                names.sort_by(|a, b| a.to_string().cmp(&b.to_string()));
                Ok(Value::Array(names))
            },
        ),
    );

    m.insert(
        "os.read".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.read")?;
                let content = fs::read_to_string(&p)
                    .map_err(|e| KoronuError::Runtime(format!("os.read: {}", e)))?;
                Ok(Value::String(content))
            },
        ),
    );

    m.insert(
        "os.write".to_string(),
        (
            vec!["path".to_string(), "content".to_string()],
            |args| {
                let p = as_str(&args[0], "os.write")?;
                let c = as_str(&args[1], "os.write")?;
                fs::write(&p, c)
                    .map_err(|e| KoronuError::Runtime(format!("os.write: {}", e)))?;
                Ok(Value::Null)
            },
        ),
    );

    m.insert(
        "os.append".to_string(),
        (
            vec!["path".to_string(), "content".to_string()],
            |args| {
                use std::io::Write;
                let p = as_str(&args[0], "os.append")?;
                let c = as_str(&args[1], "os.append")?;
                let mut f = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&p)
                    .map_err(|e| KoronuError::Runtime(format!("os.append: {}", e)))?;
                f.write_all(c.as_bytes())
                    .map_err(|e| KoronuError::Runtime(format!("os.append: {}", e)))?;
                Ok(Value::Null)
            },
        ),
    );

    m.insert(
        "os.exists".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.exists")?;
                Ok(Value::Bool(std::path::Path::new(&p).exists()))
            },
        ),
    );

    m.insert(
        "os.is_dir".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.is_dir")?;
                Ok(Value::Bool(std::path::Path::new(&p).is_dir()))
            },
        ),
    );

    m.insert(
        "os.is_file".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.is_file")?;
                Ok(Value::Bool(std::path::Path::new(&p).is_file()))
            },
        ),
    );

    m.insert(
        "os.mkdir".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.mkdir")?;
                fs::create_dir_all(&p)
                    .map_err(|e| KoronuError::Runtime(format!("os.mkdir: {}", e)))?;
                Ok(Value::Null)
            },
        ),
    );

    m.insert(
        "os.remove".to_string(),
        (
            vec!["path".to_string()],
            |args| {
                let p = as_str(&args[0], "os.remove")?;
                let path = std::path::Path::new(&p);
                if path.is_dir() {
                    fs::remove_dir_all(path)
                        .map_err(|e| KoronuError::Runtime(format!("os.remove: {}", e)))?;
                } else {
                    fs::remove_file(path)
                        .map_err(|e| KoronuError::Runtime(format!("os.remove: {}", e)))?;
                }
                Ok(Value::Null)
            },
        ),
    );
}
