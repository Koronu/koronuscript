use std::collections::HashMap;

use crate::ast::expr::{BinaryOp, Expr, UnaryOp};
use crate::ast::Node;
use crate::error::KoronuError;
use crate::runtime::Runtime;
use crate::value::Value;

use super::env::Environment;

pub type FuncDef = (Vec<String>, Vec<Node>);
pub type NativeFunc = fn(&[Value]) -> Result<Value, KoronuError>;

pub struct EvalContext<'a, R: Runtime> {
    pub env: &'a mut Environment,
    pub funcs: &'a HashMap<String, FuncDef>,
    pub natives: &'a HashMap<String, (Vec<String>, NativeFunc)>,
    pub runtime: &'a mut R,
    pub call_depth: usize,
}

const MAX_CALL_DEPTH: usize = 256;

impl<'a, R: Runtime> EvalContext<'a, R> {
    pub fn eval(&mut self, expr: &Expr) -> Result<Value, KoronuError> {
        match expr {
            Expr::Literal(v) => Ok(v.clone()),
            Expr::Variable(name) => match self.env.get(name) {
                Some(v) => Ok(v.clone()),
                None => Ok(Value::String(name.clone())),
            },
            Expr::Ask { prompt } => {
                let rendered = render_prompt(prompt, self.env);
                if !rendered.is_empty() {
                    self.runtime.print_inline(&rendered);
                }
                let raw = self
                    .runtime
                    .read_line()
                    .map_err(|e| KoronuError::Runtime(format!("failed to read input: {}", e)))?;
                Ok(infer_value(raw))
            }
            Expr::Call { callee, args, .. } => self.eval_call(callee, args),
            Expr::Index { target, index, line, column } => {
                let t = self.eval(target)?;
                let i = self.eval(index)?;
                index_value(&t, &i, *line, *column)
            }
            Expr::Dot { target, key, line, column } => {
                // Qualified variable access from imported modules (e.g. math.pi).
                if let Expr::Variable(n) = &**target {
                    let qualified = format!("{}.{}", n, key);
                    if self.env.contains(&qualified) {
                        return Ok(self.env.get(&qualified).cloned().unwrap_or(Value::Null));
                    }
                }
                let t = self.eval(target)?;
                match t {
                    Value::Dict(d) => Ok(d.get(key).cloned().unwrap_or(Value::Null)),
                    Value::Array(_) => Err(KoronuError::Runtime(format!(
                        "dot access not allowed on array at line {}, column {}",
                        line, column
                    ))),
                    other => Err(KoronuError::Runtime(format!(
                        "cannot dot-access {} at line {}, column {}",
                        type_name(&other), line, column
                    ))),
                }
            }
            Expr::ArrayLit(items) => {
                let mut arr = Vec::new();
                for e in items {
                    arr.push(self.eval(e)?);
                }
                Ok(Value::Array(arr))
            }
            Expr::DictLit(pairs) => {
                let mut d = HashMap::new();
                for (k, v) in pairs {
                    let val = self.eval(v)?;
                    d.insert(k.clone(), val);
                }
                Ok(Value::Dict(d))
            }
            Expr::Grouping(inner) => self.eval(inner),
            Expr::Unary { op, expr } => {
                let v = self.eval(expr)?;
                match op {
                    UnaryOp::Neg => match v {
                        Value::Integer(i) => Ok(Value::Integer(-i)),
                        Value::Float(f) => Ok(Value::Float(-f)),
                        _ => Err(KoronuError::Runtime(
                            "unary '-' requires a number".to_string(),
                        )),
                    },
                    UnaryOp::Not => Ok(Value::Bool(!v.is_truthy())),
                }
            }
            Expr::Binary { op, left, right } => {
                if matches!(op, BinaryOp::And) {
                    let l = self.eval(left)?;
                    if !l.is_truthy() {
                        return Ok(Value::Bool(false));
                    }
                    let r = self.eval(right)?;
                    return Ok(Value::Bool(r.is_truthy()));
                }
                if matches!(op, BinaryOp::Or) {
                    let l = self.eval(left)?;
                    if l.is_truthy() {
                        return Ok(Value::Bool(true));
                    }
                    let r = self.eval(right)?;
                    return Ok(Value::Bool(r.is_truthy()));
                }
                let l = self.eval(left)?;
                let r = self.eval(right)?;
                apply_binary(*op, l, r)
            }
        }
    }

