use std::collections::HashMap;

use crate::value::Value;

#[derive(Debug, Clone)]
pub struct VarInfo {
    pub name: String,
    pub value: Value,
}

#[derive(Debug, Default, Clone)]
pub struct Environment {
    vars: HashMap<String, VarInfo>,
}

impl Environment {
    pub fn new() -> Self {
        Self { vars: HashMap::new() }
    }

    pub fn define(&mut self, keyword: String, name: String, value: Value) {
        self.vars.insert(keyword, VarInfo { name, value });
    }

    pub fn assign(&mut self, keyword: &str, value: Value) -> bool {
        if let Some(v) = self.vars.get_mut(keyword) {
            v.value = value;
            true
        } else {
            false
        }
    }

    pub fn get(&self, keyword: &str) -> Option<&Value> {
        self.vars.get(keyword).map(|v| &v.value)
    }

    pub fn get_info(&self, keyword: &str) -> Option<&VarInfo> {
        self.vars.get(keyword)
    }

    pub fn contains(&self, keyword: &str) -> bool {
        self.vars.contains_key(keyword)
    }

    pub fn remove(&mut self, keyword: &str) {
        self.vars.remove(keyword);
    }

    pub fn snapshot(&self) -> HashMap<String, VarInfo> {
        self.vars.clone()
    }

    pub fn restore(&mut self, snapshot: HashMap<String, VarInfo>) {
        self.vars = snapshot;
    }

    pub fn keys_snapshot(&self) -> Vec<String> {
        self.vars.keys().cloned().collect()
    }

    pub fn drop_new_since(&mut self, keys_before: &[String]) {
        let before: std::collections::HashSet<&String> = keys_before.iter().collect();
        self.vars.retain(|k, _| before.contains(k));
    }
}
