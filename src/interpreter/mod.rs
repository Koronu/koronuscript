pub mod env;
pub mod eval;

use std::collections::HashMap;
use std::path::PathBuf;

use crate::ast::{Node, Program};
use crate::error::KoronuError;
use crate::runtime::Runtime;

use env::Environment;
use eval::{render_print_text, EvalContext, FuncDef, NativeFunc};

pub struct Interpreter<R: Runtime> {
    runtime: R,
    env: Environment,
    funcs: HashMap<String, FuncDef>,
    natives: HashMap<String, (Vec<String>, NativeFunc)>,
    /// Directory of the script being run; used to resolve `import` libs.
    lib_base: Option<PathBuf>,
}

impl<R: Runtime> Interpreter<R> {
    pub fn new(runtime: R) -> Self {
        Self {
            runtime,
            env: Environment::new(),
            funcs: HashMap::new(),
            natives: crate::stdlib::all_natives(),
            lib_base: None,
        }
    }

    /// Point the interpreter at the running script's directory so that
    /// `import` resolves libraries relative to the script, not only the CWD.
    pub fn with_lib_base(mut self, base: PathBuf) -> Self {
        self.lib_base = Some(base);
        self
    }

    pub fn run(&mut self, program: Program) -> Result<(), KoronuError> {
        for node in program.nodes {
            match self.execute(node)? {
                BlockResult::Normal => {}
                BlockResult::Break => {
                    return Err(KoronuError::Runtime(
                        "'break' outside of loop".to_string(),
                    ));
                }
                BlockResult::Continue => {
                    return Err(KoronuError::Runtime(
                        "'continue' outside of loop".to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    fn execute(&mut self, node: Node) -> Result<BlockResult, KoronuError> {
        match node {
            Node::Print { text, exprs } => {
                let output = if !exprs.is_empty() {
                    let mut out = String::new();
                    for e in &exprs {
                        let mut ctx = EvalContext {
                            env: &mut self.env,
                            funcs: &self.funcs,
                            natives: &self.natives,
                            runtime: &mut self.runtime,
                            call_depth: 0,
                        };
                        let v = ctx.eval(e)?;
                        out.push_str(&v.to_string());
                    }
                    out
                } else {
                    render_print_text(&text, &self.env)
                };
                self.runtime.print(&output);
                Ok(BlockResult::Normal)
            }
            Node::VarDecl { keyword, name, value, .. } => {
                let mut ctx = EvalContext {
                    env: &mut self.env,
                    funcs: &self.funcs,
                    natives: &self.natives,
                    runtime: &mut self.runtime,
                    call_depth: 0,
                };
                let v = ctx.eval(&value)?;
                self.env.define(keyword, name, v);
                Ok(BlockResult::Normal)
            }
            Node::Assign { keyword, value, op, .. } => {
                if !self.env.contains(&keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "cannot assign to undefined variable '{}'",
                        keyword
                    )));
                }
                let mut ctx = EvalContext {
                    env: &mut self.env,
                    funcs: &self.funcs,
                    natives: &self.natives,
                    runtime: &mut self.runtime,
                    call_depth: 0,
                };
                let rhs = ctx.eval(&value)?;
                drop(ctx);
                let final_val = match op {
                    None => rhs,
                    Some(binop) => {
                        let current = self.env.get(&keyword).cloned().unwrap_or(crate::value::Value::Null);
                        eval::apply_binary(binop, current, rhs)?
                    }
                };
                self.env.assign(&keyword, final_val);
                Ok(BlockResult::Normal)
            }
            Node::ExprStmt { expr, .. } => {
                let mut ctx = EvalContext {
                    env: &mut self.env,
                    funcs: &self.funcs,
                    natives: &self.natives,
                    runtime: &mut self.runtime,
                    call_depth: 0,
                };
                ctx.eval(&expr)?;
                Ok(BlockResult::Normal)
            }
            Node::MultiVarDecl { keyword, entries, .. } => {
                let mut d = std::collections::HashMap::new();
                for (k, v) in entries {
                    let mut ctx = EvalContext {
                        env: &mut self.env,
                        funcs: &self.funcs,
                        natives: &self.natives,
                        runtime: &mut self.runtime,
                        call_depth: 0,
                    };
                    let val = ctx.eval(&v)?;
                    drop(ctx);
                    d.insert(k.clone(), val);
                }
                self.env.define(keyword.clone(), keyword.clone(), crate::value::Value::Dict(d));
                Ok(BlockResult::Normal)
            }
            Node::DotAssign { target_keyword, key, value, line, column } => {
                if !self.env.contains(&target_keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "cannot assign to undefined variable '{}' at line {}, column {}",
                        target_keyword, line, column
                    )));
                }
                let mut ctx = EvalContext {
                    env: &mut self.env,
                    funcs: &self.funcs,
                    natives: &self.natives,
                    runtime: &mut self.runtime,
                    call_depth: 0,
                };
                let v = ctx.eval(&value)?;
                drop(ctx);
                let mut target = self.env.get(&target_keyword).cloned().unwrap_or(crate::value::Value::Null);
                match &mut target {
                    crate::value::Value::Dict(d) => {
                        d.insert(key.clone(), v);
                    }
                    _ => {
                        return Err(KoronuError::Runtime(format!(
                            "cannot dot-assign to non-dict at line {}, column {}",
                            line, column
                        )));
                    }
                }
                self.env.assign(&target_keyword, target);
                Ok(BlockResult::Normal)
            }
            Node::IndexAssign { target_keyword, index, value, line, column } => {
                if !self.env.contains(&target_keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "cannot assign to undefined variable '{}'",
                        target_keyword
                    )));
                }
                let mut ctx = EvalContext {
                    env: &mut self.env,
                    funcs: &self.funcs,
                    natives: &self.natives,
                    runtime: &mut self.runtime,
                    call_depth: 0,
                };
                let idx = ctx.eval(&index)?;
                let v = ctx.eval(&value)?;
                drop(ctx);
                let mut target = self.env.get(&target_keyword).cloned().unwrap_or(crate::value::Value::Null);
                eval::index_assign_pub(&mut target, &idx, v, line, column)?;
                self.env.assign(&target_keyword, target);
                Ok(BlockResult::Normal)
            }
            Node::If { condition, then_branch, else_branch, .. } => {
                let mut ctx = EvalContext {
                    env: &mut self.env,
                    funcs: &self.funcs,
                    natives: &self.natives,
                    runtime: &mut self.runtime,
                    call_depth: 0,
                };
                let cond = ctx.eval(&condition)?;
                drop(ctx);
                if cond.is_truthy() {
                    let before = self.env.keys_snapshot();
                    let res = self.run_block_flow(then_branch);
                    self.env.drop_new_since(&before);
                    res
                } else if let Some(else_nodes) = else_branch {
                    let before = self.env.keys_snapshot();
                    let res = self.run_block_flow(else_nodes);
                    self.env.drop_new_since(&before);
                    res
                } else {
                    Ok(BlockResult::Normal)
                }
            }
            Node::While { condition, body, .. } => {
                loop {
                    let mut ctx = EvalContext {
                        env: &mut self.env,
                        funcs: &self.funcs,
                        natives: &self.natives,
                        runtime: &mut self.runtime,
                        call_depth: 0,
                    };
                    let cond = ctx.eval(&condition)?;
                    drop(ctx);
                    if !cond.is_truthy() {
                        break;
                    }
                    let before = self.env.keys_snapshot();
                    let result = self.run_block_flow(body.clone());
                    self.env.drop_new_since(&before);
                    match result? {
                        BlockResult::Break => break,
                        BlockResult::Normal => {}
                        BlockResult::Continue => continue,
                    }
                }
                Ok(BlockResult::Normal)
            }
            Node::DoWhile { body, condition, .. } => {
                loop {
                    let before = self.env.keys_snapshot();
                    let result = self.run_block_flow(body.clone());
                    self.env.drop_new_since(&before);
                    let should_break = match result? {
                        BlockResult::Break => true,
                        BlockResult::Normal => false,
                        BlockResult::Continue => false,
                    };
                    if should_break {
                        break;
                    }
                    let mut ctx = EvalContext {
                        env: &mut self.env,
                        funcs: &self.funcs,
                        natives: &self.natives,
                        runtime: &mut self.runtime,
                        call_depth: 0,
                    };
                    let c = ctx.eval(&condition)?;
                    drop(ctx);
                    if !c.is_truthy() {
                        break;
                    }
                }
                Ok(BlockResult::Normal)
            }
            Node::For { keyword, start, end, step, body, .. } => {
                let mut ctx = EvalContext {
                    env: &mut self.env,
                    funcs: &self.funcs,
                    natives: &self.natives,
                    runtime: &mut self.runtime,
                    call_depth: 0,
                };
                let start_val = ctx.eval(&start)?;
                let end_val = ctx.eval(&end)?;
                let step_val = match &step {
                    Some(s) => ctx.eval(s)?,
                    None => crate::value::Value::Integer(1),
                };
                drop(ctx);
                let start_i = as_integer(&start_val).ok_or_else(|| {
                    KoronuError::Runtime("for loop start must be an integer".to_string())
                })?;
                let end_i = as_integer(&end_val).ok_or_else(|| {
                    KoronuError::Runtime("for loop end must be an integer".to_string())
                })?;
                let step_i = as_integer(&step_val).ok_or_else(|| {
                    KoronuError::Runtime("for loop step must be an integer".to_string())
                })?;
                if step_i == 0 {
                    return Err(KoronuError::Runtime(
                        "for loop step cannot be zero".to_string(),
                    ));
                }
                let had_outer = self.env.contains(&keyword);
                let outer_val = self.env.get(&keyword).cloned();
                let mut i = start_i;
                loop {
                    if step_i > 0 && i > end_i {
                        break;
                    }
                    if step_i < 0 && i < end_i {
                        break;
                    }
                    let before = self.env.keys_snapshot();
                    let had_kw = self.env.contains(&keyword);
                    let saved_kw = self.env.get(&keyword).cloned();
                    self.env
                        .define(keyword.clone(), keyword.clone(), crate::value::Value::Integer(i));
                    let result = self.run_block_flow(body.clone());
                    self.env.drop_new_since(&before);
                    if had_kw {
                        if let Some(v) = saved_kw {
                            self.env.define(keyword.clone(), keyword.clone(), v);
                        }
                    } else {
                        self.env.remove(&keyword);
                    }
                    match result? {
                        BlockResult::Break => break,
                        BlockResult::Normal => {}
                        BlockResult::Continue => {
                            i += step_i;
                            continue;
                        }
                    }
                    i += step_i;
                }
                if had_outer {
                    if let Some(v) = outer_val {
                        self.env.define(keyword.clone(), keyword.clone(), v);
                    }
                } else {
                    self.env.remove(&keyword);
                }
                Ok(BlockResult::Normal)
            }
            Node::FuncDecl { keyword, params, body, line, column } => {
                if self.funcs.contains_key(&keyword) || self.env.contains(&keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "function '{}' already defined at line {}, column {}",
                        keyword, line, column
                    )));
                }
                self.funcs.insert(keyword, (params, body));
                Ok(BlockResult::Normal)
            }
            Node::Import { module, line, column } => {
                self.import_module(&module, line, column)?;
                Ok(BlockResult::Normal)
            }
            Node::NativeDecl { keyword, params, .. } => {
                if !self.natives.contains_key(&keyword) {
                    return Err(KoronuError::Runtime(format!(
                        "native function '{}' not found in runtime",
                        keyword
                    )));
                }
                let _ = params;
                Ok(BlockResult::Normal)
            }
            Node::Return { line, column, .. } => Err(KoronuError::Runtime(format!(
                "'return' outside of function at line {}, column {}",
                line, column
            ))),
            Node::Break { .. } => Ok(BlockResult::Break),
            Node::Continue { .. } => Ok(BlockResult::Continue),
        }
    }

    fn import_module(&mut self, module: &str, line: usize, column: usize) -> Result<(), KoronuError> {
        let _ = (line, column);
        let src = crate::source::SourceFile::load_lib(
            module,
            self.lib_base.as_deref(),
        )
        .map_err(|e| {
            KoronuError::Library {
                module: module.to_string(),
                message: match e {
                    KoronuError::Runtime(m) => m,
                    other => other.to_string(),
                },
            }
        })?;
        let toks = crate::lexer::tokenize(&src.content);
        if !toks.errors.is_empty() {
            let msg = toks
                .errors
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            return Err(KoronuError::Library {
                module: module.to_string(),
                message: format!("syntax error: {}", msg),
            });
        }
        let parsed = crate::parser::parse(toks.tokens);
        if !parsed.errors.is_empty() {
            let msg = parsed
                .errors
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            return Err(KoronuError::Library {
                module: module.to_string(),
                message: format!("parse error: {}", msg),
            });
        }
        let program = parsed.program.ok_or_else(|| KoronuError::Library {
            module: module.to_string(),
            message: "no program produced".to_string(),
        })?;
        for node in program.nodes {
            match node {
                Node::FuncDecl { keyword, params, body, .. } => {
                    let fq_kw = format!("{}.{}", module, keyword);
                    self.funcs.insert(fq_kw, (params.clone(), body.clone()));
                }
                Node::NativeDecl { keyword, params, .. } => {
                    let fq = format!("{}.{}", module, keyword);
                    if !self.natives.contains_key(&fq) {
                        return Err(KoronuError::Library {
                            module: module.to_string(),
                            message: format!(
                                "native function '{}' not registered",
                                fq
                            ),
                        });
                    }
                    let _ = params;
                }
                Node::VarDecl { keyword, name, value, .. } => {
                    let mut ctx = EvalContext {
                        env: &mut self.env,
                        funcs: &self.funcs,
                        natives: &self.natives,
                        runtime: &mut self.runtime,
                        call_depth: 0,
                    };
                    let v = ctx.eval(&value)?;
                    drop(ctx);
                    let fq_kw = format!("{}.{}", module, keyword);
                    let fq_name = format!("{}.{}", module, name);
                    self.env.define(fq_kw, name.clone(), v.clone());
                    if fq_name != format!("{}.{}", module, keyword) {
                        self.env.define(fq_name, name, v);
                    }
                }
                Node::Import { .. } => {}
                _ => {}
            }
        }
        Ok(())
    }

    fn run_block_flow(&mut self, nodes: Vec<Node>) -> Result<BlockResult, KoronuError> {
        for n in nodes {
            match self.execute(n)? {
                BlockResult::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(BlockResult::Normal)
    }
}

enum BlockResult {
    Normal,
    Break,
    Continue,
}

fn as_integer(v: &crate::value::Value) -> Option<i64> {
    match v {
        crate::value::Value::Integer(i) => Some(*i),
        _ => None,
    }
}