    fn eval_call(&mut self, callee: &str, args: &[Expr]) -> Result<Value, KoronuError> {
        // Builtin type conversion functions
        match callee {
            "int" => {
                if args.len() != 1 {
                    return Err(KoronuError::Runtime(format!(
                        "int() expects 1 argument, got {}",
                        args.len()
                    )));
                }
                let v = self.eval(&args[0])?;
                return builtin_int(&v);
            }
            "float" => {
                if args.len() != 1 {
                    return Err(KoronuError::Runtime(format!(
                        "float() expects 1 argument, got {}",
                        args.len()
                    )));
                }
                let v = self.eval(&args[0])?;
                return builtin_float(&v);
            }
            "str" => {
                if args.len() != 1 {
                    return Err(KoronuError::Runtime(format!(
                        "str() expects 1 argument, got {}",
                        args.len()
                    )));
                }
                let v = self.eval(&args[0])?;
                return Ok(Value::String(v.to_string()));
            }
            "len" => {
                if args.len() != 1 {
                    return Err(KoronuError::Runtime(format!(
                        "len() expects 1 argument, got {}",
                        args.len()
                    )));
                }
                let v = self.eval(&args[0])?;
                return builtin_len(&v);
            }
            _ => {}
        }

        if let Some((params, f)) = self.natives.get(callee) {
            if params.len() != args.len() {
                return Err(KoronuError::Runtime(format!(
                    "native function '{}' expects {} argument(s), got {}",
                    callee, params.len(), args.len()
                )));
            }
            let mut values = Vec::new();
            for a in args {
                values.push(self.eval(a)?);
            }
            return f(&values);
        }

        let (params, body) = match self.funcs.get(callee) {
            Some(f) => (f.0.clone(), f.1.clone()),
            None => {
                return Err(KoronuError::Runtime(format!(
                    "undefined function '{}'",
                    callee
                )));
            }
        };
        if params.len() != args.len() {
            return Err(KoronuError::Runtime(format!(
                "function '{}' expects {} argument(s), got {}",
                callee,
                params.len(),
                args.len()
            )));
        }
        let mut values = Vec::new();
        for a in args {
            values.push(self.eval(a)?);
        }
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(KoronuError::Runtime(format!(
                "maximum call depth ({}) exceeded",
                MAX_CALL_DEPTH
            )));
        }
        let snapshot = self.env.snapshot();
        for (i, p) in params.iter().enumerate() {
            self.env.define(p.clone(), p.clone(), values[i].clone());
        }
        self.call_depth += 1;
        let result = self.run_func_body(&body);
        self.call_depth -= 1;
        self.env.restore(snapshot);
        result
    }

    fn run_func_body(&mut self, body: &[Node]) -> Result<Value, KoronuError> {
        for n in body {
            match self.run_stmt(n)? {
                FlowOrValue::Return(v) => return Ok(v),
                FlowOrValue::Break => {
                    return Err(KoronuError::Runtime(
                        "'break' outside of loop".to_string(),
                    ));
                }
                FlowOrValue::Continue => {
                    return Err(KoronuError::Runtime(
                        "'continue' outside of loop".to_string(),
                    ));
                }
                FlowOrValue::Normal => {}
            }
        }
        Ok(Value::Null)
    }

    fn run_stmt(&mut self, node: &Node) -> Result<FlowOrValue, KoronuError> {
        match node {
            Node::Return { value, .. } => {
                let v = match value {
                    Some(e) => self.eval(e)?,
                    None => Value::Null,
                };
                Ok(FlowOrValue::Return(v))
            }
            Node::ExprStmt { expr, .. } => {
                self.eval(expr)?;
                Ok(FlowOrValue::Normal)
            }
            Node::If { condition, then_branch, else_branch, .. } => {
                let c = self.eval(condition)?;
                if c.is_truthy() {
                    let before = self.env.keys_snapshot();
                    let result = self.run_block_scoped(then_branch);
                    self.env.drop_new_since(&before);
                    result
                } else if let Some(e) = else_branch {
                    let before = self.env.keys_snapshot();
                    let result = self.run_block_scoped(e);
                    self.env.drop_new_since(&before);
                    result
                } else {
                    Ok(FlowOrValue::Normal)
                }
            }
            Node::While { condition, body, .. } => {
                loop {
                    let c = self.eval(condition)?;
                    if !c.is_truthy() {
                        break;
                    }
                    let before = self.env.keys_snapshot();
                    let result = self.run_block_flow(body);
                    self.env.drop_new_since(&before);
                    match result {
                        Ok(FlowControl::Break) => break,
                        Ok(FlowControl::Return(v)) => return Ok(FlowOrValue::Return(v)),
                        Ok(_) => {}
                        Err(e) => return Err(e),
                    }
                }
                Ok(FlowOrValue::Normal)
            }
            Node::DoWhile { body, condition, .. } => {
                loop {
                    let before = self.env.keys_snapshot();
                    let result = self.run_block_flow(body);
                    self.env.drop_new_since(&before);
                    let should_break = match result {
                        Ok(FlowControl::Break) => true,
                        Ok(FlowControl::Return(v)) => return Ok(FlowOrValue::Return(v)),
                        Ok(_) => false,
                        Err(e) => return Err(e),
                    };
                    if should_break {
                        break;
                    }
                    let c = self.eval(condition)?;
                    if !c.is_truthy() {
                        break;
                    }
                }
                Ok(FlowOrValue::Normal)
            }
            Node::For { keyword, start, end, step, body, .. } => {
                let s = self.eval(start)?;
                let e = self.eval(end)?;
                let st = match step {
                    Some(s) => self.eval(s)?,
                    None => Value::Integer(1),
                };
                let s_i = as_integer(&s).ok_or_else(|| {
                    KoronuError::Runtime("for loop start must be an integer".to_string())
                })?;
                let e_i = as_integer(&e).ok_or_else(|| {
                    KoronuError::Runtime("for loop end must be an integer".to_string())
                })?;
                let step_i = as_integer(&st).ok_or_else(|| {
                    KoronuError::Runtime("for loop step must be an integer".to_string())
                })?;
                if step_i == 0 {
                    return Err(KoronuError::Runtime(
                        "for loop step cannot be zero".to_string(),
                    ));
                }
                let outer_before = self.env.keys_snapshot();
                let had_outer = self.env.contains(keyword);
                let outer_val = self.env.get(keyword).cloned();
                let mut i = s_i;
                loop {
                    if step_i > 0 && i > e_i {
                        break;
                    }
                    if step_i < 0 && i < e_i {
                        break;
                    }
                    let before = self.env.keys_snapshot();
                    let had_kw = self.env.contains(keyword);
                    let saved_kw = self.env.get(keyword).cloned();
                    self.env.define(keyword.clone(), keyword.clone(), Value::Integer(i));
                    let result = self.run_block_flow(body);
                    self.env.drop_new_since(&before);
                    if had_kw {
                        if let Some(v) = saved_kw {
                            self.env.define(keyword.clone(), keyword.clone(), v);
                        }
                    } else {
                        self.env.remove(keyword);
                    }
                    match result {
                        Ok(FlowControl::Break) => break,
                        Ok(FlowControl::Return(v)) => {
                            self.env.drop_new_since(&outer_before);
                            return Ok(FlowOrValue::Return(v));
                        }
                        Ok(_) => {}
                        Err(e) => {
                            self.env.drop_new_since(&outer_before);
                            return Err(e);
                        }
                    }
                    i += step_i;
                }
                if had_outer {
                    if let Some(v) = outer_val {
                        self.env.define(keyword.clone(), keyword.clone(), v);
                    }
                } else {
                    self.env.remove(keyword);
                }
                Ok(FlowOrValue::Normal)
            }
            Node::Print { text, exprs } => {
                let output = if !exprs.is_empty() {
                    let mut out = String::new();
                    for e in exprs {
                        out.push_str(&self.eval(e)?.to_string());
                    }
                    out
                } else {
                    render_print_text(text, self.env)
                };
                self.runtime.print(&output);
                Ok(FlowOrValue::Normal)
            }
            Node::VarDecl { keyword, name, value, .. } => {
                let v = self.eval(value)?;
                self.env.define(keyword.clone(), name.clone(), v);
                Ok(FlowOrValue::Normal)
            }
            Node::MultiVarDecl { keyword, entries, .. } => {
                let mut d = HashMap::new();
                for (k, v) in entries {
                    let val = self.eval(v)?;
                    d.insert(k.clone(), val);
                }
                self.env.define(keyword.clone(), keyword.clone(), Value::Dict(d));
                Ok(FlowOrValue::Normal)
            }
            Node::DotAssign { target_keyword, key, value, line, column } => {
                if !self.env.contains(target_keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "cannot assign to undefined variable '{}' at line {}, column {}",
                        target_keyword, line, column
                    )));
                }
                let v = self.eval(value)?;
                let mut target = self.env.get(target_keyword).cloned().unwrap_or(Value::Null);
                match &mut target {
                    Value::Dict(d) => {
                        d.insert(key.clone(), v);
                    }
                    _ => {
                        return Err(KoronuError::Runtime(format!(
                            "cannot dot-assign to non-dict at line {}, column {}",
                            line, column
                        )));
                    }
                }
                self.env.assign(target_keyword, target);
                Ok(FlowOrValue::Normal)
            }
            Node::Assign { keyword, value, op, .. } => {
                if !self.env.contains(keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "cannot assign to undefined variable '{}'",
                        keyword
                    )));
                }
                let rhs = self.eval(value)?;
                let final_val = match op {
                    None => rhs,
                    Some(binop) => {
                        let current = self.env.get(keyword).cloned().unwrap_or(Value::Null);
                        apply_binary(*binop, current, rhs)?
                    }
                };
                self.env.assign(keyword, final_val);
                Ok(FlowOrValue::Normal)
            }
            Node::IndexAssign { target_keyword, index, value, line, column } => {
                if !self.env.contains(target_keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "cannot assign to undefined variable '{}'",
                        target_keyword
                    )));
                }
                let idx = self.eval(index)?;
                let v = self.eval(value)?;
                let mut target = self.env.get(target_keyword).cloned().unwrap_or(Value::Null);
                index_assign_pub(&mut target, &idx, v, *line, *column)?;
                self.env.assign(target_keyword, target);
                Ok(FlowOrValue::Normal)
            }
            Node::FuncDecl { .. } => Ok(FlowOrValue::Normal),
            Node::NativeDecl { .. } => Ok(FlowOrValue::Normal),
            Node::Import { .. } => Ok(FlowOrValue::Normal),
            Node::Break { .. } => Ok(FlowOrValue::Break),
            Node::Continue { .. } => Ok(FlowOrValue::Continue),
        }
    }

    fn run_block_scoped(&mut self, nodes: &[Node]) -> Result<FlowOrValue, KoronuError> {
        for n in nodes {
            match self.run_stmt(n)? {
                FlowOrValue::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(FlowOrValue::Normal)
    }

    fn run_block_flow(&mut self, nodes: &[Node]) -> Result<FlowControl, KoronuError> {
        for n in nodes {
            match n {
                Node::Break { .. } => return Ok(FlowControl::Break),
                Node::Continue { .. } => return Ok(FlowControl::Continue),
                other => {
                    if let FlowOrValue::Return(v) = self.run_stmt(other)? {
                        return Ok(FlowControl::Return(v));
                    }
                }
            }
        }
        Ok(FlowControl::Normal)
    }
}

enum FlowOrValue {
    Normal,
    Break,
    Continue,
    Return(Value),
}

enum FlowControl {
    Normal,
    Break,
    Continue,
    Return(Value),
}

fn builtin_int(v: &Value) -> Result<Value, KoronuError> {
    match v {
        Value::Integer(i) => Ok(Value::Integer(*i)),
        Value::Float(f) => Ok(Value::Integer(*f as i64)),
        Value::String(s) => {
            let t = s.trim();
            if let Ok(i) = t.parse::<i64>() {
                Ok(Value::Integer(i))
            } else if let Ok(f) = t.parse::<f64>() {
                Ok(Value::Integer(f as i64))
            } else {
                Err(KoronuError::Runtime(format!(
                    "int(): cannot convert '{}' to integer",
                    s
                )))
            }
        }
        Value::Bool(b) => Ok(Value::Integer(if *b { 1 } else { 0 })),
        Value::Null => Ok(Value::Integer(0)),
        _ => Err(KoronuError::Runtime(format!(
            "int(): cannot convert {} to integer",
            type_name(v)
        ))),
    }
}

fn builtin_float(v: &Value) -> Result<Value, KoronuError> {
    match v {
        Value::Integer(i) => Ok(Value::Float(*i as f64)),
        Value::Float(f) => Ok(Value::Float(*f)),
        Value::String(s) => {
            let t = s.trim();
            if let Ok(f) = t.parse::<f64>() {
                Ok(Value::Float(f))
            } else {
                Err(KoronuError::Runtime(format!(
                    "float(): cannot convert '{}' to float",
                    s
                )))
            }
        }
        Value::Bool(b) => Ok(Value::Float(if *b { 1.0 } else { 0.0 })),
        Value::Null => Ok(Value::Float(0.0)),
        _ => Err(KoronuError::Runtime(format!(
            "float(): cannot convert {} to float",
            type_name(v)
        ))),
    }
}

fn builtin_len(v: &Value) -> Result<Value, KoronuError> {
    match v {
        Value::String(s) => Ok(Value::Integer(s.chars().count() as i64)),
        Value::Array(a) => Ok(Value::Integer(a.len() as i64)),
        Value::Dict(d) => Ok(Value::Integer(d.len() as i64)),
        _ => Err(KoronuError::Runtime(format!(
            "len(): unsupported type {}",
            type_name(v)
        ))),
    }
}

fn index_value(target: &Value, index: &Value, line: usize, column: usize) -> Result<Value, KoronuError> {
    match target {
        Value::Array(arr) => match index {
            Value::Integer(i) => {
                if *i < 0 || (*i as usize) >= arr.len() {
                    return Err(KoronuError::Runtime(format!(
                        "array index {} out of bounds (len {}) at line {}, column {}",
                        i, arr.len(), line, column
                    )));
                }
                Ok(arr[*i as usize].clone())
            }
            _ => Err(KoronuError::Runtime(format!(
                "array index must be integer, got {} at line {}, column {}",
                type_name(index), line, column
            ))),
        },
        Value::Dict(d) => match index {
            Value::String(s) => Ok(d.get(s).cloned().unwrap_or(Value::Null)),
            _ => Err(KoronuError::Runtime(format!(
                "dict index must be string, got {} at line {}, column {}",
                type_name(index), line, column
            ))),
        },
        _ => Err(KoronuError::Runtime(format!(
            "cannot index {} at line {}, column {}",
            type_name(target), line, column
        ))),
    }
}

pub fn index_assign_pub(target: &mut Value, index: &Value, value: Value, line: usize, column: usize) -> Result<(), KoronuError> {
    match target {
        Value::Array(arr) => match index {
            Value::Integer(i) => {
                if *i < 0 || (*i as usize) >= arr.len() {
                    return Err(KoronuError::Runtime(format!(
                        "array index {} out of bounds (len {}) at line {}, column {}",
                        i, arr.len(), line, column
                    )));
                }
                arr[*i as usize] = value;
                Ok(())
            }
            _ => Err(KoronuError::Runtime(format!(
                "array index must be integer, got {} at line {}, column {}",
                type_name(index), line, column
            ))),
        },
        Value::Dict(d) => match index {
            Value::String(s) => {
                d.insert(s.clone(), value);
                Ok(())
            }
            _ => Err(KoronuError::Runtime(format!(
                "dict index must be string, got {} at line {}, column {}",
                type_name(index), line, column
            ))),
        },
        _ => Err(KoronuError::Runtime(format!(
            "cannot index-assign {} at line {}, column {}",
            type_name(target), line, column
        ))),
    }
}

pub fn render_prompt(prompt: &str, env: &Environment) -> String {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let mut parts = Vec::new();
    for word in tokens {
        let protected = word.ends_with("\\n");
        let bare = word.trim_end_matches("\\n");
        if !protected && env.contains(bare) {
            parts.push(env.get(bare).unwrap().to_string());
        } else {
            parts.push(bare.to_string());
        }
    }
    let mut out = parts.join(" ");
    if !out.ends_with(' ') {
        out.push(' ');
    }
    out
}

pub fn render_print_text(text: &str, env: &Environment) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let mut parts = Vec::new();
    for word in tokens {
        let protected = word.ends_with("\\n");
        let bare = word.trim_end_matches("\\n");
        if !protected && env.contains(bare) {
            parts.push(env.get(bare).unwrap().to_string());
        } else {
            parts.push(bare.to_string());
        }
    }
    parts.join(" ")
}

