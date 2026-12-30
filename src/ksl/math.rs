use std::f64::consts;

use super::KslMemberKind;
use crate::vm::Value;

pub mod op {
    pub const PI: u16 = 0;
    pub const E: u16 = 1;
    pub const TAU: u16 = 2;

    pub const ABS: u16 = 3;
    pub const FLOOR: u16 = 4;
    pub const CEIL: u16 = 5;
    pub const ROUND: u16 = 6;
    pub const TRUNC: u16 = 7;
    pub const SIGN: u16 = 8;

    pub const SQRT: u16 = 9;
    pub const CBRT: u16 = 10;
    pub const EXP: u16 = 11;
    pub const LOG: u16 = 12;
    pub const LOG2: u16 = 13;
    pub const LOG10: u16 = 14;

    pub const SIN: u16 = 15;
    pub const COS: u16 = 16;
    pub const TAN: u16 = 17;
    pub const ASIN: u16 = 18;
    pub const ACOS: u16 = 19;
    pub const ATAN: u16 = 20;

    pub const SINH: u16 = 21;
    pub const COSH: u16 = 22;
    pub const TANH: u16 = 23;

    pub const POW: u16 = 24;
    pub const MIN: u16 = 25;
    pub const MAX: u16 = 26;
    pub const ATAN2: u16 = 27;
    pub const HYPOT: u16 = 28;

    pub const CLAMP: u16 = 29;
    pub const LERP: u16 = 30;
}

pub fn resolve_member(member: &str) -> Result<KslMemberKind, String> {
    let kind = match member {
        "PI" => KslMemberKind::Property { op: op::PI },
        "E" => KslMemberKind::Property { op: op::E },
        "TAU" => KslMemberKind::Property { op: op::TAU },

        "abs" => fn_kind(op::ABS, 1),
        "floor" => fn_kind(op::FLOOR, 1),
        "ceil" => fn_kind(op::CEIL, 1),
        "round" => fn_kind(op::ROUND, 1),
        "trunc" => fn_kind(op::TRUNC, 1),
        "sign" => fn_kind(op::SIGN, 1),

        "sqrt" => fn_kind(op::SQRT, 1),
        "cbrt" => fn_kind(op::CBRT, 1),
        "exp" => fn_kind(op::EXP, 1),
        "log" => fn_kind(op::LOG, 1),
        "log2" => fn_kind(op::LOG2, 1),
        "log10" => fn_kind(op::LOG10, 1),

        "sin" => fn_kind(op::SIN, 1),
        "cos" => fn_kind(op::COS, 1),
        "tan" => fn_kind(op::TAN, 1),
        "asin" => fn_kind(op::ASIN, 1),
        "acos" => fn_kind(op::ACOS, 1),
        "atan" => fn_kind(op::ATAN, 1),

        "sinh" => fn_kind(op::SINH, 1),
        "cosh" => fn_kind(op::COSH, 1),
        "tanh" => fn_kind(op::TANH, 1),

        "pow" => fn_kind(op::POW, 2),
        "min" => fn_kind(op::MIN, 2),
        "max" => fn_kind(op::MAX, 2),
        "atan2" => fn_kind(op::ATAN2, 2),
        "hypot" => fn_kind(op::HYPOT, 2),

        "clamp" => fn_kind(op::CLAMP, 3),
        "lerp" => fn_kind(op::LERP, 3),

        _ => return Err(format!("Unknown member '{}' in ksl/math", member)),
    };
    Ok(kind)
}

const fn fn_kind(op: u16, arity: usize) -> KslMemberKind {
    KslMemberKind::Function {
        op,
        arity,
        binds_ident_arg: false,
    }
}

fn as_f64(value: &Value, fn_name: &str) -> Result<f64, String> {
    match value {
        Value::Number(n) => Ok(*n as f64),
        Value::Float(f) => Ok(*f),
        _ => Err(format!("math.{}() expects a numeric argument", fn_name)),
    }
}

fn expect_1<'a>(args: &'a [Value], fn_name: &str) -> Result<&'a Value, String> {
    if args.len() != 1 {
        return Err(format!(
            "math.{}() expects 1 argument, got {}",
            fn_name,
            args.len()
        ));
    }
    Ok(&args[0])
}

fn expect_2<'a>(args: &'a [Value], fn_name: &str) -> Result<(&'a Value, &'a Value), String> {
    if args.len() != 2 {
        return Err(format!(
            "math.{}() expects 2 arguments, got {}",
            fn_name,
            args.len()
        ));
    }
    Ok((&args[0], &args[1]))
}

