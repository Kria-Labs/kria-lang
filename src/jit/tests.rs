use super::*;
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::register::ModuleLowerer;

fn compile_to_ssa(source: &str) -> crate::register::SsaModule {
    let tokens = Lexer::new(source).tokenize();
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse().unwrap();
    let mut lowerer = ModuleLowerer::new();
    lowerer.lower_module(&stmts).unwrap()
}

#[test]
fn test_jit_arithmetic_and_print() {
    let ssa = compile_to_ssa("set x = 10\nset y = 20\nset z = x + y\nprint(z)\n");
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_float_fast_paths() {
    let ssa = compile_to_ssa(
        "set left = 1.5\nset right = 2.25\nprint(left + right)\nprint(left < right)\nprint(left / right)\n",
    );
    let jit = LlvmJit::new();
    let ir = jit.compile_to_llvm_ir(&ssa);
    assert!(ir.contains("fadd double"));
    assert!(ir.contains("fcmp olt double"));
    jit.compile(&ssa).unwrap().run().unwrap();
}

#[test]
fn test_jit_compiled_artifact_cache_hit() {
    let ssa = compile_to_ssa("set value = 42\nprint(value)\n");
    let jit = LlvmJit::new();
    jit.compile(&ssa).unwrap().run().unwrap();
    jit.compile(&ssa).unwrap().run().unwrap();
}

#[test]
fn test_jit_loads_and_runs_platform_library() {
    let ssa = compile_to_ssa("set value = 42\n");
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_function_constants_use_the_shared_constant_pool_offset() {
    let ssa = compile_to_ssa(
        r#"
print("entry string")
fn greet() {
    print("function string")
}
greet()
"#,
    );
    let ir = LlvmJit::new().compile_to_llvm_ir(&ssa);
    let function_ir = ir
        .split("define %Value @kria_func_direct_0")
        .nth(1)
        .unwrap()
        .split("define %Value @kria_func_0")
        .next()
        .unwrap();
    assert!(function_ir.lines().any(|line| {
        line.contains("getelementptr %Value, %Value* %c_ptr_") && line.ends_with("i32 1")
    }));
    assert_eq!(ssa.constants.len(), 1);
    assert_eq!(ssa.functions[0].constants.len(), 1);
}

#[test]
fn test_jit_repeated_for_in_bindings_allocate_every_local_slot() {
    let ssa = compile_to_ssa(
        r#"
set values = [1, 2]
for item in values {
    print(item)
}
for item in values {
    print(item)
}
"#,
    );
    let mut jit = LlvmJit::new();
    jit.compile(&ssa).unwrap();
}

#[test]
fn test_jit_while_loop_accumulator() {
    let ssa = compile_to_ssa(
        r#"
set sum = 0
set i = 0
while (i < 100) {
    set sum = sum + i
    set i = i + 1
}
print(sum)
"#,
    );
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_conditionals() {
    let ssa = compile_to_ssa(
        r#"
set a = 5
set b = 10
if (a > b) {
    print("greater")
} elseif (a == b) {
    print("equal")
} else {
    print("less")
}
"#,
    );
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_function_calls() {
    let ssa = compile_to_ssa(
        r#"
fn add(a, b) {
    return a + b
}
set res = add(15, 27)
print(res)
"#,
    );
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_arrays() {
    let ssa = compile_to_ssa(
        r#"
set arr = [1, 2, 3]
push(arr, 4)
print(arr.length)
print(arr[0])
print(arr[3])
"#,
    );
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_objects() {
    let ssa = compile_to_ssa(
        r#"
set obj = { name: "kria", ver: 1 }
print(obj.name)
print(obj.ver)
obj.ver = 2
print(obj.ver)
"#,
    );
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_closure() {
    let ssa = compile_to_ssa(
        r#"
set factor = 5
set mult = fn(x) {
    return x * factor
}
print(mult(6))
"#,
    );
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

#[test]
fn test_jit_repeated_closure_calls() {
    let ssa = compile_to_ssa(
        r#"
set factor = 3
set multiply = fn(x) {
    return x * factor
}
set sum = 0
set i = 0
while (i < 100000) {
    set sum = sum + multiply(i)
    set i = i + 1
}
print(sum)
"#,
    );
    LlvmJit::new().execute(&ssa).unwrap();
}

#[test]
fn test_jit_runs_test_krx() {
    let path = std::path::Path::new("test.krx");
    let ssa = crate::project::compile_register_entry_file(path).unwrap();
    let mut jit = LlvmJit::new();
    jit.execute(&ssa).unwrap();
}

fn run_jit_globals(source: &str) -> (Result<(), String>, impl Fn(&str) -> crate::vm::Value) {
    let ssa = compile_to_ssa(source);
    let compiled = LlvmJit::new().compile(&ssa).unwrap();
    let (result, globals) = compiled.run_collect_globals();
    let slots = ssa.globals.clone();
    let lookup = move |name: &str| {
        slots
            .get(name)
            .and_then(|slot| globals.get(*slot as usize).cloned())
            .unwrap_or(crate::vm::Value::Null)
    };
    (result, lookup)
}

#[test]
fn test_jit_division_by_zero_stops_execution() {
    let (result, global) =
        run_jit_globals("set before = 1\nset z = 0\nset q = 10 / z\nset after = 1\n");
    assert_eq!(result, Err("Division by zero".to_string()));
    assert!(matches!(global("before"), crate::vm::Value::Number(1)));
    assert!(matches!(global("after"), crate::vm::Value::Null));
}

#[test]
fn test_jit_literal_division_by_zero_is_reported() {
    let (result, global) = run_jit_globals("set q = 1 / 0\nset after = 1\n");
    assert_eq!(result, Err("Division by zero".to_string()));
    assert!(matches!(global("after"), crate::vm::Value::Null));
}

#[test]
fn test_jit_min_divided_by_minus_one_wraps_like_the_vm() {
    let (result, global) =
        run_jit_globals("set m = -9223372036854775807 - 1\nset n = -1\nset q = m / n\n");
    assert_eq!(result, Ok(()));
    assert!(matches!(global("q"), crate::vm::Value::Number(i64::MIN)));
}

#[test]
fn test_jit_error_in_callee_stops_caller() {
    let (result, global) = run_jit_globals(
        "set progress = 0\n\
         fn inner(x) {\nset q = 10 / x\nreturn q\n}\n\
         fn outer(x) {\nset r = inner(x)\nset progress = 99\nreturn r\n}\n\
         set r = outer(0)\nset after = 1\n",
    );
    assert_eq!(result, Err("Division by zero".to_string()));
    assert!(matches!(global("progress"), crate::vm::Value::Number(0)));
    assert!(matches!(global("after"), crate::vm::Value::Null));
}

#[test]
fn test_jit_type_error_stops_loop() {
    let (result, global) = run_jit_globals(
        "set i = 0\nwhile (i < 100) {\nset i = i + 1\nif (i == 3) {\nset bad = i + null\n}\n}\nset after = 1\n",
    );
    assert_eq!(
        result,
        Err("Add requires two numbers or two strings, found Number(3) and Null".to_string())
    );
    assert!(matches!(global("after"), crate::vm::Value::Null));
}

#[test]
fn test_jit_calling_non_function_stops_execution() {
    let (result, global) = run_jit_globals("set x = 5\nx(1)\nset after = 1\n");
    assert_eq!(
        result,
        Err("Attempted to call non-function value".to_string())
    );
    assert!(matches!(global("after"), crate::vm::Value::Null));
}

#[test]
fn test_jit_recursion_limit_matches_the_vm() {
    let depth = crate::vm::MAX_CALL_DEPTH - 1;
    let (result, global) = run_jit_globals(&format!(
        "fn f(n) {{\nif (n == 0) {{ return 0 }}\nreturn 1 + f(n - 1)\n}}\nset r = f({})\n",
        depth
    ));
    assert_eq!(result, Ok(()));
    assert!(matches!(global("r"), crate::vm::Value::Number(n) if n == depth as i64));

    let (result, global) = run_jit_globals(
        "fn f(n) {\nif (n == 0) { return 0 }\nreturn 1 + f(n - 1)\n}\nset r = f(100000)\nset after = 1\n",
    );
    assert_eq!(result, Err(crate::vm::recursion_limit_message()));
    assert!(matches!(global("after"), crate::vm::Value::Null));
}

#[test]
fn test_jit_call_depth_is_released_after_returning() {
    let (result, global) = run_jit_globals(
        "fn f(n) {\nif (n == 0) { return 0 }\nreturn 1 + f(n - 1)\n}\n\
         set i = 0\nset total = 0\nwhile (i < 20) {\nset total = total + f(900)\nset i = i + 1\n}\n",
    );
    assert_eq!(result, Ok(()));
    assert!(matches!(global("total"), crate::vm::Value::Number(18000)));
}

#[test]
fn test_jit_and_or_short_circuit_and_truthiness_parity() {
    let source = "set calls = 0\n\
                  fn bump() {\nset calls = calls + 1\nreturn true\n}\n\
                  set a = false and bump()\n\
                  set b = true or bump()\n\
                  set c = 1 and true\n\
                  set d = 0 or false\n\
                  set e = 0 or 5\n\
                  set f = 2 and 3\n";
    let (result, global) = run_jit_globals(source);
    assert_eq!(result, Ok(()));
    assert!(matches!(global("calls"), crate::vm::Value::Number(0)));
    assert!(matches!(global("a"), crate::vm::Value::Boolean(false)));
    assert!(matches!(global("b"), crate::vm::Value::Boolean(true)));
    assert!(matches!(global("c"), crate::vm::Value::Boolean(true)));
    assert!(matches!(global("d"), crate::vm::Value::Boolean(false)));
    assert!(matches!(global("e"), crate::vm::Value::Boolean(true)));
    assert!(matches!(global("f"), crate::vm::Value::Boolean(true)));
}

#[test]
fn test_jit_tail_call_exceeds_max_call_depth() {
    let depth = crate::vm::MAX_CALL_DEPTH + 1500;
    let source = format!(
        "fn countdown(n, acc) {{\n\
         if (n <= 0) {{ return acc }}\n\
         return countdown(n - 1, acc + 1)\n\
         }}\n\
         set r = countdown({}, 0)\n",
        depth
    );
    let (result, global) = run_jit_globals(&source);
    assert_eq!(result, Ok(()));
    assert!(matches!(global("r"), crate::vm::Value::Number(n) if n == depth as i64));
}

#[test]
fn test_jit_immutable_array_oob_and_wait_errors_match_vm() {
    for (src, expected_substr) in [
        ("set a = #[1, 2]\na[0] = 9\n", "immutable"),
        ("set a = [1, 2]\na[5] = 9\n", "out of bounds"),
        ("set a = [1, 2]\na[-1] = 9\n", "non-negative"),
        ("set a = #[1, 2]\npush(a, 3)\n", "immutable"),
        ("set a = #[1, 2]\npop(a)\n", "immutable"),
        ("set a = []\npop(a)\n", "empty"),
        ("import time from \"ksl/time\"\ntime.wait(-1)\n", "non-negative"),
        ("import time from \"ksl/time\"\ntime.sleep(-1)\n", "non-negative"),
        ("wait(0)\n", "non-function"),
    ] {
        let (res, _) = run_jit_globals(src);
        let err = res.expect_err(src);
        assert!(
            err.contains(expected_substr),
            "expected '{}' in error '{}'",
            expected_substr,
            err
        );
    }

    let (ok_wait, _) = run_jit_globals("import time from \"ksl/time\"\ntime.wait(0.5)\ntime.sleep(0.001)\n");
    assert_eq!(ok_wait, Ok(()));
}

#[test]
fn test_jit_ksl_time_parity() {
    let source = "import t from \"ksl/time\"\n\
                  t.monotonic(start)\n\
                  t.wait(5)\n\
                  set dt = t.elapsed(start)\n\
                  set ts = t.now\n\
                  set d = t.date\n\
                  set full = t.datetime\n";
    let (result, global) = run_jit_globals(source);
    assert_eq!(result, Ok(()));
    assert!(matches!(global("dt"), crate::vm::Value::Float(v) if v >= 0.0));
    assert!(matches!(global("ts"), crate::vm::Value::Number(n) if n > 1_700_000_000));
    assert!(matches!(global("d"), crate::vm::Value::String(ref s) if s.len() == 10));
    assert!(matches!(global("full"), crate::vm::Value::String(ref s) if s.len() == 19));
}

#[test]
fn test_jit_loop_scalar_type_change_fallback() {
    let source = "set i = 0\n\
                  while (i < 5) {\n\
                  if (i == 2) { set i = 2.5 }\n\
                  set i = i + 1\n\
                  }\n";
    let (result, global) = run_jit_globals(source);
    assert_eq!(result, Ok(()));
    assert!(matches!(global("i"), crate::vm::Value::Float(v) if (v - 5.5).abs() < 1e-9));
}

#[test]
fn test_jit_and_vm_modulo_coercion_strings_and_builtins() {
    let source = "\
set m_pos = 7 % 3
set m_neg = -7 % 3
set m_flt = 5.5 % 2.0
set m_mix = 7 % 2.5
set c_flt = \"Loss: \" + 0.12
set c_int = 42 + \"px\"
set c_bool = \"ok=\" + true
set c_null = \"val=\" + null
set s_utf8 = \"çğıöşü\"
set s_len = s_utf8.length
set s_ascii_len = \"kria\".length
set s_ch0 = s_utf8[0]
set s_ch1 = s_utf8[1]
set s_oob = s_utf8[10]
set s_neg = s_utf8[-1]
set arr = [1, 2]
set a_oob = arr[5]
set t_int = type(10)
set t_flt = type(1.5)
set t_str = type(\"hi\")
set t_bool = type(false)
set t_null = type(null)
set v_str_i = str(42)
set v_str_b = str(true)
set v_str_n = str(null)
set v_str_a = str([1, 2])
set v_int_f = int(3.9)
set v_int_fn = int(-3.9)
set v_int_bt = int(true)
set v_int_bf = int(false)
set v_int_s = int(\" 42 \")
set v_flt_i = float(5)
set v_flt_bt = float(true)
set v_flt_bf = float(false)
set v_flt_s = float(\" 3.25 \")
print(\"ok\", 1, true, null)
print()
";

    // Run on Register VM
    let module = compile_to_ssa(source);
    let mut vm = crate::vm::RegisterVM::new();
    vm.execute(&module).expect("register vm execute");
    let vm_global = |name: &str| {
        let slot = module.globals[name] as usize;
        vm.global(slot)
    };

    // Run on LLVM JIT
    let (jit_res, jit_global) = run_jit_globals(source);
    assert_eq!(jit_res, Ok(()));

    for (name, expected) in [
        ("m_pos", crate::vm::Value::Number(1)),
        ("m_neg", crate::vm::Value::Number(-1)),
        ("m_flt", crate::vm::Value::Float(1.5)),
        ("m_mix", crate::vm::Value::Float(2.0)),
        ("c_flt", crate::vm::Value::String(crate::vm::StringValue::from("Loss: 0.12"))),
        ("c_int", crate::vm::Value::String(crate::vm::StringValue::from("42px"))),
        ("c_bool", crate::vm::Value::String(crate::vm::StringValue::from("ok=true"))),
        ("c_null", crate::vm::Value::String(crate::vm::StringValue::from("val=null"))),
        ("s_len", crate::vm::Value::Number(6)),
        ("s_ascii_len", crate::vm::Value::Number(4)),
        ("s_ch0", crate::vm::Value::String(crate::vm::StringValue::from("ç"))),
        ("s_ch1", crate::vm::Value::String(crate::vm::StringValue::from("ğ"))),
        ("s_oob", crate::vm::Value::Null),
        ("s_neg", crate::vm::Value::Null),
        ("a_oob", crate::vm::Value::Null),
        ("t_int", crate::vm::Value::String(crate::vm::StringValue::from("integer"))),
        ("t_flt", crate::vm::Value::String(crate::vm::StringValue::from("float"))),
        ("t_str", crate::vm::Value::String(crate::vm::StringValue::from("string"))),
        ("t_bool", crate::vm::Value::String(crate::vm::StringValue::from("boolean"))),
        ("t_null", crate::vm::Value::String(crate::vm::StringValue::from("null"))),
        ("v_str_i", crate::vm::Value::String(crate::vm::StringValue::from("42"))),
        ("v_str_b", crate::vm::Value::String(crate::vm::StringValue::from("true"))),
        ("v_str_n", crate::vm::Value::String(crate::vm::StringValue::from("null"))),
        ("v_str_a", crate::vm::Value::String(crate::vm::StringValue::from("[1, 2]"))),
        ("v_int_f", crate::vm::Value::Number(3)),
        ("v_int_fn", crate::vm::Value::Number(-3)),
        ("v_int_bt", crate::vm::Value::Number(1)),
        ("v_int_bf", crate::vm::Value::Number(0)),
        ("v_int_s", crate::vm::Value::Number(42)),
        ("v_flt_i", crate::vm::Value::Float(5.0)),
        ("v_flt_bt", crate::vm::Value::Float(1.0)),
        ("v_flt_bf", crate::vm::Value::Float(0.0)),
        ("v_flt_s", crate::vm::Value::Float(3.25)),
    ] {
        assert_eq!(vm_global(name), expected, "RegisterVM mismatch for {}", name);
        assert_eq!(jit_global(name), expected, "JIT mismatch for {}", name);
    }

    // Error parity checks
    for (err_src, needle) in [
        ("set x = 7 % 0\n", "Division by zero"),
        ("set x = 7.0 % 0.0\n", "Division by zero"),
        ("set x = \"a\" + [1]\n", "Cannot concatenate string with array"),
        ("set x = \"a\" + { k: 1 }\n", "Cannot concatenate string with object"),
        ("set s = \"abc\"\ns[0] = \"z\"\n", "immutable string"),
        ("set x = int(\"nope\")\n", "Cannot convert string"),
        ("set x = float(\"nope\")\n", "Cannot convert string"),
    ] {
        let module = compile_to_ssa(err_src);
        let mut vm = crate::vm::RegisterVM::new();
        let vm_err = vm.execute(&module).expect_err(err_src);
        assert!(vm_err.contains(needle), "RegisterVM err '{}' missing '{}'", vm_err, needle);

        let (jit_res, _) = run_jit_globals(err_src);
        let jit_err = jit_res.expect_err(err_src);
        assert!(jit_err.contains(needle), "JIT err '{}' missing '{}'", jit_err, needle);
    }
}

#[test]
fn test_jit_and_vm_ksl_math_parity() {
    let source = "\
import math from \"ksl/math\"
set c_pi = math.PI
set c_e = math.E
set c_tau = math.TAU
set r_abs_i = math.abs(-7)
set r_abs_f = math.abs(-2.5)
set r_floor = math.floor(3.9)
set r_ceil = math.ceil(3.1)
set r_round = math.round(3.6)
set r_trunc = math.trunc(-3.9)
set r_sign = math.sign(-42)
set r_sqrt = math.sqrt(9)
set r_cbrt = math.cbrt(27)
set r_exp = math.exp(0)
set r_log = math.log(math.E)
set r_log2 = math.log2(8)
set r_log10 = math.log10(1000)
set r_sin = math.sin(0)
set r_cos = math.cos(0)
set r_tan = math.tan(0)
set r_asin = math.asin(1)
set r_acos = math.acos(1)
set r_atan = math.atan(1)
set r_sinh = math.sinh(0)
set r_cosh = math.cosh(0)
set r_tanh = math.tanh(0)
set r_pow = math.pow(2, 10)
set r_min = math.min(3, 7)
set r_max = math.max(3, 7)
set r_atan2 = math.atan2(1, 1)
set r_hypot = math.hypot(3, 4)
set r_clamp = math.clamp(15, 0, 10)
set r_lerp = math.lerp(10, 20, 0.25)
";

    let module = compile_to_ssa(source);
    let mut vm = crate::vm::RegisterVM::new();
    vm.execute(&module).expect("register vm ksl/math execute");

    let (jit_res, jit_global) = run_jit_globals(source);
    assert_eq!(jit_res, Ok(()));

    for name in [
        "c_pi", "c_e", "c_tau", "r_abs_i", "r_abs_f", "r_floor", "r_ceil", "r_round", "r_trunc",
        "r_sign", "r_sqrt", "r_cbrt", "r_exp", "r_log", "r_log2", "r_log10", "r_sin", "r_cos",
        "r_tan", "r_asin", "r_acos", "r_atan", "r_sinh", "r_cosh", "r_tanh", "r_pow", "r_min",
        "r_max", "r_atan2", "r_hypot", "r_clamp", "r_lerp",
    ] {
        let slot = module.globals[name] as usize;
        assert_eq!(vm.global(slot), jit_global(name), "parity mismatch for {}", name);
    }
    assert_eq!(jit_global("r_abs_i"), crate::vm::Value::Number(7));
    assert_eq!(jit_global("r_sign"), crate::vm::Value::Number(-1));
    assert_eq!(jit_global("r_min"), crate::vm::Value::Number(3));
    assert_eq!(jit_global("r_max"), crate::vm::Value::Number(7));
    assert_eq!(jit_global("r_clamp"), crate::vm::Value::Number(10));
    assert_eq!(jit_global("r_hypot"), crate::vm::Value::Float(5.0));
    assert_eq!(jit_global("r_lerp"), crate::vm::Value::Float(12.5));

    // Domain error parity
    for (err_src, needle) in [
        ("import math from \"ksl/math\"\nset x = math.sqrt(-1)\n", "domain error"),
        ("import math from \"ksl/math\"\nset x = math.log(0)\n", "domain error"),
        ("import math from \"ksl/math\"\nset x = math.asin(2)\n", "domain error"),
        ("import math from \"ksl/math\"\nset x = math.clamp(5, 10, 0)\n", "min must be less than or equal to max"),
    ] {
        let module = compile_to_ssa(err_src);
        let mut vm = crate::vm::RegisterVM::new();
        let vm_err = vm.execute(&module).expect_err(err_src);
        assert!(vm_err.contains(needle), "RegisterVM err '{}' missing '{}'", vm_err, needle);

        let (jit_res, _) = run_jit_globals(err_src);
        let jit_err = jit_res.expect_err(err_src);
        assert!(jit_err.contains(needle), "JIT err '{}' missing '{}'", jit_err, needle);
    }
}

#[test]
fn test_jit_and_vm_ksl_string_parity() {
    let source = "\
import string from \"ksl/string\"
set r_trim = string.trim(\"  hello \t\\n\\r\")
set r_trim_s = string.trim_start(\"  hi  \")
set r_trim_e = string.trim_end(\"  hi  \")
set r_lower = string.lower(\"KRIA\")
set r_upper = string.upper(\"kria\")
set r_empty_t = string.is_empty(\" \t\\n\")
set r_empty_f = string.is_empty(\" x \")
set r_lines = string.lines(\"a\\nb\\r\\nc\")
set r_chars = string.chars(\"çğ\")
set r_split = string.split(\"a,b,c\", \",\")
set r_split_e = string.split(\"çğ\", \"\")
set r_join = string.join(r_split, \"-\")
set r_rep0 = string.repeat(\"ab\", 0)
set r_rep1 = string.repeat(\"ab\", 1)
set r_rep2 = string.repeat(\"ab\", 2)
set r_contains = string.contains(\"merhaba dünya\", \"dünya\")
set r_starts = string.starts_with(\"merhaba\", \"mer\")
set r_ends = string.ends_with(\"merhaba\", \"aba\")
set r_idx = string.index_of(\"çğıöşü\", \"öş\")
set r_lidx = string.last_index_of(\"ağbğc\", \"ğ\")
set r_cnt = string.count(\"aa-aa-aa\", \"aa\")
set r_slice = string.slice(\"çğıöşü\", 1, 4)
set r_repl = string.replace(\"a b a\", \"a\", \"x\")
set r_repl1 = string.replace_first(\"a b a\", \"a\", \"x\")
";

    let module = compile_to_ssa(source);
    let mut vm = crate::vm::RegisterVM::new();
    vm.execute(&module).expect("register vm ksl/string execute");

    let (jit_res, jit_global) = run_jit_globals(source);
    assert_eq!(jit_res, Ok(()));

    for name in [
        "r_trim", "r_trim_s", "r_trim_e", "r_lower", "r_upper", "r_empty_t", "r_empty_f",
        "r_lines", "r_chars", "r_split", "r_split_e", "r_join", "r_rep0", "r_rep1", "r_rep2",
        "r_contains", "r_starts", "r_ends", "r_idx", "r_lidx", "r_cnt", "r_slice", "r_repl",
        "r_repl1",
    ] {
        let slot = module.globals[name] as usize;
        assert_eq!(vm.global(slot), jit_global(name), "parity mismatch for {}", name);
    }

    assert_eq!(jit_global("r_rep0"), crate::vm::Value::String(crate::vm::StringValue::from("ab")));
    assert_eq!(jit_global("r_rep1"), crate::vm::Value::String(crate::vm::StringValue::from("abab")));
    assert_eq!(jit_global("r_rep2"), crate::vm::Value::String(crate::vm::StringValue::from("ababab")));
    assert_eq!(jit_global("r_idx"), crate::vm::Value::Number(3));
    assert_eq!(jit_global("r_lidx"), crate::vm::Value::Number(3));
    assert_eq!(jit_global("r_cnt"), crate::vm::Value::Number(3));
    assert_eq!(jit_global("r_slice"), crate::vm::Value::String(crate::vm::StringValue::from("ğıö")));
    assert_eq!(jit_global("r_repl"), crate::vm::Value::String(crate::vm::StringValue::from("x b x")));
    assert_eq!(jit_global("r_repl1"), crate::vm::Value::String(crate::vm::StringValue::from("x b a")));

    for (err_src, needle) in [
        ("import string from \"ksl/string\"\nset x = string.repeat(\"a\", -1)\n", "non-negative"),
        ("import string from \"ksl/string\"\nset x = string.join(123, \",\")\n", "array"),
        ("import string from \"ksl/string\"\nset x = string.trim(42)\n", "string"),
    ] {
        let module = compile_to_ssa(err_src);
        let mut vm = crate::vm::RegisterVM::new();
        let vm_err = vm.execute(&module).expect_err(err_src);
        assert!(vm_err.contains(needle), "RegisterVM err '{}' missing '{}'", vm_err, needle);

        let (jit_res, _) = run_jit_globals(err_src);
        let jit_err = jit_res.expect_err(err_src);
        assert!(jit_err.contains(needle), "JIT err '{}' missing '{}'", jit_err, needle);
    }
}