fn infer_value(raw: String) -> Value {
    let t = raw.trim();
    if t.is_empty() {
        return Value::String(String::new());
    }
    if t == "true" {
        return Value::Bool(true);
    }
    if t == "false" {
        return Value::Bool(false);
    }
    if t == "null" {
        return Value::Null;
    }
    if let Ok(i) = t.parse::<i64>() {
        return Value::Integer(i);
    }
    if let Ok(f) = t.parse::<f64>() {
        return Value::Float(f);
    }
    Value::String(raw)
}

fn as_integer(v: &Value) -> Option<i64> {
    match v {
        Value::Integer(i) => Some(*i),
        _ => None,
    }
}

pub fn apply_binary(op: BinaryOp, l: Value, r: Value) -> Result<Value, KoronuError> {
    match op {
        BinaryOp::Add => match (&l, &r) {
            (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
            (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a + b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 + b)),
            (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a + *b as f64)),
            (Value::Array(a), Value::Array(b)) => {
                let mut v = a.clone();
                v.extend(b.clone());
                Ok(Value::Array(v))
            }
            _ => Ok(Value::String(format!("{}{}", l, r))),
        },
        BinaryOp::Sub => num_op(&l, &r, "-", |a, b| a - b, |a, b| a - b),
        BinaryOp::Mul => num_op(&l, &r, "*", |a, b| a * b, |a, b| a * b),
        BinaryOp::Div => {
            if is_zero(&r) {
                return Err(KoronuError::Runtime("division by zero".to_string()));
            }
            num_op(&l, &r, "/", |a, b| a / b, |a, b| a / b)
        }
        BinaryOp::Mod => {
            if is_zero(&r) {
                return Err(KoronuError::Runtime("modulo by zero".to_string()));
            }
            match (&l, &r) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a % b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a % b)),
                (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(*a as f64 % b)),
                (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a % *b as f64)),
                _ => Err(type_error("%", &l, &r)),
            }
        }
        BinaryOp::Eq => Ok(Value::Bool(l == r)),
        BinaryOp::NotEq => Ok(Value::Bool(l != r)),
        BinaryOp::Lt => cmp_op(&l, &r, "<", |o| o == std::cmp::Ordering::Less),
        BinaryOp::Gt => cmp_op(&l, &r, ">", |o| o == std::cmp::Ordering::Greater),
        BinaryOp::Le => cmp_op(&l, &r, "<=", |o| o != std::cmp::Ordering::Greater),
        BinaryOp::Ge => cmp_op(&l, &r, ">=", |o| o != std::cmp::Ordering::Less),
        BinaryOp::And | BinaryOp::Or => unreachable!(),
    }
}

