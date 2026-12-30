use std::rc::Rc;

use super::KslMemberKind;
use crate::vm::{ArrayData, ArrayElements, StringValue, Value};

pub mod op {
    pub const TRIM: u16 = 0;
    pub const TRIM_START: u16 = 1;
    pub const TRIM_END: u16 = 2;
    pub const LOWER: u16 = 3;
    pub const UPPER: u16 = 4;
    pub const IS_EMPTY: u16 = 5;
    pub const LINES: u16 = 6;
    pub const CHARS: u16 = 7;

    pub const SPLIT: u16 = 8;
    pub const JOIN: u16 = 9;
    pub const REPEAT: u16 = 10;
    pub const CONTAINS: u16 = 11;
    pub const STARTS_WITH: u16 = 12;
    pub const ENDS_WITH: u16 = 13;
    pub const INDEX_OF: u16 = 14;
    pub const LAST_INDEX_OF: u16 = 15;
    pub const COUNT: u16 = 16;

    pub const SLICE: u16 = 17;
    pub const REPLACE: u16 = 18;
    pub const REPLACE_FIRST: u16 = 19;
}

const fn fn_kind(op: u16, arity: usize) -> KslMemberKind {
    KslMemberKind::Function {
        op,
        arity,
        binds_ident_arg: false,
    }
}

pub fn resolve_member(member: &str) -> Result<KslMemberKind, String> {
    let kind = match member {
        "trim" => fn_kind(op::TRIM, 1),
        "trim_start" => fn_kind(op::TRIM_START, 1),
        "trim_end" => fn_kind(op::TRIM_END, 1),
        "lower" => fn_kind(op::LOWER, 1),
        "upper" => fn_kind(op::UPPER, 1),
        "is_empty" => fn_kind(op::IS_EMPTY, 1),
        "lines" => fn_kind(op::LINES, 1),
        "chars" => fn_kind(op::CHARS, 1),

        "split" => fn_kind(op::SPLIT, 2),
        "join" => fn_kind(op::JOIN, 2),
        "repeat" => fn_kind(op::REPEAT, 2),
        "contains" => fn_kind(op::CONTAINS, 2),
        "starts_with" => fn_kind(op::STARTS_WITH, 2),
        "ends_with" => fn_kind(op::ENDS_WITH, 2),
        "index_of" => fn_kind(op::INDEX_OF, 2),
        "last_index_of" => fn_kind(op::LAST_INDEX_OF, 2),
        "count" => fn_kind(op::COUNT, 2),

        "slice" => fn_kind(op::SLICE, 3),
        "replace" => fn_kind(op::REPLACE, 3),
        "replace_first" => fn_kind(op::REPLACE_FIRST, 3),

        _ => return Err(format!("Unknown member '{}' in ksl/string", member)),
    };
    Ok(kind)
}

fn expect_1<'a>(args: &'a [Value], fn_name: &str) -> Result<&'a Value, String> {
    if args.len() != 1 {
        return Err(format!(
            "string.{}() expects 1 argument, got {}",
            fn_name,
            args.len()
        ));
    }
    Ok(&args[0])
}

fn expect_2<'a>(args: &'a [Value], fn_name: &str) -> Result<(&'a Value, &'a Value), String> {
    if args.len() != 2 {
        return Err(format!(
            "string.{}() expects 2 arguments, got {}",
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
            "string.{}() expects 3 arguments, got {}",
            fn_name,
            args.len()
        ));
    }
    Ok((&args[0], &args[1], &args[2]))
}

fn as_str<'a>(value: &'a Value, fn_name: &str, param: &str) -> Result<&'a str, String> {
    match value {
        Value::String(s) => Ok(s.as_str()),
        _ => Err(format!(
            "string.{}() expects '{}' to be a string",
            fn_name, param
        )),
    }
}

fn as_int(value: &Value, fn_name: &str, param: &str) -> Result<i64, String> {
    match value {
        Value::Number(n) => Ok(*n),
        _ => Err(format!(
            "string.{}() expects '{}' to be an integer",
            fn_name, param
        )),
    }
}

fn make_string(s: String) -> Value {
    Value::String(StringValue::from(s))
}

fn make_string_array(items: Vec<Value>) -> Value {
    Value::Array(Rc::new(ArrayData::new_mutable_keys(items)))
}