fn expect_3<'a>(
    args: &'a [Value],
    fn_name: &str,
) -> Result<(&'a Value, &'a Value, &'a Value), String> {
    if args.len() != 3 {
        return Err(format!(
            "math.{}() expects 3 arguments, got {}",
            fn_name,
            args.len()
        ));
    }
    Ok((&args[0], &args[1], &args[2]))
}

pub fn execute(op_id: u16, args: &[Value]) -> Result<Value, String> {
    match op_id {
        op::PI => Ok(Value::Float(consts::PI)),
        op::E => Ok(Value::Float(consts::E)),
        op::TAU => Ok(Value::Float(consts::TAU)),

        op::ABS => match expect_1(args, "abs")? {
            Value::Number(n) => Ok(Value::Number(n.wrapping_abs())),
            Value::Float(f) => Ok(Value::Float(f.abs())),
            _ => Err("math.abs() expects a numeric argument".to_string()),
        },
        op::FLOOR => match expect_1(args, "floor")? {
            Value::Number(n) => Ok(Value::Number(*n)),
            Value::Float(f) => Ok(Value::Float(f.floor())),
            _ => Err("math.floor() expects a numeric argument".to_string()),
        },
        op::CEIL => match expect_1(args, "ceil")? {
            Value::Number(n) => Ok(Value::Number(*n)),
            Value::Float(f) => Ok(Value::Float(f.ceil())),
            _ => Err("math.ceil() expects a numeric argument".to_string()),
        },
        op::ROUND => match expect_1(args, "round")? {
            Value::Number(n) => Ok(Value::Number(*n)),
            Value::Float(f) => Ok(Value::Float(f.round())),
            _ => Err("math.round() expects a numeric argument".to_string()),
        },
        op::TRUNC => match expect_1(args, "trunc")? {
            Value::Number(n) => Ok(Value::Number(*n)),
            Value::Float(f) => Ok(Value::Float(f.trunc())),
            _ => Err("math.trunc() expects a numeric argument".to_string()),
        },
        op::SIGN => {
            let x = as_f64(expect_1(args, "sign")?, "sign")?;
            if x.is_nan() {
                return Err("math.sign() does not accept NaN".to_string());
            }
            let s = if x > 0.0 {
                1
            } else if x < 0.0 {
                -1
            } else {
                0
            };
            Ok(Value::Number(s))
        }

        op::SQRT => {
            let x = as_f64(expect_1(args, "sqrt")?, "sqrt")?;
            if x < 0.0 {
                return Err("math.sqrt() domain error: argument must be non-negative".to_string());
            }
            Ok(Value::Float(x.sqrt()))
        }
        op::CBRT => Ok(Value::Float(as_f64(expect_1(args, "cbrt")?, "cbrt")?.cbrt())),
        op::EXP => Ok(Value::Float(as_f64(expect_1(args, "exp")?, "exp")?.exp())),
        op::LOG => {
            let x = as_f64(expect_1(args, "log")?, "log")?;
            if x <= 0.0 {
                return Err("math.log() domain error: argument must be positive".to_string());
            }
            Ok(Value::Float(x.ln()))
        }
        op::LOG2 => {
            let x = as_f64(expect_1(args, "log2")?, "log2")?;
            if x <= 0.0 {
                return Err("math.log2() domain error: argument must be positive".to_string());
            }
            Ok(Value::Float(x.log2()))
        }
        op::LOG10 => {
            let x = as_f64(expect_1(args, "log10")?, "log10")?;
            if x <= 0.0 {
                return Err("math.log10() domain error: argument must be positive".to_string());
            }
            Ok(Value::Float(x.log10()))
        }

        op::SIN => Ok(Value::Float(as_f64(expect_1(args, "sin")?, "sin")?.sin())),
        op::COS => Ok(Value::Float(as_f64(expect_1(args, "cos")?, "cos")?.cos())),
        op::TAN => Ok(Value::Float(as_f64(expect_1(args, "tan")?, "tan")?.tan())),
        op::ASIN => {
            let x = as_f64(expect_1(args, "asin")?, "asin")?;
            if !(-1.0..=1.0).contains(&x) {
                return Err("math.asin() domain error: argument must be in [-1, 1]".to_string());
            }
            Ok(Value::Float(x.asin()))
        }
        op::ACOS => {
            let x = as_f64(expect_1(args, "acos")?, "acos")?;
            if !(-1.0..=1.0).contains(&x) {
                return Err("math.acos() domain error: argument must be in [-1, 1]".to_string());
            }
            Ok(Value::Float(x.acos()))
        }
        op::ATAN => Ok(Value::Float(as_f64(expect_1(args, "atan")?, "atan")?.atan())),

        op::SINH => Ok(Value::Float(as_f64(expect_1(args, "sinh")?, "sinh")?.sinh())),
        op::COSH => Ok(Value::Float(as_f64(expect_1(args, "cosh")?, "cosh")?.cosh())),
        op::TANH => Ok(Value::Float(as_f64(expect_1(args, "tanh")?, "tanh")?.tanh())),

        op::POW => {
            let (base, exp) = expect_2(args, "pow")?;
            Ok(Value::Float(as_f64(base, "pow")?.powf(as_f64(exp, "pow")?)))
        }
        op::MIN => {
            let (a, b) = expect_2(args, "min")?;
            match (a, b) {
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number((*x).min(*y))),
                _ => Ok(Value::Float(as_f64(a, "min")?.min(as_f64(b, "min")?))),
            }
        }
        op::MAX => {
            let (a, b) = expect_2(args, "max")?;
            match (a, b) {
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number((*x).max(*y))),
                _ => Ok(Value::Float(as_f64(a, "max")?.max(as_f64(b, "max")?))),
            }
        }
        op::ATAN2 => {
            let (y, x) = expect_2(args, "atan2")?;
            Ok(Value::Float(as_f64(y, "atan2")?.atan2(as_f64(x, "atan2")?)))
        }
        op::HYPOT => {
            let (x, y) = expect_2(args, "hypot")?;
            Ok(Value::Float(as_f64(x, "hypot")?.hypot(as_f64(y, "hypot")?)))
        }

        op::CLAMP => {
            let (x, min_v, max_v) = expect_3(args, "clamp")?;
            match (x, min_v, max_v) {
                (Value::Number(val), Value::Number(lo), Value::Number(hi)) => {
                    if lo > hi {
                        return Err(
                            "math.clamp() error: min must be less than or equal to max".to_string(),
                        );
                    }
                    Ok(Value::Number((*val).clamp(*lo, *hi)))
                }
                _ => {
                    let val = as_f64(x, "clamp")?;
                    let lo = as_f64(min_v, "clamp")?;
                    let hi = as_f64(max_v, "clamp")?;
                    if lo > hi {
                        return Err(
                            "math.clamp() error: min must be less than or equal to max".to_string(),
                        );
                    }
                    Ok(Value::Float(val.clamp(lo, hi)))
                }
            }
        }
        op::LERP => {
            let (a, b, t) = expect_3(args, "lerp")?;
            let a = as_f64(a, "lerp")?;
            let b = as_f64(b, "lerp")?;
            let t = as_f64(t, "lerp")?;
            Ok(Value::Float(a + (b - a) * t))
        }

        _ => Err(format!("Unknown ksl/math operation {}", op_id)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_float_close(val: Value, expected: f64) {
        match val {
            Value::Float(actual) => {
                assert!(
                    (actual - expected).abs() < 1e-9,
                    "expected ~{}, got {}",
                    expected,
                    actual
                );
            }
            other => panic!("expected Float({}), got {:?}", expected, other),
        }
    }

    #[test]
    fn constants_return_expected_values() {
        assert_float_close(execute(op::PI, &[]).unwrap(), consts::PI);
        assert_float_close(execute(op::E, &[]).unwrap(), consts::E);
        assert_float_close(execute(op::TAU, &[]).unwrap(), consts::TAU);
    }

    #[test]
    fn basic_and_rounding_functions_work() {
        assert_eq!(
            execute(op::ABS, &[Value::Number(-7)]).unwrap(),
            Value::Number(7)
        );
        assert_float_close(execute(op::ABS, &[Value::Float(-2.5)]).unwrap(), 2.5);
        assert_eq!(
            execute(op::FLOOR, &[Value::Number(4)]).unwrap(),
            Value::Number(4)
        );
        assert_float_close(execute(op::FLOOR, &[Value::Float(3.9)]).unwrap(), 3.0);
        assert_float_close(execute(op::CEIL, &[Value::Float(3.1)]).unwrap(), 4.0);
        assert_float_close(execute(op::ROUND, &[Value::Float(3.6)]).unwrap(), 4.0);
        assert_float_close(execute(op::TRUNC, &[Value::Float(-3.9)]).unwrap(), -3.0);
        assert_eq!(
            execute(op::SIGN, &[Value::Number(-42)]).unwrap(),
            Value::Number(-1)
        );
        assert_eq!(
            execute(op::SIGN, &[Value::Float(-0.0)]).unwrap(),
            Value::Number(0)
        );
        assert_eq!(
            execute(op::SIGN, &[Value::Float(0.25)]).unwrap(),
            Value::Number(1)
        );
    }

    #[test]
    fn exp_log_trig_and_hyperbolic_functions_work() {
        assert_float_close(execute(op::SQRT, &[Value::Number(9)]).unwrap(), 3.0);
        assert_float_close(execute(op::CBRT, &[Value::Number(27)]).unwrap(), 3.0);
        assert_float_close(execute(op::EXP, &[Value::Number(0)]).unwrap(), 1.0);
        assert_float_close(execute(op::LOG, &[Value::Float(consts::E)]).unwrap(), 1.0);
        assert_float_close(execute(op::LOG2, &[Value::Number(8)]).unwrap(), 3.0);
        assert_float_close(execute(op::LOG10, &[Value::Number(1000)]).unwrap(), 3.0);

        assert_float_close(execute(op::SIN, &[Value::Number(0)]).unwrap(), 0.0);
        assert_float_close(execute(op::COS, &[Value::Number(0)]).unwrap(), 1.0);
        assert_float_close(execute(op::TAN, &[Value::Number(0)]).unwrap(), 0.0);
        assert_float_close(
            execute(op::ASIN, &[Value::Number(1)]).unwrap(),
            consts::FRAC_PI_2,
        );
        assert_float_close(execute(op::ACOS, &[Value::Number(1)]).unwrap(), 0.0);
        assert_float_close(
            execute(op::ATAN, &[Value::Number(1)]).unwrap(),
            consts::FRAC_PI_4,
        );

        assert_float_close(execute(op::SINH, &[Value::Number(0)]).unwrap(), 0.0);
        assert_float_close(execute(op::COSH, &[Value::Number(0)]).unwrap(), 1.0);
        assert_float_close(execute(op::TANH, &[Value::Number(0)]).unwrap(), 0.0);
    }

    #[test]
    fn multi_arg_functions_work() {
        assert_float_close(
            execute(op::POW, &[Value::Number(2), Value::Number(10)]).unwrap(),
            1024.0,
        );
        assert_eq!(
            execute(op::MIN, &[Value::Number(3), Value::Number(7)]).unwrap(),
            Value::Number(3)
        );
        assert_float_close(
            execute(op::MIN, &[Value::Number(3), Value::Float(2.5)]).unwrap(),
            2.5,
        );
        assert_eq!(
            execute(op::MAX, &[Value::Number(3), Value::Number(7)]).unwrap(),
            Value::Number(7)
        );
        assert_float_close(
            execute(op::ATAN2, &[Value::Number(1), Value::Number(1)]).unwrap(),
            consts::FRAC_PI_4,
        );
        assert_float_close(
            execute(op::HYPOT, &[Value::Number(3), Value::Number(4)]).unwrap(),
            5.0,
        );
        assert_eq!(
            execute(
                op::CLAMP,
                &[Value::Number(15), Value::Number(0), Value::Number(10)]
            )
            .unwrap(),
            Value::Number(10)
        );
        assert_float_close(
            execute(
                op::CLAMP,
                &[Value::Float(-1.5), Value::Number(0), Value::Number(10)],
            )
            .unwrap(),
            0.0,
        );
        assert_float_close(
            execute(
                op::LERP,
                &[Value::Number(10), Value::Number(20), Value::Float(0.25)],
            )
            .unwrap(),
            12.5,
        );
    }

    #[test]
    fn domain_and_type_errors_are_reported() {
        assert!(execute(op::SQRT, &[Value::Number(-1)]).is_err());
        assert!(execute(op::LOG, &[Value::Number(0)]).is_err());
        assert!(execute(op::LOG2, &[Value::Number(-2)]).is_err());
        assert!(execute(op::LOG10, &[Value::Number(0)]).is_err());
        assert!(execute(op::ASIN, &[Value::Float(1.5)]).is_err());
        assert!(execute(op::ACOS, &[Value::Float(-1.1)]).is_err());
        assert!(execute(
            op::CLAMP,
            &[Value::Number(5), Value::Number(10), Value::Number(0)]
        )
        .is_err());
        assert!(execute(op::SIGN, &[Value::Float(f64::NAN)]).is_err());
        assert!(execute(op::ABS, &[Value::Null]).is_err());
        assert!(resolve_member("unknown").is_err());
    }
}
