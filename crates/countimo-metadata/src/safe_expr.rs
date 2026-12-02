use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExprKind {
    Visibility,
    Mandatory,
    ReadOnly,
}

pub struct EvalContext<'a> {
    pub doc: &'a Map<String, Value>,
    pub parent: Option<&'a Map<String, Value>>,
    pub parent_doctype: Option<&'a str>,
    pub is_local: bool,
    pub docstatus: i16,
    pub current_user: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ValueRef {
    Doc { field: String },
    Parent { field: String },
    IsLocal,
    Docstatus,
    ParentDoctype,
    SessionUser,
    Len { target: Box<ValueRef> },
    IntCoerce { target: Box<ValueRef> },
    FloatCoerce { target: Box<ValueRef> },
    Lit { value: Value },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum SafeExpr {
    And {
        args: Vec<SafeExpr>,
    },
    Or {
        args: Vec<SafeExpr>,
    },
    Not {
        arg: Box<SafeExpr>,
    },
    Truthy {
        target: ValueRef,
    },
    Eq {
        left: ValueRef,
        right: ValueRef,
    },
    Ne {
        left: ValueRef,
        right: ValueRef,
    },
    Gt {
        left: ValueRef,
        right: ValueRef,
    },
    Lt {
        left: ValueRef,
        right: ValueRef,
    },
    Gte {
        left: ValueRef,
        right: ValueRef,
    },
    Lte {
        left: ValueRef,
        right: ValueRef,
    },
    In {
        needle: ValueRef,
        haystack: Vec<Value>,
    },
    NotIn {
        needle: ValueRef,
        haystack: Vec<Value>,
    },
    EveryNotTruthy {
        table: String,
        field: String,
    },
    UnsupportedHook {
        reason: String,
    },
}

impl ValueRef {
    fn resolve(&self, ctx: &EvalContext<'_>) -> Value {
        match self {
            Self::Doc { field } => ctx.doc.get(field).cloned().unwrap_or(Value::Null),
            Self::Parent { field } => ctx
                .parent
                .and_then(|p| p.get(field))
                .cloned()
                .unwrap_or(Value::Null),
            Self::IsLocal => Value::Bool(ctx.is_local),
            Self::Docstatus => json!(ctx.docstatus),
            Self::ParentDoctype => ctx
                .parent_doctype
                .map(|s| Value::String(s.to_owned()))
                .unwrap_or(Value::Null),
            Self::SessionUser => ctx
                .current_user
                .map(|s| Value::String(s.to_owned()))
                .unwrap_or(Value::Null),
            Self::Len { target } => {
                let len = match target.resolve(ctx) {
                    Value::Array(items) => items.len(),
                    Value::String(text) => text.chars().count(),
                    Value::Object(map) => map.len(),
                    _ => 0,
                };
                json!(len)
            }
            Self::IntCoerce { target } => json!(to_f64(&target.resolve(ctx)).trunc() as i64),
            Self::FloatCoerce { target } => json!(to_f64(&target.resolve(ctx))),
            Self::Lit { value } => value.clone(),
        }
    }
}

fn is_truthy(val: &Value) -> bool {
    match val {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(arr) => !arr.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

fn to_f64(val: &Value) -> f64 {
    match val {
        Value::Null => 0.0,
        Value::Bool(true) => 1.0,
        Value::Bool(false) => 0.0,
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => s.trim().parse::<f64>().unwrap_or(0.0),
        Value::Array(_) | Value::Object(_) => 0.0,
    }
}

fn as_numeric_opt(val: &Value) -> Option<f64> {
    match val {
        Value::Number(n) => n.as_f64(),
        Value::Bool(true) => Some(1.0),
        Value::Bool(false) => Some(0.0),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn loose_eq(a: &Value, b: &Value) -> bool {
    if a == b {
        return true;
    }
    match (a, b) {
        (Value::Null, Value::String(s)) | (Value::String(s), Value::Null) => s.is_empty(),
        (Value::Bool(_), _)
        | (_, Value::Bool(_))
        | (Value::Number(_), _)
        | (_, Value::Number(_)) => {
            if let (Some(na), Some(nb)) = (as_numeric_opt(a), as_numeric_opt(b)) {
                (na - nb).abs() < f64::EPSILON
            } else {
                false
            }
        }
        _ => false,
    }
}

impl SafeExpr {
    pub fn evaluate(&self, kind: ExprKind, ctx: &EvalContext<'_>) -> bool {
        match self {
            Self::And { args } => args.iter().all(|arg| arg.evaluate(kind, ctx)),
            Self::Or { args } => args.iter().any(|arg| arg.evaluate(kind, ctx)),
            Self::Not { arg } => !arg.evaluate(kind, ctx),
            Self::Truthy { target } => is_truthy(&target.resolve(ctx)),
            Self::Eq { left, right } => loose_eq(&left.resolve(ctx), &right.resolve(ctx)),
            Self::Ne { left, right } => !loose_eq(&left.resolve(ctx), &right.resolve(ctx)),
            Self::Gt { left, right } => to_f64(&left.resolve(ctx)) > to_f64(&right.resolve(ctx)),
            Self::Lt { left, right } => to_f64(&left.resolve(ctx)) < to_f64(&right.resolve(ctx)),
            Self::Gte { left, right } => to_f64(&left.resolve(ctx)) >= to_f64(&right.resolve(ctx)),
            Self::Lte { left, right } => to_f64(&left.resolve(ctx)) <= to_f64(&right.resolve(ctx)),
            Self::In { needle, haystack } => {
                let val = needle.resolve(ctx);
                haystack.iter().any(|item| loose_eq(&val, item))
            }
            Self::NotIn { needle, haystack } => {
                let val = needle.resolve(ctx);
                !haystack.iter().any(|item| loose_eq(&val, item))
            }
            Self::EveryNotTruthy { table, field } => {
                let Some(Value::Array(rows)) = ctx.doc.get(table) else {
                    return true;
                };
                rows.iter().all(|row| {
                    let Some(obj) = row.as_object() else {
                        return true;
                    };
                    !obj.get(field).is_some_and(is_truthy)
                })
            }
            Self::UnsupportedHook { .. } => matches!(kind, ExprKind::Visibility),
        }
    }
}