fn chars_to_array(s: &str) -> Value {
    let items: Vec<Value> = s.chars().map(|c| make_string(c.to_string())).collect();
    make_string_array(items)
}

pub fn execute(op_id: u16, args: &[Value]) -> Result<Value, String> {
    match op_id {
        op::TRIM => {
            let s = as_str(expect_1(args, "trim")?, "trim", "str")?;
            Ok(make_string(s.trim().to_string()))
        }
        op::TRIM_START => {
            let s = as_str(expect_1(args, "trim_start")?, "trim_start", "str")?;
            Ok(make_string(s.trim_start().to_string()))
        }
        op::TRIM_END => {
            let s = as_str(expect_1(args, "trim_end")?, "trim_end", "str")?;
            Ok(make_string(s.trim_end().to_string()))
        }
        op::LOWER => {
            let s = as_str(expect_1(args, "lower")?, "lower", "str")?;
            Ok(make_string(s.to_lowercase()))
        }
        op::UPPER => {
            let s = as_str(expect_1(args, "upper")?, "upper", "str")?;
            Ok(make_string(s.to_uppercase()))
        }
        op::IS_EMPTY => {
            let s = as_str(expect_1(args, "is_empty")?, "is_empty", "str")?;
            Ok(Value::Boolean(s.trim().is_empty()))
        }
        op::LINES => {
            let s = as_str(expect_1(args, "lines")?, "lines", "str")?;
            let items: Vec<Value> = s.lines().map(|l| make_string(l.to_string())).collect();
            Ok(make_string_array(items))
        }
        op::CHARS => {
            let s = as_str(expect_1(args, "chars")?, "chars", "str")?;
            Ok(chars_to_array(s))
        }

        op::SPLIT => {
            let (s_val, sep_val) = expect_2(args, "split")?;
            let s = as_str(s_val, "split", "str")?;
            let sep = as_str(sep_val, "split", "sep")?;
            if sep.is_empty() {
                Ok(chars_to_array(s))
            } else {
                let items: Vec<Value> = s.split(sep).map(|p| make_string(p.to_string())).collect();
                Ok(make_string_array(items))
            }
        }
        op::JOIN => {
            let (arr_val, sep_val) = expect_2(args, "join")?;
            let sep = as_str(sep_val, "join", "sep")?;
            let Value::Array(arr) = arr_val else {
                return Err("string.join() expects 'arr' to be an array".to_string());
            };
            let elems = arr.elements.borrow();
            let joined = match &*elems {
                ArrayElements::Ints(v) => v
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(sep),
                ArrayElements::Mutable(v) | ArrayElements::Immutable(v) => v
                    .iter()
                    .map(|item| item.to_string())
                    .collect::<Vec<_>>()
                    .join(sep),
            };
            Ok(make_string(joined))
        }
        op::REPEAT => {
            let (s_val, count_val) = expect_2(args, "repeat")?;
            let s = as_str(s_val, "repeat", "str")?;
            let count = as_int(count_val, "repeat", "count")?;
            if count < 0 {
                return Err("string.repeat() expects 'count' to be non-negative".to_string());
            }
            // Kria semantics: count=0 returns 1 copy, count=1 returns 2 copies, etc.
            let copies = (count as usize)
                .checked_add(1)
                .ok_or_else(|| "string.repeat() count overflow".to_string())?;
            Ok(make_string(s.repeat(copies)))
        }
        op::CONTAINS => {
            let (s_val, sub_val) = expect_2(args, "contains")?;
            let s = as_str(s_val, "contains", "str")?;
            let sub = as_str(sub_val, "contains", "sub")?;
            Ok(Value::Boolean(s.contains(sub)))
        }
        op::STARTS_WITH => {
            let (s_val, prefix_val) = expect_2(args, "starts_with")?;
            let s = as_str(s_val, "starts_with", "str")?;
            let prefix = as_str(prefix_val, "starts_with", "prefix")?;
            Ok(Value::Boolean(s.starts_with(prefix)))
        }
        op::ENDS_WITH => {
            let (s_val, suffix_val) = expect_2(args, "ends_with")?;
            let s = as_str(s_val, "ends_with", "str")?;
            let suffix = as_str(suffix_val, "ends_with", "suffix")?;
            Ok(Value::Boolean(s.ends_with(suffix)))
        }
        op::INDEX_OF => {
            let (s_val, sub_val) = expect_2(args, "index_of")?;
            let s = as_str(s_val, "index_of", "str")?;
            let sub = as_str(sub_val, "index_of", "sub")?;
            let idx = s
                .find(sub)
                .map(|byte_idx| s[..byte_idx].chars().count() as i64)
                .unwrap_or(-1);
            Ok(Value::Number(idx))
        }
        op::LAST_INDEX_OF => {
            let (s_val, sub_val) = expect_2(args, "last_index_of")?;
            let s = as_str(s_val, "last_index_of", "str")?;
            let sub = as_str(sub_val, "last_index_of", "sub")?;
            let idx = s
                .rfind(sub)
                .map(|byte_idx| s[..byte_idx].chars().count() as i64)
                .unwrap_or(-1);
            Ok(Value::Number(idx))
        }
        op::COUNT => {
            let (s_val, sub_val) = expect_2(args, "count")?;
            let s = as_str(s_val, "count", "str")?;
            let sub = as_str(sub_val, "count", "sub")?;
            let count = if sub.is_empty() {
                0
            } else {
                s.matches(sub).count() as i64
            };
            Ok(Value::Number(count))
        }

        op::SLICE => {
            let (s_val, start_val, end_val) = expect_3(args, "slice")?;
            let s = as_str(s_val, "slice", "str")?;
            let start = as_int(start_val, "slice", "start")?.max(0) as usize;
            let end = as_int(end_val, "slice", "end")?.max(0) as usize;
            if start >= end {
                return Ok(make_string(String::new()));
            }
            let sliced: String = s.chars().skip(start).take(end - start).collect();
            Ok(make_string(sliced))
        }
        op::REPLACE => {
            let (s_val, from_val, to_val) = expect_3(args, "replace")?;
            let s = as_str(s_val, "replace", "str")?;
            let from = as_str(from_val, "replace", "from")?;
            let to = as_str(to_val, "replace", "to")?;
            Ok(make_string(s.replace(from, to)))
        }
        op::REPLACE_FIRST => {
            let (s_val, from_val, to_val) = expect_3(args, "replace_first")?;
            let s = as_str(s_val, "replace_first", "str")?;
            let from = as_str(from_val, "replace_first", "from")?;
            let to = as_str(to_val, "replace_first", "to")?;
            Ok(make_string(s.replacen(from, to, 1)))
        }

        _ => Err(format!("Unknown ksl/string operation {}", op_id)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> Value {
        make_string(text.to_string())
    }

    fn as_str_vec(val: Value) -> Vec<String> {
        let Value::Array(arr) = val else {
            panic!("expected Array, got {:?}", val);
        };
        let elems = arr.elements.borrow();
        match &*elems {
            ArrayElements::Mutable(v) | ArrayElements::Immutable(v) => v
                .iter()
                .map(|x| match x {
                    Value::String(st) => st.as_str().to_string(),
                    other => panic!("expected String element, got {:?}", other),
                })
                .collect(),
            ArrayElements::Ints(_) => panic!("expected String array"),
        }
    }

    #[test]
    fn trim_case_and_empty_work() {
        assert_eq!(execute(op::TRIM, &[s("  hi \t\n\r")]).unwrap(), s("hi"));
        assert_eq!(execute(op::TRIM_START, &[s("  hi  ")]).unwrap(), s("hi  "));
        assert_eq!(execute(op::TRIM_END, &[s("  hi  ")]).unwrap(), s("  hi"));
        assert_eq!(execute(op::LOWER, &[s("KRIA")]).unwrap(), s("kria"));
        assert_eq!(execute(op::UPPER, &[s("kria")]).unwrap(), s("KRIA"));
        assert_eq!(execute(op::IS_EMPTY, &[s("")]).unwrap(), Value::Boolean(true));
        assert_eq!(
            execute(op::IS_EMPTY, &[s(" \t\n\r")]).unwrap(),
            Value::Boolean(true)
        );
        assert_eq!(
            execute(op::IS_EMPTY, &[s(" a ")]).unwrap(),
            Value::Boolean(false)
        );
    }

    #[test]
    fn lines_chars_split_join_and_repeat_work() {
        assert_eq!(
            as_str_vec(execute(op::LINES, &[s("a\nb\r\nc")]).unwrap()),
            vec!["a", "b", "c"]
        );
        assert_eq!(
            as_str_vec(execute(op::CHARS, &[s("çğ")]).unwrap()),
            vec!["ç", "ğ"]
        );
        assert_eq!(
            as_str_vec(execute(op::SPLIT, &[s("a,b,c"), s(",")]).unwrap()),
            vec!["a", "b", "c"]
        );
        assert_eq!(
            as_str_vec(execute(op::SPLIT, &[s("çğ"), s("")]).unwrap()),
            vec!["ç", "ğ"]
        );
        let str_arr = make_string_array(vec![s("a"), s("b"), s("c")]);
        assert_eq!(execute(op::JOIN, &[str_arr, s("-")]).unwrap(), s("a-b-c"));
        let int_arr = Value::Array(Rc::new(ArrayData::from_values(
            vec![Value::Number(1), Value::Number(2), Value::Number(3)],
            true,
        )));
        assert_eq!(execute(op::JOIN, &[int_arr, s(",")]).unwrap(), s("1,2,3"));

        // Specified repeat semantics: 0 -> 1 copy, 1 -> 2 copies, 2 -> 3 copies
        assert_eq!(
            execute(op::REPEAT, &[s("ab"), Value::Number(0)]).unwrap(),
            s("ab")
        );
        assert_eq!(
            execute(op::REPEAT, &[s("ab"), Value::Number(1)]).unwrap(),
            s("abab")
        );
        assert_eq!(
            execute(op::REPEAT, &[s("ab"), Value::Number(2)]).unwrap(),
            s("ababab")
        );
    }

    #[test]
    fn search_count_slice_and_replace_utf8_work() {
        let word = s("merhaba dünya dünya");
        assert_eq!(
            execute(op::CONTAINS, &[word.clone(), s("dünya")]).unwrap(),
            Value::Boolean(true)
        );
        assert_eq!(
            execute(op::STARTS_WITH, &[word.clone(), s("mer")]).unwrap(),
            Value::Boolean(true)
        );
        assert_eq!(
            execute(op::ENDS_WITH, &[word.clone(), s("dünya")]).unwrap(),
            Value::Boolean(true)
        );
        assert_eq!(
            execute(op::INDEX_OF, &[s("çğıöşü"), s("öş")]).unwrap(),
            Value::Number(3)
        );
        assert_eq!(
            execute(op::INDEX_OF, &[s("çğıöşü"), s("z")]).unwrap(),
            Value::Number(-1)
        );
        assert_eq!(
            execute(op::LAST_INDEX_OF, &[s("ağbğc"), s("ğ")]).unwrap(),
            Value::Number(3)
        );
        assert_eq!(
            execute(op::COUNT, &[s("ababa"), s("aba")]).unwrap(),
            Value::Number(1)
        );
        assert_eq!(
            execute(op::COUNT, &[s("aa-aa-aa"), s("aa")]).unwrap(),
            Value::Number(3)
        );
        assert_eq!(
            execute(op::COUNT, &[s("abc"), s("")]).unwrap(),
            Value::Number(0)
        );
        assert_eq!(
            execute(op::SLICE, &[s("çğıöşü"), Value::Number(1), Value::Number(4)]).unwrap(),
            s("ğıö")
        );
        assert_eq!(
            execute(op::SLICE, &[s("abc"), Value::Number(2), Value::Number(1)]).unwrap(),
            s("")
        );
        assert_eq!(
            execute(op::REPLACE, &[word.clone(), s("dünya"), s("kria")]).unwrap(),
            s("merhaba kria kria")
        );
        assert_eq!(
            execute(op::REPLACE_FIRST, &[word, s("dünya"), s("kria")]).unwrap(),
            s("merhaba kria dünya")
        );
    }

    #[test]
    fn type_and_value_errors_are_reported() {
        assert!(execute(op::TRIM, &[Value::Number(1)]).is_err());
        assert!(execute(op::REPEAT, &[s("a"), Value::Number(-1)]).is_err());
        assert!(execute(op::REPEAT, &[s("a"), Value::Float(1.0)]).is_err());
        assert!(execute(op::JOIN, &[s("not-arr"), s(",")]).is_err());
        assert!(execute(op::SLICE, &[s("abc"), Value::Float(0.0), Value::Number(1)]).is_err());
        assert!(resolve_member("unknown").is_err());
    }
}