fn cmp_op(
    l: &Value,
    r: &Value,
    sym: &str,
    pred: fn(std::cmp::Ordering) -> bool,
) -> Result<Value, KoronuError> {
    let ord = match (l, r) {
        (Value::Integer(a), Value::Integer(b)) => a.cmp(b),
        (Value::Float(a), Value::Float(b)) => a
            .partial_cmp(b)
            .ok_or_else(|| KoronuError::Runtime("cannot compare NaN".to_string()))?,
        (Value::Integer(a), Value::Float(b)) => (*a as f64)
            .partial_cmp(b)
            .ok_or_else(|| KoronuError::Runtime("cannot compare NaN".to_string()))?,
        (Value::Float(a), Value::Integer(b)) => a
            .partial_cmp(&(*b as f64))
            .ok_or_else(|| KoronuError::Runtime("cannot compare NaN".to_string()))?,
        (Value::String(a), Value::String(b)) => a.cmp(b),
        _ => {
            return Err(KoronuError::Runtime(format!(
                "operator '{}' cannot compare {} and {}",
                sym,
                type_name(l),
                type_name(r)
            )));
        }
    };
    Ok(Value::Bool(pred(ord)))
}

fn num_op(
    l: &Value,
    r: &Value,
    sym: &str,
    int_op: fn(i64, i64) -> i64,
    float_op: fn(f64, f64) -> f64,
) -> Result<Value, KoronuError> {
    match (l, r) {
        (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(int_op(*a, *b))),
        (Value::Float(a), Value::Float(b)) => Ok(Value::Float(float_op(*a, *b))),
        (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(float_op(*a as f64, *b))),
        (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(float_op(*a, *b as f64))),
        _ => Err(type_error(sym, l, r)),
    }
}

fn is_zero(v: &Value) -> bool {
    match v {
        Value::Integer(i) => *i == 0,
        Value::Float(f) => *f == 0.0,
        _ => false,
    }
}

fn type_error(op: &str, l: &Value, r: &Value) -> KoronuError {
    KoronuError::Runtime(format!(
        "operator '{}' cannot be applied to {} and {}",
        op,
        type_name(l),
        type_name(r)
    ))
}

fn type_name(v: &Value) -> &'static str {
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
