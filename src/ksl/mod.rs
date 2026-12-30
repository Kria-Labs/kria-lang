pub mod math;
pub mod string;
pub mod time;

use crate::vm::Value;

pub const KSL_PREFIX: &str = "ksl/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum KslModule {
    Time = 0,
    Math = 1,
    String = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KslMemberKind {
    Property {
        op: u16,
    },
    Function {
        op: u16,
        arity: usize,
        binds_ident_arg: bool,
    },
}

pub fn is_ksl_path(path: &str) -> bool {
    path.starts_with(KSL_PREFIX)
}

pub fn from_import_path(path: &str) -> Result<KslModule, String> {
    match path {
        "ksl/time" => Ok(KslModule::Time),
        "ksl/math" => Ok(KslModule::Math),
        "ksl/string" => Ok(KslModule::String),
        _ => Err(format!("Unknown Kria Standard Library module '{}'", path)),
    }
}

pub fn from_id(id: u16) -> Option<KslModule> {
    match id {
        0 => Some(KslModule::Time),
        1 => Some(KslModule::Math),
        2 => Some(KslModule::String),
        _ => None,
    }
}

pub fn resolve_member(module: KslModule, member: &str) -> Result<KslMemberKind, String> {
    match module {
        KslModule::Time => time::resolve_member(member),
        KslModule::Math => math::resolve_member(member),
        KslModule::String => string::resolve_member(member),
    }
}

pub fn execute_call(module_id: u16, op_id: u16, args: &[Value]) -> Result<Value, String> {
    let module = from_id(module_id)
        .ok_or_else(|| format!("Unknown KSL module id {}", module_id))?;
    match module {
        KslModule::Time => time::execute(op_id, args),
        KslModule::Math => math::execute(op_id, args),
        KslModule::String => string::execute(op_id, args),
    }
}
