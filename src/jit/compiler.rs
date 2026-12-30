use crate::ast::BinaryOperator;
use crate::register::{
    CaptureKind, SsaBlock, SsaFunction, SsaInstruction, SsaModule, SsaTerminator,
};
use crate::vm::Value;
use std::collections::HashMap;

struct FuncBuffers {
    max_call_args: usize,
    max_closure_caps: usize,
    max_array_elems: usize,
    max_obj_fields: usize,
}

pub struct LlvmCompiler<'a> {
    module: &'a SsaModule,
    out: String,
    strings: Vec<String>,
    string_map: HashMap<String, usize>,
    temp_counter: usize,
}

impl<'a> LlvmCompiler<'a> {
    pub fn new(module: &'a SsaModule) -> Self {
        Self {
            module,
            out: String::with_capacity(16384),
            strings: Vec::new(),
            string_map: HashMap::new(),
            temp_counter: 0,
        }
    }

    fn fresh_id(&mut self) -> usize {
        let id = self.temp_counter;
        self.temp_counter += 1;
        id
    }

    fn intern_string(&mut self, s: &str) -> usize {
        if let Some(&idx) = self.string_map.get(s) {
            idx
        } else {
            let idx = self.strings.len();
            self.strings.push(s.to_string());
            self.string_map.insert(s.to_string(), idx);
            idx
        }
    }

    pub fn compile(mut self) -> String {
        let mut body = String::with_capacity(16384);

        // Pre-intern constant strings from the module
        for func in &self.module.functions {
            self.collect_strings_from_func(func);
        }
        self.collect_strings_from_func(&self.module.entry);

        // Compile functions
        let mut constant_base = self.module.constants.len();
        for (i, func) in self.module.functions.iter().enumerate() {
            body.push_str(&self.compile_function(func, i, constant_base));
            constant_base += func.constants.len();
        }

        // Compile entry
        body.push_str(&self.compile_entry(&self.module.entry, 0));

        // Header
        self.emit_header();

        // String constants
        self.emit_string_constants();

        self.out.push_str(&body);
        #[cfg(target_os = "windows")]
        {
            lower_windows_runtime_abi(&self.out)
        }
        #[cfg(not(target_os = "windows"))]
        self.out
    }

    fn collect_strings_from_func(&mut self, func: &SsaFunction) {
        for c in &func.constants {
            if let Value::String(s) = c {
                self.intern_string(s.as_str());
            }
        }
        for block in &func.blocks {
            for inst in &block.instructions {
                match inst {
                    SsaInstruction::PropertyGet { member, .. }
                    | SsaInstruction::PropertySet { member, .. }
                    | SsaInstruction::ObjectDelete { member, .. } => {
                        self.intern_string(member);
                    }
                    SsaInstruction::AppendStringGlobal { suffix, .. } => {
                        self.intern_string(suffix);
                    }
                    SsaInstruction::BuildObject { fields, .. } => {
                        for (k, _) in fields {
                            self.intern_string(k);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn emit_header(&mut self) {
        self.out.push_str(
            r#"            %Value = type { i64, i64 }
            %Context = type { %Value*, i64, %Value*, i32, i32 }
%Runtime = type {
    void (%Context*, %Value*, i32)*,
    %Value (%Context*, %Value, i8)*,
    %Value (%Context*, i32, %Value, %Value)*,
    %Value (%Context*, i32, %Value)*,
    %Value (%Context*, %Value*, i32, i32)*,
    %Value (%Context*, i8**, i32*, %Value*, i32)*,
    %Value (%Context*, %Value, %Value)*,
    void (%Context*, %Value, %Value, %Value*)*,
    %Value (%Context*, %Value, i32, i8*, i32)*,
    void (%Context*, %Value, i32, i8*, i32, %Value*)*,
    %Value (%Context*, %Value)*,
    void (%Context*, %Value, %Value*)*,
    %Value (%Context*, %Value)*,
    %Value (%Context*, i16, i16, %Value*, i32)*,
    void (%Context*, %Value, i8*, i32)*,
    void (%Context*, %Value, %Value)*,
    %Value (%Context*, %Value)*,
    %Value (%Context*, i16, i16, %Value*, i32)*,
    %Value (%Context*, %Value)*,
    %Value (%Context*, i16, i16, %Value*, i32)*,
    %Value (%Context*, %Value)*,
    void (%Context*, i32, i8*, i32)*,
    %Value (%Context*, i32, %Value*, i8*, i32, i64)*,
    %Value (%Context*, %Runtime*, %Value, %Value*, i32)*,
    %Value (%Context*, i64, i32)*,
    void (%Context*, i64, i32, %Value*)*,
    void (%Context*, i8*, i32)*,
    i32 (%Context*)*,
    %Value (%Context*, i8, %Value)*
}

declare double @llvm.sqrt.f64(double)
declare double @llvm.sin.f64(double)
declare double @llvm.cos.f64(double)
declare double @llvm.exp.f64(double)
declare double @llvm.log.f64(double)
declare double @llvm.log2.f64(double)
declare double @llvm.log10.f64(double)
declare double @llvm.floor.f64(double)
declare double @llvm.ceil.f64(double)
declare double @llvm.round.f64(double)
declare double @llvm.trunc.f64(double)
declare double @llvm.fabs.f64(double)
declare double @llvm.pow.f64(double, double)
declare double @cbrt(double)
declare double @tan(double)
declare double @asin(double)
declare double @acos(double)
declare double @atan(double)
declare double @sinh(double)
declare double @cosh(double)
declare double @tanh(double)
declare double @atan2(double, double)
declare double @hypot(double, double)

define private i1 @kria_is_truthy(%Value %val) {
entry:
    %tag = extractvalue %Value %val, 0
    %payload = extractvalue %Value %val, 1
    %is_bool = icmp eq i64 %tag, 3
    br i1 %is_bool, label %check_bool, label %check_null
check_bool:
    %b_res = icmp ne i64 %payload, 0
    ret i1 %b_res
check_null:
    %is_null = icmp eq i64 %tag, 0
    br i1 %is_null, label %ret_false, label %check_int
check_int:
    %is_int = icmp eq i64 %tag, 1
    br i1 %is_int, label %check_int_val, label %ret_true
check_int_val:
    %i_res = icmp ne i64 %payload, 0
    ret i1 %i_res
ret_false:
    ret i1 false
ret_true:
    ret i1 true
}

"#,
        );
    }

    fn emit_string_constants(&mut self) {
        for (i, s) in self.strings.iter().enumerate() {
            let escaped = escape_llvm_string(s.as_bytes());
            let len = s.len();
            self.out.push_str(&format!(
                "@kria_str_{} = private unnamed_addr constant [{} x i8] c\"{}\", align 1\n",
                i, len, escaped
            ));
        }
        self.out.push('\n');
    }

    fn compile_function(
        &mut self,
        func: &SsaFunction,
        func_idx: usize,
        constant_base: usize,
    ) -> String {
        let mut s = String::new();
        let param_count = func.params.len();

        // 1. Direct function
        let mut param_sigs = Vec::new();
        for i in 0..param_count {
            param_sigs.push(format!("%Value %param_{}", i));
        }
        let param_str = if param_sigs.is_empty() {
            String::new()
        } else {
            format!(", {}", param_sigs.join(", "))
        };

        s.push_str(&format!(
            "define %Value @kria_func_direct_{}(%Context* %ctx, %Runtime* %rt, i64 %captures_id{}) {{\nentry:\n",
            func_idx, param_str
        ));

        s.push_str(&self.emit_function_allocas_and_body(func, param_count, false, constant_base));
        s.push_str("}\n\n");

        // 2. Uniform wrapper
        s.push_str(&format!(
            "define %Value @kria_func_{}(%Context* %ctx, %Runtime* %rt, i64 %captures_id, %Value* %args, i32 %num_args) {{\nentry:\n",
            func_idx
        ));

        let mut direct_args = Vec::new();
        for i in 0..param_count {
            s.push_str(&format!(
                "  %arg_ptr_{} = getelementptr %Value, %Value* %args, i32 {}\n",
                i, i
            ));
            s.push_str(&format!(
                "  %arg_{} = load %Value, %Value* %arg_ptr_{}\n",
                i, i
            ));
            direct_args.push(format!("%Value %arg_{}", i));
        }

        let direct_args_str = if direct_args.is_empty() {
            String::new()
        } else {
            format!(", {}", direct_args.join(", "))
        };

        s.push_str(&format!(
            "  %res = call %Value @kria_func_direct_{}(%Context* %ctx, %Runtime* %rt, i64 %captures_id{})\n",
            func_idx, direct_args_str
        ));
        s.push_str("  ret %Value %res\n}\n\n");

        s
    }

    fn compile_entry(&mut self, entry_func: &SsaFunction, constant_base: usize) -> String {
        let mut s = String::new();
        s.push_str("define void @kria_entry(%Context* %ctx, %Runtime* %rt) {\nentry:\n");
        s.push_str(&self.emit_function_allocas_and_body(entry_func, 0, true, constant_base));
        s.push_str("}\n\n");
        s
    }

    fn emit_function_allocas_and_body(
        &mut self,
        func: &SsaFunction,
        param_count: usize,
        is_entry: bool,
        constant_base: usize,
    ) -> String {
        let mut s = String::new();

        // Allocas for registers
        for i in 0..func.max_registers {
            s.push_str(&format!("  %reg_{} = alloca %Value\n", i));
            s.push_str(&format!(
                "  store %Value {{ i64 0, i64 0 }}, %Value* %reg_{}\n",
                i
            ));
        }

        // Allocas for locals
        for i in 0..func.local_count {
            s.push_str(&format!("  %local_{} = alloca %Value\n", i));
            if (i as usize) < param_count {
                s.push_str(&format!(
                    "  store %Value %param_{}, %Value* %local_{}\n",
                    i, i
                ));
            } else {
                s.push_str(&format!(
                    "  store %Value {{ i64 0, i64 0 }}, %Value* %local_{}\n",
                    i
                ));
            }
        }

        let mut max_call_args = 1;
        let mut max_closure_caps = 1;
        let mut max_array_elems = 1;
        let mut max_obj_fields = 1;

        for block in &func.blocks {
            for inst in &block.instructions {
                match inst {
                    SsaInstruction::Call { args, .. } | SsaInstruction::KslCall { args, .. } => {
                        max_call_args = max_call_args.max(args.len());
                    }
                    SsaInstruction::MakeClosure { captures, .. } => {
                        max_closure_caps = max_closure_caps.max(captures.len());
                    }
                    SsaInstruction::BuildArray { elements, .. } => {
                        max_array_elems = max_array_elems.max(elements.len());
                    }
                    SsaInstruction::BuildObject { fields, .. } => {
                        max_obj_fields = max_obj_fields.max(fields.len());
                    }
                    _ => {}
                }
            }
        }

        s.push_str(&format!(
            "  %call_args_buf = alloca [{} x %Value]\n",
            max_call_args
        ));
        s.push_str(&format!(
            "  %mc_caps_buf = alloca [{} x %Value]\n",
            max_closure_caps
        ));
        s.push_str(&format!(
            "  %mc_kinds_buf = alloca [{} x i8]\n",
            max_closure_caps
        ));
        s.push_str(&format!(
            "  %ba_buf = alloca [{} x %Value]\n",
            max_array_elems
        ));
        s.push_str(&format!(
            "  %bo_k_buf = alloca [{} x i8*]\n",
            max_obj_fields
        ));
        s.push_str(&format!(
            "  %bo_l_buf = alloca [{} x i32]\n",
            max_obj_fields
        ));
        s.push_str(&format!(
            "  %bo_v_buf = alloca [{} x %Value]\n",
            max_obj_fields
        ));

        if is_entry {
            s.push_str("  br label %block_0\n\n");
        } else {
            s.push_str(&format!(
                "  %depth_ptr = getelementptr %Context, %Context* %ctx, i32 0, i32 4\n\
                 \x20 %depth_old = load i32, i32* %depth_ptr\n\
                 \x20 %depth_new = add i32 %depth_old, 1\n\
                 \x20 store i32 %depth_new, i32* %depth_ptr\n\
                 \x20 %depth_over = icmp ugt i32 %depth_new, {}\n\
                 \x20 br i1 %depth_over, label %kria_depth_exceeded, label %block_0\n\n\
                 kria_depth_exceeded:\n\
                 \x20 %depth_flag_ptr = getelementptr %Context, %Context* %ctx, i32 0, i32 3\n\
                 \x20 store i32 2, i32* %depth_flag_ptr\n\
                 \x20 ret %Value {{ i64 0, i64 0 }}\n\n",
                crate::vm::MAX_CALL_DEPTH
            ));
        }

        let bufs = FuncBuffers {
            max_call_args,
            max_closure_caps,
            max_array_elems,
            max_obj_fields,
        };

        // Emit blocks
        for (bi, block) in func.blocks.iter().enumerate() {
            s.push_str(&format!("block_{}:\n", block.id.0));
            s.push_str(&self.emit_block_instructions(func, block, is_entry, constant_base, &bufs));

            // Check if block ends with a terminator
            let next_block = func.blocks.get(bi + 1).map(|b| b.id.0);
            s.push_str(&self.emit_block_terminator(&block.terminator, next_block, is_entry));
            s.push('\n');
        }

        if !is_entry {
            s = self.decrement_depth_on_return(&s);
        }

        s.push_str("kria_err_exit:\n");
        if is_entry {
            s.push_str("  ret void\n");
        } else {
            s.push_str("  ret %Value { i64 0, i64 0 }\n");
        }

        s
    }

    fn emit_block_instructions(
        &mut self,
        func: &SsaFunction,
        block: &SsaBlock,
        is_entry: bool,
        constant_base: usize,
        bufs: &FuncBuffers,
    ) -> String {
        let mut s = String::new();
        let cap_id = if is_entry { "0" } else { "%captures_id" };

        for inst in &block.instructions {
            let start = s.len();
            self.emit_instruction(func, inst, constant_base, bufs, cap_id, &mut s);
            if Self::may_set_error(&s[start..]) {
                s.push_str(&self.emit_error_check());
            }
        }
        s
    }

    fn may_set_error(ir: &str) -> bool {
        ir.lines().any(|line| {
            let line = line.trim();
            (line.contains("call %Value") || line.contains("call void"))
                && !line.contains("@kria_is_truthy")
        })
    }

    /// `musttail` must be followed directly by `ret`, so tail calls decrement before the call.
    fn decrement_depth_on_return(&mut self, ir: &str) -> String {
        let mut out = String::with_capacity(ir.len() + 1024);
        let mut previous_was_musttail = false;
        for line in ir.lines() {
            let trimmed = line.trim_start();
            let is_musttail = trimmed.contains("musttail call");
            let is_return = trimmed.starts_with("ret %Value") && !previous_was_musttail;
            if is_musttail || is_return {
                let tmp = self.fresh_id();
                out.push_str(&format!(
                    "  %dd_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 4\n\
                     \x20 %dd_{tmp} = load i32, i32* %dd_ptr_{tmp}\n\
                     \x20 %dd_new_{tmp} = sub i32 %dd_{tmp}, 1\n\
                     \x20 store i32 %dd_new_{tmp}, i32* %dd_ptr_{tmp}\n"
                ));
            }
            out.push_str(line);
            out.push('\n');
            previous_was_musttail = is_musttail;
        }
        out
    }

    fn emit_ksl_math_fast_path(
        &mut self,
        dst: crate::register::ValueId,
        op: u16,
        args: &[crate::register::ValueId],
        max_call_args: usize,
    ) -> Option<String> {
        use crate::ksl::math::op as mop;
        let tmp = self.fresh_id();
        let math_mod = crate::ksl::KslModule::Math as u16;
        let mut s = String::new();

        // Constants -> direct immediate float %Value
        let const_val = match op {
            mop::PI => Some(std::f64::consts::PI),
            mop::E => Some(std::f64::consts::E),
            mop::TAU => Some(std::f64::consts::TAU),
            _ => None,
        };
        if let Some(c) = const_val {
            let bits = c.to_bits() as i64;
            s.push_str(&format!(
                "  store %Value {{ i64 2, i64 {} }}, %Value* %reg_{}\n",
                bits, dst.0
            ));
            return Some(s);
        }

        let emit_slow_fallback = |buf: &mut String, loaded_args: &[String]| {
            buf.push_str(&format!("km_slow_{tmp}:\n"));
            for (ai, name) in loaded_args.iter().enumerate() {
                buf.push_str(&format!(
                    "  %km_sl_{tmp}_{ai} = getelementptr [{} x %Value], [{} x %Value]* %call_args_buf, i32 0, i32 {ai}\n",
                    max_call_args, max_call_args
                ));
                buf.push_str(&format!(
                    "  store %Value {name}, %Value* %km_sl_{tmp}_{ai}\n"
                ));
            }
            buf.push_str(&format!(
                "  %km_ap_{tmp} = getelementptr [{} x %Value], [{} x %Value]* %call_args_buf, i32 0, i32 0\n",
                max_call_args, max_call_args
            ));
            buf.push_str(&format!(
                "  %km_fp_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 20\n"
            ));
            buf.push_str(&format!(
                "  %km_fn_{tmp} = load %Value (%Context*, i16, i16, %Value*, i32)*, %Value (%Context*, i16, i16, %Value*, i32)** %km_fp_{tmp}\n"
            ));
            buf.push_str(&format!(
                "  %km_sr_{tmp} = call %Value %km_fn_{tmp}(%Context* %ctx, i16 {math_mod}, i16 {op}, %Value* %km_ap_{tmp}, i32 {})\n",
                loaded_args.len()
            ));
            buf.push_str(&format!(
                "  store %Value %km_sr_{tmp}, %Value* %reg_{}\n",
                dst.0
            ));
            buf.push_str(&format!("  br label %km_cont_{tmp}\n\nkm_cont_{tmp}:\n"));
        };

        // 1-arg functions
        if args.len() == 1 {
            // Preserve integer type for abs/floor/ceil/round/trunc by only fast-pathing TAG_FLOAT
            let float_only_sym = match op {
                mop::ABS => Some("@llvm.fabs.f64"),
                mop::FLOOR => Some("@llvm.floor.f64"),
                mop::CEIL => Some("@llvm.ceil.f64"),
                mop::ROUND => Some("@llvm.round.f64"),
                mop::TRUNC => Some("@llvm.trunc.f64"),
                _ => None,
            };
            if let Some(sym) = float_only_sym {
                let a0 = format!("%km_a0_{tmp}");
                s.push_str(&format!("  {a0} = load %Value, %Value* %reg_{}\n", args[0].0));
                s.push_str(&format!("  %km_t0_{tmp} = extractvalue %Value {a0}, 0\n"));
                s.push_str(&format!("  %km_p0_{tmp} = extractvalue %Value {a0}, 1\n"));
                s.push_str(&format!("  %km_isf_{tmp} = icmp eq i64 %km_t0_{tmp}, 2\n"));
                s.push_str(&format!("  br i1 %km_isf_{tmp}, label %km_fast_{tmp}, label %km_slow_{tmp}\n"));
                s.push_str(&format!("km_fast_{tmp}:\n"));
                s.push_str(&format!("  %km_f0_{tmp} = bitcast i64 %km_p0_{tmp} to double\n"));
                s.push_str(&format!("  %km_fr_{tmp} = call double {sym}(double %km_f0_{tmp})\n"));
                s.push_str(&format!("  %km_rb_{tmp} = bitcast double %km_fr_{tmp} to i64\n"));
                s.push_str(&format!("  %km_rv_{tmp} = insertvalue %Value {{ i64 2, i64 0 }}, i64 %km_rb_{tmp}, 1\n"));
                s.push_str(&format!("  store %Value %km_rv_{tmp}, %Value* %reg_{}\n", dst.0));
                s.push_str(&format!("  br label %km_cont_{tmp}\n"));
                emit_slow_fallback(&mut s, &[a0]);
                return Some(s);
            }

            let unary_spec = match op {
                mop::SQRT => Some(("@llvm.sqrt.f64", 1)),
                mop::CBRT => Some(("@cbrt", 0)),
                mop::EXP => Some(("@llvm.exp.f64", 0)),
                mop::LOG => Some(("@llvm.log.f64", 2)),
                mop::LOG2 => Some(("@llvm.log2.f64", 2)),
                mop::LOG10 => Some(("@llvm.log10.f64", 2)),
                mop::SIN => Some(("@llvm.sin.f64", 0)),
                mop::COS => Some(("@llvm.cos.f64", 0)),
                mop::TAN => Some(("@tan", 0)),
                mop::ASIN => Some(("@asin", 3)),
                mop::ACOS => Some(("@acos", 3)),
                mop::ATAN => Some(("@atan", 0)),
                mop::SINH => Some(("@sinh", 0)),
                mop::COSH => Some(("@cosh", 0)),
                mop::TANH => Some(("@tanh", 0)),
                _ => None,
            };
            if let Some((sym, guard_kind)) = unary_spec {
                let a0 = format!("%km_a0_{tmp}");
                s.push_str(&format!("  {a0} = load %Value, %Value* %reg_{}\n", args[0].0));
                s.push_str(&format!("  %km_t0_{tmp} = extractvalue %Value {a0}, 0\n"));
                s.push_str(&format!("  %km_p0_{tmp} = extractvalue %Value {a0}, 1\n"));
                s.push_str(&format!("  %km_is_f_{tmp} = icmp eq i64 %km_t0_{tmp}, 2\n"));
                s.push_str(&format!("  %km_is_i_{tmp} = icmp eq i64 %km_t0_{tmp}, 1\n"));
                s.push_str(&format!("  %km_is_n_{tmp} = or i1 %km_is_f_{tmp}, %km_is_i_{tmp}\n"));
                s.push_str(&format!("  br i1 %km_is_n_{tmp}, label %km_cast_{tmp}, label %km_slow_{tmp}\n"));
                s.push_str(&format!("km_cast_{tmp}:\n"));
                s.push_str(&format!("  %km_ff_{tmp} = bitcast i64 %km_p0_{tmp} to double\n"));
                s.push_str(&format!("  %km_fi_{tmp} = sitofp i64 %km_p0_{tmp} to double\n"));
                s.push_str(&format!("  %km_x_{tmp} = select i1 %km_is_f_{tmp}, double %km_ff_{tmp}, double %km_fi_{tmp}\n"));
                match guard_kind {
                    1 => {
                        // sqrt: x >= 0.0
                        s.push_str(&format!("  %km_ok_{tmp} = fcmp oge double %km_x_{tmp}, 0.0\n"));
                        s.push_str(&format!("  br i1 %km_ok_{tmp}, label %km_fast_{tmp}, label %km_slow_{tmp}\n"));
                    }
                    2 => {
                        // log/log2/log10: x > 0.0
                        s.push_str(&format!("  %km_ok_{tmp} = fcmp ogt double %km_x_{tmp}, 0.0\n"));
                        s.push_str(&format!("  br i1 %km_ok_{tmp}, label %km_fast_{tmp}, label %km_slow_{tmp}\n"));
                    }
                    3 => {
                        // asin/acos: -1.0 <= x <= 1.0
                        s.push_str(&format!("  %km_lo_{tmp} = fcmp oge double %km_x_{tmp}, -1.0\n"));
                        s.push_str(&format!("  %km_hi_{tmp} = fcmp ole double %km_x_{tmp}, 1.0\n"));
                        s.push_str(&format!("  %km_ok_{tmp} = and i1 %km_lo_{tmp}, %km_hi_{tmp}\n"));
                        s.push_str(&format!("  br i1 %km_ok_{tmp}, label %km_fast_{tmp}, label %km_slow_{tmp}\n"));
                    }
                    _ => {
                        s.push_str(&format!("  br label %km_fast_{tmp}\n"));
                    }
                }
                s.push_str(&format!("km_fast_{tmp}:\n"));
                s.push_str(&format!("  %km_fr_{tmp} = call double {sym}(double %km_x_{tmp})\n"));
                s.push_str(&format!("  %km_rb_{tmp} = bitcast double %km_fr_{tmp} to i64\n"));
                s.push_str(&format!("  %km_rv_{tmp} = insertvalue %Value {{ i64 2, i64 0 }}, i64 %km_rb_{tmp}, 1\n"));
                s.push_str(&format!("  store %Value %km_rv_{tmp}, %Value* %reg_{}\n", dst.0));
                s.push_str(&format!("  br label %km_cont_{tmp}\n"));
                emit_slow_fallback(&mut s, &[a0]);
                return Some(s);
            }

            if op == mop::SIGN {
                let a0 = format!("%km_a0_{tmp}");
                s.push_str(&format!("  {a0} = load %Value, %Value* %reg_{}\n", args[0].0));
                s.push_str(&format!("  %km_t0_{tmp} = extractvalue %Value {a0}, 0\n"));
                s.push_str(&format!("  %km_p0_{tmp} = extractvalue %Value {a0}, 1\n"));
                s.push_str(&format!("  %km_is_f_{tmp} = icmp eq i64 %km_t0_{tmp}, 2\n"));
                s.push_str(&format!("  br i1 %km_is_f_{tmp}, label %km_fchk_{tmp}, label %km_slow_{tmp}\n"));
                s.push_str(&format!("km_fchk_{tmp}:\n"));
                s.push_str(&format!("  %km_x_{tmp} = bitcast i64 %km_p0_{tmp} to double\n"));
                s.push_str(&format!("  %km_nan_{tmp} = fcmp uno double %km_x_{tmp}, %km_x_{tmp}\n"));
                s.push_str(&format!("  br i1 %km_nan_{tmp}, label %km_slow_{tmp}, label %km_fast_{tmp}\n"));
                s.push_str(&format!("km_fast_{tmp}:\n"));
                s.push_str(&format!("  %km_gt_{tmp} = fcmp ogt double %km_x_{tmp}, 0.0\n"));
                s.push_str(&format!("  %km_lt_{tmp} = fcmp olt double %km_x_{tmp}, 0.0\n"));
                s.push_str(&format!("  %km_s1_{tmp} = select i1 %km_gt_{tmp}, i64 1, i64 0\n"));
                s.push_str(&format!("  %km_s2_{tmp} = select i1 %km_lt_{tmp}, i64 -1, i64 %km_s1_{tmp}\n"));
                s.push_str(&format!("  %km_rv_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %km_s2_{tmp}, 1\n"));
                s.push_str(&format!("  store %Value %km_rv_{tmp}, %Value* %reg_{}\n", dst.0));
                s.push_str(&format!("  br label %km_cont_{tmp}\n"));
                emit_slow_fallback(&mut s, &[a0]);
                return Some(s);
            }
        }

        // 2-arg functions: pow, atan2, hypot
        if args.len() == 2 {
            let sym = match op {
                mop::POW => Some("@llvm.pow.f64"),
                mop::ATAN2 => Some("@atan2"),
                mop::HYPOT => Some("@hypot"),
                _ => None,
            };
            if let Some(sym) = sym {
                let a0 = format!("%km_a0_{tmp}");
                let a1 = format!("%km_a1_{tmp}");
                s.push_str(&format!("  {a0} = load %Value, %Value* %reg_{}\n", args[0].0));
                s.push_str(&format!("  {a1} = load %Value, %Value* %reg_{}\n", args[1].0));
                s.push_str(&format!("  %km_t0_{tmp} = extractvalue %Value {a0}, 0\n"));
                s.push_str(&format!("  %km_p0_{tmp} = extractvalue %Value {a0}, 1\n"));
                s.push_str(&format!("  %km_t1_{tmp} = extractvalue %Value {a1}, 0\n"));
                s.push_str(&format!("  %km_p1_{tmp} = extractvalue %Value {a1}, 1\n"));
                s.push_str(&format!("  %km_f0_{tmp} = icmp eq i64 %km_t0_{tmp}, 2\n"));
                s.push_str(&format!("  %km_i0_{tmp} = icmp eq i64 %km_t0_{tmp}, 1\n"));
                s.push_str(&format!("  %km_n0_{tmp} = or i1 %km_f0_{tmp}, %km_i0_{tmp}\n"));
                s.push_str(&format!("  %km_f1_{tmp} = icmp eq i64 %km_t1_{tmp}, 2\n"));
                s.push_str(&format!("  %km_i1_{tmp} = icmp eq i64 %km_t1_{tmp}, 1\n"));
                s.push_str(&format!("  %km_n1_{tmp} = or i1 %km_f1_{tmp}, %km_i1_{tmp}\n"));
                s.push_str(&format!("  %km_ok_{tmp} = and i1 %km_n0_{tmp}, %km_n1_{tmp}\n"));
                s.push_str(&format!("  br i1 %km_ok_{tmp}, label %km_fast_{tmp}, label %km_slow_{tmp}\n"));
                s.push_str(&format!("km_fast_{tmp}:\n"));
                s.push_str(&format!("  %km_x0f_{tmp} = bitcast i64 %km_p0_{tmp} to double\n"));
                s.push_str(&format!("  %km_x0i_{tmp} = sitofp i64 %km_p0_{tmp} to double\n"));
                s.push_str(&format!("  %km_x0_{tmp} = select i1 %km_f0_{tmp}, double %km_x0f_{tmp}, double %km_x0i_{tmp}\n"));
                s.push_str(&format!("  %km_x1f_{tmp} = bitcast i64 %km_p1_{tmp} to double\n"));
                s.push_str(&format!("  %km_x1i_{tmp} = sitofp i64 %km_p1_{tmp} to double\n"));
                s.push_str(&format!("  %km_x1_{tmp} = select i1 %km_f1_{tmp}, double %km_x1f_{tmp}, double %km_x1i_{tmp}\n"));
                s.push_str(&format!("  %km_fr_{tmp} = call double {sym}(double %km_x0_{tmp}, double %km_x1_{tmp})\n"));
                s.push_str(&format!("  %km_rb_{tmp} = bitcast double %km_fr_{tmp} to i64\n"));
                s.push_str(&format!("  %km_rv_{tmp} = insertvalue %Value {{ i64 2, i64 0 }}, i64 %km_rb_{tmp}, 1\n"));
                s.push_str(&format!("  store %Value %km_rv_{tmp}, %Value* %reg_{}\n", dst.0));
                s.push_str(&format!("  br label %km_cont_{tmp}\n"));
                emit_slow_fallback(&mut s, &[a0, a1]);
                return Some(s);
            }
        }

        // 3-arg functions: clamp (all float, lo <= hi), lerp (all numeric)
        if args.len() == 3 && op == mop::CLAMP {
            let a0 = format!("%km_a0_{tmp}");
            let a1 = format!("%km_a1_{tmp}");
            let a2 = format!("%km_a2_{tmp}");
            s.push_str(&format!("  {a0} = load %Value, %Value* %reg_{}\n", args[0].0));
            s.push_str(&format!("  {a1} = load %Value, %Value* %reg_{}\n", args[1].0));
            s.push_str(&format!("  {a2} = load %Value, %Value* %reg_{}\n", args[2].0));
            s.push_str(&format!("  %km_t0_{tmp} = extractvalue %Value {a0}, 0\n"));
            s.push_str(&format!("  %km_t1_{tmp} = extractvalue %Value {a1}, 0\n"));
            s.push_str(&format!("  %km_t2_{tmp} = extractvalue %Value {a2}, 0\n"));
            s.push_str(&format!("  %km_f0_{tmp} = icmp eq i64 %km_t0_{tmp}, 2\n"));
            s.push_str(&format!("  %km_f1_{tmp} = icmp eq i64 %km_t1_{tmp}, 2\n"));
            s.push_str(&format!("  %km_f2_{tmp} = icmp eq i64 %km_t2_{tmp}, 2\n"));
            s.push_str(&format!("  %km_f01_{tmp} = and i1 %km_f0_{tmp}, %km_f1_{tmp}\n"));
            s.push_str(&format!("  %km_allf_{tmp} = and i1 %km_f01_{tmp}, %km_f2_{tmp}\n"));
            s.push_str(&format!("  br i1 %km_allf_{tmp}, label %km_chk_{tmp}, label %km_slow_{tmp}\n"));
            s.push_str(&format!("km_chk_{tmp}:\n"));
            s.push_str(&format!("  %km_p0_{tmp} = extractvalue %Value {a0}, 1\n"));
            s.push_str(&format!("  %km_p1_{tmp} = extractvalue %Value {a1}, 1\n"));
            s.push_str(&format!("  %km_p2_{tmp} = extractvalue %Value {a2}, 1\n"));
            s.push_str(&format!("  %km_x_{tmp} = bitcast i64 %km_p0_{tmp} to double\n"));
            s.push_str(&format!("  %km_lo_{tmp} = bitcast i64 %km_p1_{tmp} to double\n"));
            s.push_str(&format!("  %km_hi_{tmp} = bitcast i64 %km_p2_{tmp} to double\n"));
            s.push_str(&format!("  %km_ok_{tmp} = fcmp ole double %km_lo_{tmp}, %km_hi_{tmp}\n"));
            s.push_str(&format!("  br i1 %km_ok_{tmp}, label %km_fast_{tmp}, label %km_slow_{tmp}\n"));
            s.push_str(&format!("km_fast_{tmp}:\n"));
            s.push_str(&format!("  %km_lt_{tmp} = fcmp olt double %km_x_{tmp}, %km_lo_{tmp}\n"));
            s.push_str(&format!("  %km_c1_{tmp} = select i1 %km_lt_{tmp}, double %km_lo_{tmp}, double %km_x_{tmp}\n"));
            s.push_str(&format!("  %km_gt_{tmp} = fcmp ogt double %km_c1_{tmp}, %km_hi_{tmp}\n"));
            s.push_str(&format!("  %km_fr_{tmp} = select i1 %km_gt_{tmp}, double %km_hi_{tmp}, double %km_c1_{tmp}\n"));
            s.push_str(&format!("  %km_rb_{tmp} = bitcast double %km_fr_{tmp} to i64\n"));
            s.push_str(&format!("  %km_rv_{tmp} = insertvalue %Value {{ i64 2, i64 0 }}, i64 %km_rb_{tmp}, 1\n"));
            s.push_str(&format!("  store %Value %km_rv_{tmp}, %Value* %reg_{}\n", dst.0));
            s.push_str(&format!("  br label %km_cont_{tmp}\n"));
            emit_slow_fallback(&mut s, &[a0, a1, a2]);
            return Some(s);
        }

        if args.len() == 3 && op == mop::LERP {
            let a0 = format!("%km_a0_{tmp}");
            let a1 = format!("%km_a1_{tmp}");
            let a2 = format!("%km_a2_{tmp}");
            s.push_str(&format!("  {a0} = load %Value, %Value* %reg_{}\n", args[0].0));
            s.push_str(&format!("  {a1} = load %Value, %Value* %reg_{}\n", args[1].0));
            s.push_str(&format!("  {a2} = load %Value, %Value* %reg_{}\n", args[2].0));
            s.push_str(&format!("  %km_t0_{tmp} = extractvalue %Value {a0}, 0\n"));
            s.push_str(&format!("  %km_t1_{tmp} = extractvalue %Value {a1}, 0\n"));
            s.push_str(&format!("  %km_t2_{tmp} = extractvalue %Value {a2}, 0\n"));
            s.push_str(&format!("  %km_f0_{tmp} = icmp eq i64 %km_t0_{tmp}, 2\n"));
            s.push_str(&format!("  %km_f1_{tmp} = icmp eq i64 %km_t1_{tmp}, 2\n"));
            s.push_str(&format!("  %km_f2_{tmp} = icmp eq i64 %km_t2_{tmp}, 2\n"));
            s.push_str(&format!("  %km_f01_{tmp} = and i1 %km_f0_{tmp}, %km_f1_{tmp}\n"));
            s.push_str(&format!("  %km_allf_{tmp} = and i1 %km_f01_{tmp}, %km_f2_{tmp}\n"));
            s.push_str(&format!("  br i1 %km_allf_{tmp}, label %km_fast_{tmp}, label %km_slow_{tmp}\n"));
            s.push_str(&format!("km_fast_{tmp}:\n"));
            s.push_str(&format!("  %km_p0_{tmp} = extractvalue %Value {a0}, 1\n"));
            s.push_str(&format!("  %km_p1_{tmp} = extractvalue %Value {a1}, 1\n"));
            s.push_str(&format!("  %km_p2_{tmp} = extractvalue %Value {a2}, 1\n"));
            s.push_str(&format!("  %km_a_{tmp} = bitcast i64 %km_p0_{tmp} to double\n"));
            s.push_str(&format!("  %km_b_{tmp} = bitcast i64 %km_p1_{tmp} to double\n"));
            s.push_str(&format!("  %km_t_{tmp} = bitcast i64 %km_p2_{tmp} to double\n"));
            s.push_str(&format!("  %km_diff_{tmp} = fsub double %km_b_{tmp}, %km_a_{tmp}\n"));
            s.push_str(&format!("  %km_mul_{tmp} = fmul double %km_diff_{tmp}, %km_t_{tmp}\n"));
            s.push_str(&format!("  %km_fr_{tmp} = fadd double %km_a_{tmp}, %km_mul_{tmp}\n"));
            s.push_str(&format!("  %km_rb_{tmp} = bitcast double %km_fr_{tmp} to i64\n"));
            s.push_str(&format!("  %km_rv_{tmp} = insertvalue %Value {{ i64 2, i64 0 }}, i64 %km_rb_{tmp}, 1\n"));
            s.push_str(&format!("  store %Value %km_rv_{tmp}, %Value* %reg_{}\n", dst.0));
            s.push_str(&format!("  br label %km_cont_{tmp}\n"));
            emit_slow_fallback(&mut s, &[a0, a1, a2]);
            return Some(s);
        }

        None
    }

    fn emit_sdiv_guard(
        left: &str,
        right: &str,
        prefix: &str,
        unsafe_label: &str,
        safe_label: &str,
    ) -> String {
        format!(
            "  %{prefix}_zero = icmp eq i64 {right}, 0\n\
             \x20 %{prefix}_min = icmp eq i64 {left}, -9223372036854775808\n\
             \x20 %{prefix}_neg1 = icmp eq i64 {right}, -1\n\
             \x20 %{prefix}_ovf = and i1 %{prefix}_min, %{prefix}_neg1\n\
             \x20 %{prefix}_bad = or i1 %{prefix}_zero, %{prefix}_ovf\n\
             \x20 br i1 %{prefix}_bad, label %{unsafe_label}, label %{safe_label}\n"
        )
    }

    fn emit_error_check(&mut self) -> String {
        let tmp = self.fresh_id();
        format!(
            "  %ef_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 3\n\
             \x20 %ef_{tmp} = load i32, i32* %ef_ptr_{tmp}\n\
             \x20 %ef_set_{tmp} = icmp ne i32 %ef_{tmp}, 0\n\
             \x20 br i1 %ef_set_{tmp}, label %kria_err_exit, label %ef_ok_{tmp}\n\
             ef_ok_{tmp}:\n"
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_instruction(
        &mut self,
        func: &SsaFunction,
        inst: &SsaInstruction,
        constant_base: usize,
        bufs: &FuncBuffers,
        cap_id: &str,
        s: &mut String,
    ) {
        {
            match inst {
                SsaInstruction::Const { dst, idx } => {
                    let constant = func.constants.get(*idx as usize);
                    match constant {
                        Some(Value::Number(n)) => {
                            s.push_str(&format!(
                                "  store %Value {{ i64 1, i64 {} }}, %Value* %reg_{}\n",
                                n, dst.0
                            ));
                        }
                        Some(Value::Float(f)) => {
                            s.push_str(&format!(
                                "  store %Value {{ i64 2, i64 {} }}, %Value* %reg_{}\n",
                                f.to_bits(),
                                dst.0
                            ));
                        }
                        Some(Value::Boolean(b)) => {
                            let b_val = if *b { 1 } else { 0 };
                            s.push_str(&format!(
                                "  store %Value {{ i64 3, i64 {} }}, %Value* %reg_{}\n",
                                b_val, dst.0
                            ));
                        }
                        Some(Value::Null) => {
                            s.push_str(&format!(
                                "  store %Value {{ i64 0, i64 0 }}, %Value* %reg_{}\n",
                                dst.0
                            ));
                        }
                        _ => {
                            // Load from ctx constants
                            let tmp = self.fresh_id();
                            s.push_str(&format!(
                                "  %c_ptr_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 2\n"
                            ));
                            s.push_str(&format!(
                                "  %c_ptr_{tmp} = load %Value*, %Value** %c_ptr_ptr_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %c_slot_{tmp} = getelementptr %Value, %Value* %c_ptr_{tmp}, i32 {}\n",
                                constant_base + *idx as usize
                            ));
                            s.push_str(&format!(
                                "  %c_val_{tmp} = load %Value, %Value* %c_slot_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  store %Value %c_val_{tmp}, %Value* %reg_{}\n",
                                dst.0
                            ));
                        }
                    }
                }
                SsaInstruction::Null { dst } => {
                    s.push_str(&format!(
                        "  store %Value {{ i64 0, i64 0 }}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::LoadGlobal { dst, slot } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %g_ptr_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 0\n"
                    ));
                    s.push_str(&format!(
                        "  %g_ptr_{tmp} = load %Value*, %Value** %g_ptr_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %g_slot_{tmp} = getelementptr %Value, %Value* %g_ptr_{tmp}, i32 {}\n",
                        slot
                    ));
                    s.push_str(&format!(
                        "  %g_val_{tmp} = load %Value, %Value* %g_slot_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %g_val_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::StoreGlobal { slot, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %g_v_{tmp} = load %Value, %Value* %reg_{}\n",
                        value.0
                    ));
                    s.push_str(&format!(
                        "  %g_ptr_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 0\n"
                    ));
                    s.push_str(&format!(
                        "  %g_ptr_{tmp} = load %Value*, %Value** %g_ptr_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %g_slot_{tmp} = getelementptr %Value, %Value* %g_ptr_{tmp}, i32 {}\n",
                        slot
                    ));
                    s.push_str(&format!(
                        "  store %Value %g_v_{tmp}, %Value* %g_slot_{tmp}\n"
                    ));
                }
                SsaInstruction::LoadLocal { dst, slot } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %loc_{tmp} = load %Value, %Value* %local_{}\n",
                        slot
                    ));
                    s.push_str(&format!(
                        "  store %Value %loc_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::StoreLocal { slot, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %loc_v_{tmp} = load %Value, %Value* %reg_{}\n",
                        value.0
                    ));
                    s.push_str(&format!(
                        "  store %Value %loc_v_{tmp}, %Value* %local_{}\n",
                        slot
                    ));
                }
                SsaInstruction::Move { dst, src } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %mov_{tmp} = load %Value, %Value* %reg_{}\n",
                        src.0
                    ));
                    s.push_str(&format!(
                        "  store %Value %mov_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::Unary { dst, op, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %u_val_{tmp} = load %Value, %Value* %reg_{}\n",
                        value.0
                    ));
                    if matches!(op, crate::ast::UnaryOperator::Not) {
                        s.push_str(&format!(
                            "  %u_truthy_{tmp} = call i1 @kria_is_truthy(%Value %u_val_{tmp})\n"
                        ));
                        s.push_str(&format!("  %u_not_{tmp} = xor i1 %u_truthy_{tmp}, true\n"));
                        s.push_str(&format!("  %u_ext_{tmp} = zext i1 %u_not_{tmp} to i64\n"));
                        s.push_str(&format!(
                            "  store %Value {{ i64 3, i64 0 }}, %Value* %reg_{}\n",
                            dst.0
                        ));
                        s.push_str(&format!(
                            "  %u_res_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %u_ext_{tmp}, 1\n"
                        ));
                        s.push_str(&format!(
                            "  store %Value %u_res_{tmp}, %Value* %reg_{}\n",
                            dst.0
                        ));
                    }
                }
                SsaInstruction::BinaryInt {
                    dst,
                    op,
                    left,
                    right,
                } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %bi_l_{tmp} = load %Value, %Value* %reg_{}\n",
                        left.0
                    ));
                    s.push_str(&format!(
                        "  %bi_r_{tmp} = load %Value, %Value* %reg_{}\n",
                        right.0
                    ));
                    s.push_str(&format!(
                        "  %bi_lnum_{tmp} = extractvalue %Value %bi_l_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  %bi_rnum_{tmp} = extractvalue %Value %bi_r_{tmp}, 1\n"
                    ));

                    match op {
                        BinaryOperator::Add => {
                            s.push_str(&format!(
                                "  %bi_res_{tmp} = add i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %bi_res_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::Subtract => {
                            s.push_str(&format!(
                                "  %bi_res_{tmp} = sub i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %bi_res_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::Multiply => {
                            s.push_str(&format!(
                                "  %bi_res_{tmp} = mul i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %bi_res_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::Divide | BinaryOperator::Modulo => {
                            let is_mod = matches!(op, BinaryOperator::Modulo);
                            let llvm_op = if is_mod { "srem" } else { "sdiv" };
                            let op_code = if is_mod { 12 } else { 3 };
                            // `sdiv`/`srem` are UB for x / 0 and MIN / -1; the runtime handles those.
                            s.push_str(&Self::emit_sdiv_guard(
                                &format!("%bi_lnum_{tmp}"),
                                &format!("%bi_rnum_{tmp}"),
                                &format!("bi_d_{tmp}"),
                                &format!("bi_dslow_{tmp}"),
                                &format!("bi_dok_{tmp}"),
                            ));
                            s.push_str(&format!("bi_dok_{tmp}:\n"));
                            s.push_str(&format!(
                                "  %bi_res_{tmp} = {} i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n",
                                llvm_op
                            ));
                            s.push_str(&format!(
                                "  %bi_okval_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %bi_res_{tmp}, 1\n"
                            ));
                            s.push_str(&format!("  br label %bi_dcont_{tmp}\n"));
                            s.push_str(&format!("bi_dslow_{tmp}:\n"));
                            s.push_str(&format!(
                                "  %bi_dfn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 2\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_dfn_{tmp} = load %Value (%Context*, i32, %Value, %Value)*, %Value (%Context*, i32, %Value, %Value)** %bi_dfn_ptr_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_dres_{tmp} = call %Value %bi_dfn_{tmp}(%Context* %ctx, i32 {}, %Value %bi_l_{tmp}, %Value %bi_r_{tmp})\n",
                                op_code
                            ));
                            s.push_str(&format!("  br label %bi_dcont_{tmp}\n"));
                            s.push_str(&format!("bi_dcont_{tmp}:\n"));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = phi %Value [ %bi_okval_{tmp}, %bi_dok_{tmp} ], [ %bi_dres_{tmp}, %bi_dslow_{tmp} ]\n"
                            ));
                        }
                        BinaryOperator::Equals => {
                            s.push_str(&format!(
                                "  %bi_cmp_{tmp} = icmp eq i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_ext_{tmp} = zext i1 %bi_cmp_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %bi_ext_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::NotEquals => {
                            s.push_str(&format!(
                                "  %bi_cmp_{tmp} = icmp ne i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_ext_{tmp} = zext i1 %bi_cmp_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %bi_ext_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::GreaterThan => {
                            s.push_str(&format!(
                                "  %bi_cmp_{tmp} = icmp sgt i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_ext_{tmp} = zext i1 %bi_cmp_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %bi_ext_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::LessThan => {
                            s.push_str(&format!(
                                "  %bi_cmp_{tmp} = icmp slt i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_ext_{tmp} = zext i1 %bi_cmp_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %bi_ext_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::GreaterOrEqual => {
                            s.push_str(&format!(
                                "  %bi_cmp_{tmp} = icmp sge i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_ext_{tmp} = zext i1 %bi_cmp_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %bi_ext_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::LessOrEqual => {
                            s.push_str(&format!(
                                "  %bi_cmp_{tmp} = icmp sle i64 %bi_lnum_{tmp}, %bi_rnum_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_ext_{tmp} = zext i1 %bi_cmp_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %bi_ext_{tmp}, 1\n"
                            ));
                        }
                        BinaryOperator::And | BinaryOperator::Or => {
                            let bool_op = if matches!(op, BinaryOperator::And) { "and" } else { "or" };
                            s.push_str(&format!(
                                "  %bi_lt_{tmp} = call i1 @kria_is_truthy(%Value %bi_l_{tmp})\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_rt_{tmp} = call i1 @kria_is_truthy(%Value %bi_r_{tmp})\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_bool_{tmp} = {bool_op} i1 %bi_lt_{tmp}, %bi_rt_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_ext_{tmp} = zext i1 %bi_bool_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %bi_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %bi_ext_{tmp}, 1\n"
                            ));
                        }
                    }
                    s.push_str(&format!(
                        "  store %Value %bi_val_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::Binary {
                    dst,
                    op,
                    left,
                    right,
                } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %b_l_{tmp} = load %Value, %Value* %reg_{}\n",
                        left.0
                    ));
                    s.push_str(&format!(
                        "  %b_r_{tmp} = load %Value, %Value* %reg_{}\n",
                        right.0
                    ));

                    if matches!(op, BinaryOperator::And) {
                        s.push_str(&format!(
                            "  %b_lt_{tmp} = call i1 @kria_is_truthy(%Value %b_l_{tmp})\n"
                        ));
                        s.push_str(&format!(
                            "  %b_rt_{tmp} = call i1 @kria_is_truthy(%Value %b_r_{tmp})\n"
                        ));
                        s.push_str(&format!(
                            "  %b_and_{tmp} = and i1 %b_lt_{tmp}, %b_rt_{tmp}\n"
                        ));
                        s.push_str(&format!("  %b_ext_{tmp} = zext i1 %b_and_{tmp} to i64\n"));
                        s.push_str(&format!(
                            "  %b_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_ext_{tmp}, 1\n"
                        ));
                        s.push_str(&format!(
                            "  store %Value %b_val_{tmp}, %Value* %reg_{}\n",
                            dst.0
                        ));
                    } else if matches!(op, BinaryOperator::Or) {
                        s.push_str(&format!(
                            "  %b_lt_{tmp} = call i1 @kria_is_truthy(%Value %b_l_{tmp})\n"
                        ));
                        s.push_str(&format!(
                            "  %b_rt_{tmp} = call i1 @kria_is_truthy(%Value %b_r_{tmp})\n"
                        ));
                        s.push_str(&format!("  %b_or_{tmp} = or i1 %b_lt_{tmp}, %b_rt_{tmp}\n"));
                        s.push_str(&format!("  %b_ext_{tmp} = zext i1 %b_or_{tmp} to i64\n"));
                        s.push_str(&format!(
                            "  %b_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_ext_{tmp}, 1\n"
                        ));
                        s.push_str(&format!(
                            "  store %Value %b_val_{tmp}, %Value* %reg_{}\n",
                            dst.0
                        ));
                    } else {
                        // Check if both operands are integers (tag == 1)
                        s.push_str(&format!(
                            "  %b_lt_{tmp} = extractvalue %Value %b_l_{tmp}, 0\n"
                        ));
                        s.push_str(&format!(
                            "  %b_rt_{tmp} = extractvalue %Value %b_r_{tmp}, 0\n"
                        ));
                        s.push_str(&format!("  %b_li_{tmp} = icmp eq i64 %b_lt_{tmp}, 1\n"));
                        s.push_str(&format!("  %b_ri_{tmp} = icmp eq i64 %b_rt_{tmp}, 1\n"));
                        s.push_str(&format!(
                            "  %b_bi_{tmp} = and i1 %b_li_{tmp}, %b_ri_{tmp}\n"
                        ));
                        s.push_str(&format!(
                            "  %b_l_payload_check_{tmp} = extractvalue %Value %b_l_{tmp}, 1\n"
                        ));
                        s.push_str(&format!(
                            "  %b_r_payload_check_{tmp} = extractvalue %Value %b_r_{tmp}, 1\n"
                        ));

                        let cond_name = if matches!(op, BinaryOperator::Divide | BinaryOperator::Modulo) {
                            s.push_str(&format!(
                                "  %b_rn_{tmp} = extractvalue %Value %b_r_{tmp}, 1\n"
                            ));
                            s.push_str(&format!("  %b_rnz_{tmp} = icmp ne i64 %b_rn_{tmp}, 0\n"));
                            s.push_str(&format!(
                                "  %b_lmin_{tmp} = icmp eq i64 %b_l_payload_check_{tmp}, -9223372036854775808\n"
                            ));
                            s.push_str(&format!(
                                "  %b_rnegone_{tmp} = icmp eq i64 %b_rn_{tmp}, -1\n"
                            ));
                            s.push_str(&format!(
                                "  %b_div_overflow_{tmp} = and i1 %b_lmin_{tmp}, %b_rnegone_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %b_div_safe_{tmp} = xor i1 %b_div_overflow_{tmp}, true\n"
                            ));
                            s.push_str(&format!(
                                "  %b_int_div_safe_{tmp} = and i1 %b_rnz_{tmp}, %b_div_safe_{tmp}\n"
                            ));
                            s.push_str(&format!(
                                "  %b_cond_{tmp} = and i1 %b_bi_{tmp}, %b_int_div_safe_{tmp}\n"
                            ));
                            format!("%b_cond_{tmp}")
                        } else {
                            format!("%b_bi_{tmp}")
                        };

                        s.push_str(&format!(
                            "  br i1 {}, label %b_fast_{tmp}, label %b_check_float_{tmp}\n\n",
                            cond_name
                        ));

                        // Fast integer path
                        s.push_str(&format!("b_fast_{tmp}:\n"));
                        s.push_str(&format!(
                            "  %b_fl_{tmp} = extractvalue %Value %b_l_{tmp}, 1\n"
                        ));
                        s.push_str(&format!(
                            "  %b_fr_{tmp} = extractvalue %Value %b_r_{tmp}, 1\n"
                        ));

                        match op {
                            BinaryOperator::Add => {
                                s.push_str(&format!(
                                    "  %b_fres_{tmp} = add i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %b_fres_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::Subtract => {
                                s.push_str(&format!(
                                    "  %b_fres_{tmp} = sub i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %b_fres_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::Multiply => {
                                s.push_str(&format!(
                                    "  %b_fres_{tmp} = mul i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %b_fres_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::Divide | BinaryOperator::Modulo => {
                                let llvm_op = if matches!(op, BinaryOperator::Modulo) {
                                    "srem"
                                } else {
                                    "sdiv"
                                };
                                s.push_str(&Self::emit_sdiv_guard(
                                    &format!("%b_fl_{tmp}"),
                                    &format!("%b_fr_{tmp}"),
                                    &format!("b_d_{tmp}"),
                                    &format!("b_slow_{tmp}"),
                                    &format!("b_dok_{tmp}"),
                                ));
                                s.push_str(&format!("b_dok_{tmp}:\n"));
                                s.push_str(&format!(
                                    "  %b_fres_{tmp} = {} i64 %b_fl_{tmp}, %b_fr_{tmp}\n",
                                    llvm_op
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %b_fres_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::Equals => {
                                s.push_str(&format!(
                                    "  %b_fcmp_{tmp} = icmp eq i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fext_{tmp} = zext i1 %b_fcmp_{tmp} to i64\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_fext_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::NotEquals => {
                                s.push_str(&format!(
                                    "  %b_fcmp_{tmp} = icmp ne i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fext_{tmp} = zext i1 %b_fcmp_{tmp} to i64\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_fext_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::GreaterThan => {
                                s.push_str(&format!(
                                    "  %b_fcmp_{tmp} = icmp sgt i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fext_{tmp} = zext i1 %b_fcmp_{tmp} to i64\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_fext_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::LessThan => {
                                s.push_str(&format!(
                                    "  %b_fcmp_{tmp} = icmp slt i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fext_{tmp} = zext i1 %b_fcmp_{tmp} to i64\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_fext_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::GreaterOrEqual => {
                                s.push_str(&format!(
                                    "  %b_fcmp_{tmp} = icmp sge i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fext_{tmp} = zext i1 %b_fcmp_{tmp} to i64\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_fext_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::LessOrEqual => {
                                s.push_str(&format!(
                                    "  %b_fcmp_{tmp} = icmp sle i64 %b_fl_{tmp}, %b_fr_{tmp}\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fext_{tmp} = zext i1 %b_fcmp_{tmp} to i64\n"
                                ));
                                s.push_str(&format!(
                                    "  %b_fval_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_fext_{tmp}, 1\n"
                                ));
                            }
                            BinaryOperator::And | BinaryOperator::Or => unreachable!(),
                        }

                        s.push_str(&format!(
                            "  store %Value %b_fval_{tmp}, %Value* %reg_{}\n",
                            dst.0
                        ));
                        s.push_str(&format!("  br label %b_cont_{tmp}\n\n"));

                        s.push_str(&format!("b_check_float_{tmp}:\n"));
                        s.push_str(&format!(
                            "  %b_lfloat_tag_{tmp} = icmp eq i64 %b_lt_{tmp}, 2\n"
                        ));
                        s.push_str(&format!(
                            "  %b_rfloat_tag_{tmp} = icmp eq i64 %b_rt_{tmp}, 2\n"
                        ));
                        s.push_str(&format!(
                            "  %b_bf_{tmp} = and i1 %b_lfloat_tag_{tmp}, %b_rfloat_tag_{tmp}\n"
                        ));
                        let float_cond = if matches!(op, BinaryOperator::Divide | BinaryOperator::Modulo) {
                            s.push_str(&format!(
                                "  %b_fr_bits_check_{tmp} = extractvalue %Value %b_r_{tmp}, 1\n"
                            ));
                            s.push_str(&format!(
                                "  %b_fr_check_{tmp} = bitcast i64 %b_fr_bits_check_{tmp} to double\n"
                            ));
                            s.push_str(&format!(
                                "  %b_fr_zero_{tmp} = fcmp oeq double %b_fr_check_{tmp}, 0.0\n"
                            ));
                            s.push_str(&format!(
                                "  %b_fr_nonzero_{tmp} = xor i1 %b_fr_zero_{tmp}, true\n"
                            ));
                            s.push_str(&format!(
                                "  %b_float_div_safe_{tmp} = and i1 %b_bf_{tmp}, %b_fr_nonzero_{tmp}\n"
                            ));
                            format!("%b_float_div_safe_{tmp}")
                        } else {
                            format!("%b_bf_{tmp}")
                        };
                        s.push_str(&format!(
                            "  br i1 {}, label %b_fast_float_{tmp}, label %b_slow_{tmp}\n\n",
                            float_cond
                        ));
                        s.push_str(&format!("b_fast_float_{tmp}:\n"));
                        s.push_str(&format!(
                            "  %b_fl_bits_{tmp} = extractvalue %Value %b_l_{tmp}, 1\n"
                        ));
                        s.push_str(&format!(
                            "  %b_fr_bits_{tmp} = extractvalue %Value %b_r_{tmp}, 1\n"
                        ));
                        s.push_str(&format!(
                            "  %b_fl_float_{tmp} = bitcast i64 %b_fl_bits_{tmp} to double\n"
                        ));
                        s.push_str(&format!(
                            "  %b_fr_float_{tmp} = bitcast i64 %b_fr_bits_{tmp} to double\n"
                        ));
                        let float_comparison = match op {
                            BinaryOperator::Equals => Some("oeq"),
                            BinaryOperator::NotEquals => Some("une"),
                            BinaryOperator::GreaterThan => Some("ogt"),
                            BinaryOperator::LessThan => Some("olt"),
                            BinaryOperator::GreaterOrEqual => Some("oge"),
                            BinaryOperator::LessOrEqual => Some("ole"),
                            _ => None,
                        };
                        if let Some(predicate) = float_comparison {
                            s.push_str(&format!(
                                "  %b_float_cmp_{tmp} = fcmp {} double %b_fl_float_{tmp}, %b_fr_float_{tmp}\n",
                                predicate
                            ));
                            s.push_str(&format!(
                                "  %b_float_bool_{tmp} = zext i1 %b_float_cmp_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %b_float_val_{tmp} = insertvalue %Value {{ i64 3, i64 0 }}, i64 %b_float_bool_{tmp}, 1\n"
                            ));
                        } else {
                            let float_op = match op {
                                BinaryOperator::Add => "fadd",
                                BinaryOperator::Subtract => "fsub",
                                BinaryOperator::Multiply => "fmul",
                                BinaryOperator::Divide => "fdiv",
                                BinaryOperator::Modulo => "frem",
                                _ => unreachable!(),
                            };
                            s.push_str(&format!(
                                "  %b_float_res_{tmp} = {} double %b_fl_float_{tmp}, %b_fr_float_{tmp}\n",
                                float_op
                            ));
                            s.push_str(&format!(
                                "  %b_float_bits_{tmp} = bitcast double %b_float_res_{tmp} to i64\n"
                            ));
                            s.push_str(&format!(
                                "  %b_float_val_{tmp} = insertvalue %Value {{ i64 2, i64 0 }}, i64 %b_float_bits_{tmp}, 1\n"
                            ));
                        }
                        s.push_str(&format!(
                            "  store %Value %b_float_val_{tmp}, %Value* %reg_{}\n",
                            dst.0
                        ));
                        s.push_str(&format!("  br label %b_cont_{tmp}\n\n"));

                        // Slow fallback path
                        s.push_str(&format!("b_slow_{tmp}:\n"));
                        let op_code = match op {
                            BinaryOperator::Add => 0,
                            BinaryOperator::Subtract => 1,
                            BinaryOperator::Multiply => 2,
                            BinaryOperator::Divide => 3,
                            BinaryOperator::Modulo => 12,
                            BinaryOperator::Equals => 4,
                            BinaryOperator::NotEquals => 5,
                            BinaryOperator::GreaterThan => 6,
                            BinaryOperator::LessThan => 7,
                            BinaryOperator::GreaterOrEqual => 8,
                            BinaryOperator::LessOrEqual => 9,
                            BinaryOperator::And => 10,
                            BinaryOperator::Or => 11,
                        };
                        s.push_str(&format!(
                            "  %b_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 2\n"
                        ));
                        s.push_str(&format!(
                            "  %b_fn_{tmp} = load %Value (%Context*, i32, %Value, %Value)*, %Value (%Context*, i32, %Value, %Value)** %b_fn_ptr_{tmp}\n"
                        ));
                        s.push_str(&format!(
                            "  %b_res_{tmp} = call %Value %b_fn_{tmp}(%Context* %ctx, i32 {}, %Value %b_l_{tmp}, %Value %b_r_{tmp})\n",
                            op_code
                        ));
                        s.push_str(&format!(
                            "  store %Value %b_res_{tmp}, %Value* %reg_{}\n",
                            dst.0
                        ));
                        s.push_str(&format!("  br label %b_cont_{tmp}\n\n"));

                        // Continuation block
                        s.push_str(&format!("b_cont_{tmp}:\n"));
                    }
                }
                SsaInstruction::Print { values } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %p_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 0\n"
                    ));
                    s.push_str(&format!(
                        "  %p_fn_{tmp} = load void (%Context*, %Value*, i32)*, void (%Context*, %Value*, i32)** %p_fn_ptr_{tmp}\n"
                    ));
                    if values.is_empty() {
                        s.push_str(&format!(
                            "  call void %p_fn_{tmp}(%Context* %ctx, %Value* null, i32 0)\n"
                        ));
                    } else {
                        let count = values.len();
                        s.push_str(&format!(
                            "  %p_arr_{tmp} = alloca %Value, i32 {}\n",
                            count
                        ));
                        for (i, val) in values.iter().enumerate() {
                            s.push_str(&format!(
                                "  %p_val_{tmp}_{i} = load %Value, %Value* %reg_{}\n",
                                val.0
                            ));
                            s.push_str(&format!(
                                "  %p_slot_{tmp}_{i} = getelementptr %Value, %Value* %p_arr_{tmp}, i32 {i}\n"
                            ));
                            s.push_str(&format!(
                                "  store %Value %p_val_{tmp}_{i}, %Value* %p_slot_{tmp}_{i}\n"
                            ));
                        }
                        s.push_str(&format!(
                            "  call void %p_fn_{tmp}(%Context* %ctx, %Value* %p_arr_{tmp}, i32 {})\n",
                            count
                        ));
                    }
                }
                SsaInstruction::Input {
                    dst,
                    prompt,
                    type_mask,
                } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %in_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 1\n"
                    ));
                    s.push_str(&format!(
                        "  %in_fn_{tmp} = load %Value (%Context*, %Value, i8)*, %Value (%Context*, %Value, i8)** %in_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %in_pr_{tmp} = load %Value, %Value* %reg_{}\n",
                        prompt.0
                    ));
                    s.push_str(&format!(
                        "  %in_res_{tmp} = call %Value %in_fn_{tmp}(%Context* %ctx, %Value %in_pr_{tmp}, i8 {})\n",
                        type_mask
                    ));
                    s.push_str(&format!(
                        "  store %Value %in_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::CallDirect {
                    dst,
                    function_index,
                    args,
                } => {
                    let tmp = self.fresh_id();
                    let mut arg_strs = Vec::new();
                    for (ai, arg) in args.iter().enumerate() {
                        s.push_str(&format!(
                            "  %cd_a_{}_{} = load %Value, %Value* %reg_{}\n",
                            tmp, ai, arg.0
                        ));
                        arg_strs.push(format!("%Value %cd_a_{}_{}", tmp, ai));
                    }
                    let args_joined = if arg_strs.is_empty() {
                        String::new()
                    } else {
                        format!(", {}", arg_strs.join(", "))
                    };
                    s.push_str(&format!(
                        "  %cd_res_{tmp} = call %Value @kria_func_direct_{}(%Context* %ctx, %Runtime* %rt, i64 0{})\n",
                        function_index, args_joined
                    ));
                    s.push_str(&format!(
                        "  store %Value %cd_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::Call { dst, callee, args } => {
                    let tmp = self.fresh_id();
                    let num_args = args.len();
                    for (ai, arg) in args.iter().enumerate() {
                        s.push_str(&format!(
                            "  %c_a_{}_{} = load %Value, %Value* %reg_{}\n",
                            tmp, ai, arg.0
                        ));
                        s.push_str(&format!(
                            "  %c_sl_{}_{} = getelementptr [{} x %Value], [{} x %Value]* %call_args_buf, i32 0, i32 {}\n",
                            tmp, ai, bufs.max_call_args, bufs.max_call_args, ai
                        ));
                        s.push_str(&format!(
                            "  store %Value %c_a_{}_{}, %Value* %c_sl_{}_{}\n",
                            tmp, ai, tmp, ai
                        ));
                    }
                    s.push_str(&format!(
                        "  %c_callee_{tmp} = load %Value, %Value* %reg_{}\n",
                        callee.0
                    ));
                    s.push_str(&format!(
                        "  %c_raw_args_{tmp} = getelementptr [{} x %Value], [{} x %Value]* %call_args_buf, i32 0, i32 0\n",
                        bufs.max_call_args, bufs.max_call_args
                    ));
                    s.push_str(&format!(
                        "  %c_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 23\n"
                    ));
                    s.push_str(&format!(
                        "  %c_fn_{tmp} = load %Value (%Context*, %Runtime*, %Value, %Value*, i32)*, %Value (%Context*, %Runtime*, %Value, %Value*, i32)** %c_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %c_res_{tmp} = call %Value %c_fn_{tmp}(%Context* %ctx, %Runtime* %rt, %Value %c_callee_{tmp}, %Value* %c_raw_args_{tmp}, i32 {})\n",
                        num_args
                    ));
                    s.push_str(&format!(
                        "  store %Value %c_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::MakeClosure {
                    dst,
                    function,
                    captures,
                } => {
                    let tmp = self.fresh_id();
                    let count = captures.len();
                    for (ci, cap) in captures.iter().enumerate() {
                        let (kind_val, llvm_val_str) = match cap {
                            CaptureKind::Local(slot) => {
                                let local_tmp = self.fresh_id();
                                s.push_str(&format!(
                                    "  %mc_loc_{local_tmp} = load %Value, %Value* %local_{}\n",
                                    slot
                                ));
                                (0u8, format!("%Value %mc_loc_{local_tmp}"))
                            }
                            CaptureKind::Upvalue(slot) => {
                                (1u8, format!("%Value {{ i64 0, i64 {} }}", slot))
                            }
                        };
                        s.push_str(&format!(
                            "  %mc_c_sl_{}_{} = getelementptr [{} x %Value], [{} x %Value]* %mc_caps_buf, i32 0, i32 {}\n",
                            tmp, ci, bufs.max_closure_caps, bufs.max_closure_caps, ci
                        ));
                        s.push_str(&format!(
                            "  store {} , %Value* %mc_c_sl_{}_{}\n",
                            llvm_val_str, tmp, ci
                        ));
                        s.push_str(&format!(
                            "  %mc_k_sl_{}_{} = getelementptr [{} x i8], [{} x i8]* %mc_kinds_buf, i32 0, i32 {}\n",
                            tmp, ci, bufs.max_closure_caps, bufs.max_closure_caps, ci
                        ));
                        s.push_str(&format!(
                            "  store i8 {}, i8* %mc_k_sl_{}_{}\n",
                            kind_val, tmp, ci
                        ));
                    }
                    s.push_str(&format!(
                        "  %mc_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 22\n"
                    ));
                    s.push_str(&format!(
                        "  %mc_fn_{tmp} = load %Value (%Context*, i32, %Value*, i8*, i32, i64)*, %Value (%Context*, i32, %Value*, i8*, i32, i64)** %mc_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %mc_raw_c_{tmp} = getelementptr [{} x %Value], [{} x %Value]* %mc_caps_buf, i32 0, i32 0\n",
                        bufs.max_closure_caps, bufs.max_closure_caps
                    ));
                    s.push_str(&format!(
                        "  %mc_raw_k_{tmp} = getelementptr [{} x i8], [{} x i8]* %mc_kinds_buf, i32 0, i32 0\n",
                        bufs.max_closure_caps, bufs.max_closure_caps
                    ));
                    s.push_str(&format!(
                        "  %mc_res_{tmp} = call %Value %mc_fn_{tmp}(%Context* %ctx, i32 {}, %Value* %mc_raw_c_{tmp}, i8* %mc_raw_k_{tmp}, i32 {}, i64 {})\n",
                        function, count, cap_id
                    ));
                    s.push_str(&format!(
                        "  store %Value %mc_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::LoadUpvalue { dst, slot } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %lu_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 24\n"
                    ));
                    s.push_str(&format!(
                        "  %lu_fn_{tmp} = load %Value (%Context*, i64, i32)*, %Value (%Context*, i64, i32)** %lu_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %lu_res_{tmp} = call %Value %lu_fn_{tmp}(%Context* %ctx, i64 {}, i32 {})\n",
                        cap_id, slot
                    ));
                    s.push_str(&format!(
                        "  store %Value %lu_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::StoreUpvalue { slot, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %su_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 25\n"
                    ));
                    s.push_str(&format!(
                        "  %su_fn_{tmp} = load void (%Context*, i64, i32, %Value*)*, void (%Context*, i64, i32, %Value*)** %su_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  call void %su_fn_{tmp}(%Context* %ctx, i64 {}, i32 {}, %Value* %reg_{})\n",
                        cap_id, slot, value.0
                    ));
                }
                SsaInstruction::BuildArray {
                    dst,
                    elements,
                    mutable,
                } => {
                    let tmp = self.fresh_id();
                    let count = elements.len();
                    for (ei, elem) in elements.iter().enumerate() {
                        s.push_str(&format!(
                            "  %ba_e_{}_{} = load %Value, %Value* %reg_{}\n",
                            tmp, ei, elem.0
                        ));
                        s.push_str(&format!(
                            "  %ba_sl_{}_{} = getelementptr [{} x %Value], [{} x %Value]* %ba_buf, i32 0, i32 {}\n",
                            tmp, ei, bufs.max_array_elems, bufs.max_array_elems, ei
                        ));
                        s.push_str(&format!(
                            "  store %Value %ba_e_{}_{}, %Value* %ba_sl_{}_{}\n",
                            tmp, ei, tmp, ei
                        ));
                    }
                    s.push_str(&format!(
                        "  %ba_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 4\n"
                    ));
                    s.push_str(&format!(
                        "  %ba_fn_{tmp} = load %Value (%Context*, %Value*, i32, i32)*, %Value (%Context*, %Value*, i32, i32)** %ba_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ba_raw_{tmp} = getelementptr [{} x %Value], [{} x %Value]* %ba_buf, i32 0, i32 0\n",
                        bufs.max_array_elems, bufs.max_array_elems
                    ));
                    let mut_flag = if *mutable { 1 } else { 0 };
                    s.push_str(&format!(
                        "  %ba_res_{tmp} = call %Value %ba_fn_{tmp}(%Context* %ctx, %Value* %ba_raw_{tmp}, i32 {}, i32 {})\n",
                        count, mut_flag
                    ));
                    s.push_str(&format!(
                        "  store %Value %ba_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::BuildObject { dst, fields } => {
                    let tmp = self.fresh_id();
                    let count = fields.len();
                    for (fi, (k, val)) in fields.iter().enumerate() {
                        let str_idx = self.intern_string(k);
                        let k_len = k.len();
                        s.push_str(&format!(
                            "  %bo_k_sl_{fi}_{tmp} = getelementptr [{} x i8*], [{} x i8*]* %bo_k_buf, i32 0, i32 {}\n",
                            bufs.max_obj_fields, bufs.max_obj_fields, fi
                        ));
                        s.push_str(&format!(
                            "  %bo_str_raw_{fi}_{tmp} = getelementptr inbounds [{} x i8], [{} x i8]* @kria_str_{}, i32 0, i32 0\n",
                            k_len, k_len, str_idx
                        ));
                        s.push_str(&format!(
                            "  store i8* %bo_str_raw_{fi}_{tmp}, i8** %bo_k_sl_{fi}_{tmp}\n"
                        ));

                        s.push_str(&format!(
                            "  %bo_l_sl_{fi}_{tmp} = getelementptr [{} x i32], [{} x i32]* %bo_l_buf, i32 0, i32 {}\n",
                            bufs.max_obj_fields, bufs.max_obj_fields, fi
                        ));
                        s.push_str(&format!(
                            "  store i32 {}, i32* %bo_l_sl_{fi}_{tmp}\n",
                            k_len
                        ));

                        s.push_str(&format!(
                            "  %bo_fv_{fi}_{tmp} = load %Value, %Value* %reg_{}\n",
                            val.0
                        ));
                        s.push_str(&format!(
                            "  %bo_v_sl_{fi}_{tmp} = getelementptr [{} x %Value], [{} x %Value]* %bo_v_buf, i32 0, i32 {}\n",
                            bufs.max_obj_fields, bufs.max_obj_fields, fi
                        ));
                        s.push_str(&format!(
                            "  store %Value %bo_fv_{fi}_{tmp}, %Value* %bo_v_sl_{fi}_{tmp}\n"
                        ));
                    }
                    s.push_str(&format!(
                        "  %bo_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 5\n"
                    ));
                    s.push_str(&format!(
                        "  %bo_fn_{tmp} = load %Value (%Context*, i8**, i32*, %Value*, i32)*, %Value (%Context*, i8**, i32*, %Value*, i32)** %bo_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %bo_raw_k_{tmp} = getelementptr [{} x i8*], [{} x i8*]* %bo_k_buf, i32 0, i32 0\n",
                        bufs.max_obj_fields, bufs.max_obj_fields
                    ));
                    s.push_str(&format!(
                        "  %bo_raw_l_{tmp} = getelementptr [{} x i32], [{} x i32]* %bo_l_buf, i32 0, i32 0\n",
                        bufs.max_obj_fields, bufs.max_obj_fields
                    ));
                    s.push_str(&format!(
                        "  %bo_raw_v_{tmp} = getelementptr [{} x %Value], [{} x %Value]* %bo_v_buf, i32 0, i32 0\n",
                        bufs.max_obj_fields, bufs.max_obj_fields
                    ));
                    s.push_str(&format!(
                        "  %bo_res_{tmp} = call %Value %bo_fn_{tmp}(%Context* %ctx, i8** %bo_raw_k_{tmp}, i32* %bo_raw_l_{tmp}, %Value* %bo_raw_v_{tmp}, i32 {})\n",
                        count
                    ));
                    s.push_str(&format!(
                        "  store %Value %bo_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::IndexGet { dst, object, index } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %ig_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %ig_i_{tmp} = load %Value, %Value* %reg_{}\n",
                        index.0
                    ));
                    s.push_str(&format!(
                        "  %ig_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 6\n"
                    ));
                    s.push_str(&format!(
                        "  %ig_fn_{tmp} = load %Value (%Context*, %Value, %Value)*, %Value (%Context*, %Value, %Value)** %ig_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ig_res_{tmp} = call %Value %ig_fn_{tmp}(%Context* %ctx, %Value %ig_o_{tmp}, %Value %ig_i_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %ig_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::IndexSet {
                    object,
                    index,
                    value,
                } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %is_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %is_i_{tmp} = load %Value, %Value* %reg_{}\n",
                        index.0
                    ));
                    s.push_str(&format!(
                        "  %is_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 7\n"
                    ));
                    s.push_str(&format!(
                        "  %is_fn_{tmp} = load void (%Context*, %Value, %Value, %Value*)*, void (%Context*, %Value, %Value, %Value*)** %is_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  call void %is_fn_{tmp}(%Context* %ctx, %Value %is_o_{tmp}, %Value %is_i_{tmp}, %Value* %reg_{})\n",
                        value.0
                    ));
                }
                SsaInstruction::PropertyGet {
                    dst,
                    object,
                    member,
                } => {
                    let tmp = self.fresh_id();
                    let str_idx = self.intern_string(member);
                    let len = member.len();
                    s.push_str(&format!(
                        "  %pg_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %pg_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 8\n"
                    ));
                    s.push_str(&format!(
                        "  %pg_fn_{tmp} = load %Value (%Context*, %Value, i32, i8*, i32)*, %Value (%Context*, %Value, i32, i8*, i32)** %pg_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %pg_m_raw_{tmp} = getelementptr inbounds [{} x i8], [{} x i8]* @kria_str_{}, i32 0, i32 0\n",
                        len, len, str_idx
                    ));
                    s.push_str(&format!(
                        "  %pg_res_{tmp} = call %Value %pg_fn_{tmp}(%Context* %ctx, %Value %pg_o_{tmp}, i32 {}, i8* %pg_m_raw_{tmp}, i32 {})\n",
                        tmp, len
                    ));
                    s.push_str(&format!(
                        "  store %Value %pg_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::PropertySet {
                    object,
                    member,
                    value,
                } => {
                    let tmp = self.fresh_id();
                    let str_idx = self.intern_string(member);
                    let len = member.len();
                    s.push_str(&format!(
                        "  %ps_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %ps_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 9\n"
                    ));
                    s.push_str(&format!(
                        "  %ps_fn_{tmp} = load void (%Context*, %Value, i32, i8*, i32, %Value*)*, void (%Context*, %Value, i32, i8*, i32, %Value*)** %ps_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ps_m_raw_{tmp} = getelementptr inbounds [{} x i8], [{} x i8]* @kria_str_{}, i32 0, i32 0\n",
                        len, len, str_idx
                    ));
                    s.push_str(&format!(
                        "  call void %ps_fn_{tmp}(%Context* %ctx, %Value %ps_o_{tmp}, i32 {}, i8* %ps_m_raw_{tmp}, i32 {}, %Value* %reg_{})\n",
                        tmp, len, value.0
                    ));
                }
                SsaInstruction::ArrayLen { dst, object } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %al_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %al_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 10\n"
                    ));
                    s.push_str(&format!(
                        "  %al_fn_{tmp} = load %Value (%Context*, %Value)*, %Value (%Context*, %Value)** %al_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %al_res_{tmp} = call %Value %al_fn_{tmp}(%Context* %ctx, %Value %al_o_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %al_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::ArrayPush { object, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %ap_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %ap_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 11\n"
                    ));
                    s.push_str(&format!(
                        "  %ap_fn_{tmp} = load void (%Context*, %Value, %Value*)*, void (%Context*, %Value, %Value*)** %ap_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  call void %ap_fn_{tmp}(%Context* %ctx, %Value %ap_o_{tmp}, %Value* %reg_{})\n",
                        value.0
                    ));
                }
                SsaInstruction::ArrayPop { dst, object } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %pop_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %pop_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 12\n"
                    ));
                    s.push_str(&format!(
                        "  %pop_fn_{tmp} = load %Value (%Context*, %Value)*, %Value (%Context*, %Value)** %pop_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %pop_res_{tmp} = call %Value %pop_fn_{tmp}(%Context* %ctx, %Value %pop_o_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %pop_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::ObjectKeys { dst, object } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %ok_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %ok_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 13\n"
                    ));
                    s.push_str(&format!(
                        "  %ok_fn_{tmp} = load %Value (%Context*, %Value)*, %Value (%Context*, %Value)** %ok_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ok_res_{tmp} = call %Value %ok_fn_{tmp}(%Context* %ctx, %Value %ok_o_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %ok_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::ObjectDelete { object, member } => {
                    let tmp = self.fresh_id();
                    let str_idx = self.intern_string(member);
                    let len = member.len();
                    s.push_str(&format!(
                        "  %od_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %od_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 14\n"
                    ));
                    s.push_str(&format!(
                        "  %od_fn_{tmp} = load void (%Context*, %Value, i8*, i32)*, void (%Context*, %Value, i8*, i32)** %od_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %od_m_raw_{tmp} = getelementptr inbounds [{} x i8], [{} x i8]* @kria_str_{}, i32 0, i32 0\n",
                        len, len, str_idx
                    ));
                    s.push_str(&format!(
                        "  call void %od_fn_{tmp}(%Context* %ctx, %Value %od_o_{tmp}, i8* %od_m_raw_{tmp}, i32 {})\n",
                        len
                    ));
                }
                SsaInstruction::ObjectDeleteKey { object, key } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %odk_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %odk_k_{tmp} = load %Value, %Value* %reg_{}\n",
                        key.0
                    ));
                    s.push_str(&format!(
                        "  %odk_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 15\n"
                    ));
                    s.push_str(&format!(
                        "  %odk_fn_{tmp} = load void (%Context*, %Value, %Value)*, void (%Context*, %Value, %Value)** %odk_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  call void %odk_fn_{tmp}(%Context* %ctx, %Value %odk_o_{tmp}, %Value %odk_k_{tmp})\n"
                    ));
                }
                SsaInstruction::IsArray { dst, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %ia_v_{tmp} = load %Value, %Value* %reg_{}\n",
                        value.0
                    ));
                    s.push_str(&format!(
                        "  %ia_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 16\n"
                    ));
                    s.push_str(&format!(
                        "  %ia_fn_{tmp} = load %Value (%Context*, %Value)*, %Value (%Context*, %Value)** %ia_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ia_res_{tmp} = call %Value %ia_fn_{tmp}(%Context* %ctx, %Value %ia_v_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %ia_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::IsObject { dst, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %io_v_{tmp} = load %Value, %Value* %reg_{}\n",
                        value.0
                    ));
                    s.push_str(&format!(
                        "  %io_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 17\n"
                    ));
                    s.push_str(&format!(
                        "  %io_fn_{tmp} = load %Value (%Context*, %Value)*, %Value (%Context*, %Value)** %io_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %io_res_{tmp} = call %Value %io_fn_{tmp}(%Context* %ctx, %Value %io_v_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %io_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::MemberLength { dst, object } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %ml_o_{tmp} = load %Value, %Value* %reg_{}\n",
                        object.0
                    ));
                    s.push_str(&format!(
                        "  %ml_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 18\n"
                    ));
                    s.push_str(&format!(
                        "  %ml_fn_{tmp} = load %Value (%Context*, %Value)*, %Value (%Context*, %Value)** %ml_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ml_res_{tmp} = call %Value %ml_fn_{tmp}(%Context* %ctx, %Value %ml_o_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %ml_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::Type { dst, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %t_v_{tmp} = load %Value, %Value* %reg_{}\n",
                        value.0
                    ));
                    s.push_str(&format!(
                        "  %t_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 19\n"
                    ));
                    s.push_str(&format!(
                        "  %t_fn_{tmp} = load %Value (%Context*, %Value)*, %Value (%Context*, %Value)** %t_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %t_res_{tmp} = call %Value %t_fn_{tmp}(%Context* %ctx, %Value %t_v_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %t_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::Convert { dst, kind, value } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %cv_v_{tmp} = load %Value, %Value* %reg_{}\n",
                        value.0
                    ));
                    s.push_str(&format!(
                        "  %cv_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 28\n"
                    ));
                    s.push_str(&format!(
                        "  %cv_fn_{tmp} = load %Value (%Context*, i8, %Value)*, %Value (%Context*, i8, %Value)** %cv_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %cv_res_{tmp} = call %Value %cv_fn_{tmp}(%Context* %ctx, i8 {}, %Value %cv_v_{tmp})\n",
                        kind
                    ));
                    s.push_str(&format!(
                        "  store %Value %cv_res_{tmp}, %Value* %reg_{}\n",
                        dst.0
                    ));
                }
                SsaInstruction::KslCall {
                    dst,
                    module,
                    op,
                    args,
                } => {
                    let inline_ir = if *module == crate::ksl::KslModule::Math as u16 {
                        self.emit_ksl_math_fast_path(*dst, *op, args, bufs.max_call_args)
                    } else {
                        None
                    };
                    if let Some(ir) = inline_ir {
                        s.push_str(&ir);
                    } else {
                        let tmp = self.fresh_id();
                        for (ai, arg) in args.iter().enumerate() {
                            s.push_str(&format!(
                                "  %ksl_a_{}_{} = load %Value, %Value* %reg_{}\n",
                                tmp, ai, arg.0
                            ));
                            s.push_str(&format!(
                                "  %ksl_sl_{}_{} = getelementptr [{} x %Value], [{} x %Value]* %call_args_buf, i32 0, i32 {}\n",
                                tmp, ai, bufs.max_call_args, bufs.max_call_args, ai
                            ));
                            s.push_str(&format!(
                                "  store %Value %ksl_a_{}_{}, %Value* %ksl_sl_{}_{}\n",
                                tmp, ai, tmp, ai
                            ));
                        }
                        s.push_str(&format!(
                            "  %ksl_args_ptr_{tmp} = getelementptr [{} x %Value], [{} x %Value]* %call_args_buf, i32 0, i32 0\n",
                            bufs.max_call_args, bufs.max_call_args
                        ));
                        s.push_str(&format!(
                            "  %ksl_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 20\n"
                        ));
                        s.push_str(&format!(
                            "  %ksl_fn_{tmp} = load %Value (%Context*, i16, i16, %Value*, i32)*, %Value (%Context*, i16, i16, %Value*, i32)** %ksl_fn_ptr_{tmp}\n"
                        ));
                        s.push_str(&format!(
                            "  %ksl_res_{tmp} = call %Value %ksl_fn_{tmp}(%Context* %ctx, i16 {}, i16 {}, %Value* %ksl_args_ptr_{tmp}, i32 {})\n",
                            module,
                            op,
                            args.len()
                        ));
                        s.push_str(&format!(
                            "  store %Value %ksl_res_{tmp}, %Value* %reg_{}\n",
                            dst.0
                        ));
                    }
                }
                SsaInstruction::AddGlobal { slot, delta } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %ag_g_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 0\n"
                    ));
                    s.push_str(&format!(
                        "  %ag_g_{tmp} = load %Value*, %Value** %ag_g_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ag_sl_{tmp} = getelementptr %Value, %Value* %ag_g_{tmp}, i32 {}\n",
                        slot
                    ));
                    s.push_str(&format!(
                        "  %ag_v_{tmp} = load %Value, %Value* %ag_sl_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ag_tag_{tmp} = extractvalue %Value %ag_v_{tmp}, 0\n"
                    ));
                    s.push_str(&format!(
                        "  %ag_is_int_{tmp} = icmp eq i64 %ag_tag_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  br i1 %ag_is_int_{tmp}, label %ag_fast_{tmp}, label %ag_slow_{tmp}\n"
                    ));
                    s.push_str(&format!("ag_fast_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %ag_num_{tmp} = extractvalue %Value %ag_v_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  %ag_next_{tmp} = add i64 %ag_num_{tmp}, {}\n",
                        delta
                    ));
                    s.push_str(&format!(
                        "  %ag_new_v_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %ag_next_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %ag_new_v_{tmp}, %Value* %ag_sl_{tmp}\n"
                    ));
                    s.push_str(&format!("  br label %ag_done_{tmp}\n"));
                    s.push_str(&format!("ag_slow_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %ag_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 2\n"
                    ));
                    s.push_str(&format!(
                        "  %ag_fn_{tmp} = load %Value (%Context*, i32, %Value, %Value)*, %Value (%Context*, i32, %Value, %Value)** %ag_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %ag_delta_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 {}, 1\n",
                        delta
                    ));
                    s.push_str(&format!(
                        "  %ag_slow_v_{tmp} = call %Value %ag_fn_{tmp}(%Context* %ctx, i32 0, %Value %ag_v_{tmp}, %Value %ag_delta_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %ag_slow_v_{tmp}, %Value* %ag_sl_{tmp}\n"
                    ));
                    s.push_str(&format!("  br label %ag_done_{tmp}\n"));
                    s.push_str(&format!("ag_done_{tmp}:\n"));
                }
                SsaInstruction::AddLocal { slot, delta } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!(
                        "  %al_v_{tmp} = load %Value, %Value* %local_{}\n",
                        slot
                    ));
                    s.push_str(&format!(
                        "  %al_tag_{tmp} = extractvalue %Value %al_v_{tmp}, 0\n"
                    ));
                    s.push_str(&format!(
                        "  %al_is_int_{tmp} = icmp eq i64 %al_tag_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  br i1 %al_is_int_{tmp}, label %al_fast_{tmp}, label %al_slow_{tmp}\n"
                    ));
                    s.push_str(&format!("al_fast_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %al_num_{tmp} = extractvalue %Value %al_v_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  %al_next_{tmp} = add i64 %al_num_{tmp}, {}\n",
                        delta
                    ));
                    s.push_str(&format!(
                        "  %al_new_v_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %al_next_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %al_new_v_{tmp}, %Value* %local_{}\n",
                        slot
                    ));
                    s.push_str(&format!("  br label %al_done_{tmp}\n"));
                    s.push_str(&format!("al_slow_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %al_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 2\n"
                    ));
                    s.push_str(&format!(
                        "  %al_fn_{tmp} = load %Value (%Context*, i32, %Value, %Value)*, %Value (%Context*, i32, %Value, %Value)** %al_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %al_delta_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 {}, 1\n",
                        delta
                    ));
                    s.push_str(&format!(
                        "  %al_slow_v_{tmp} = call %Value %al_fn_{tmp}(%Context* %ctx, i32 0, %Value %al_v_{tmp}, %Value %al_delta_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  store %Value %al_slow_v_{tmp}, %Value* %local_{}\n",
                        slot
                    ));
                    s.push_str(&format!("  br label %al_done_{tmp}\n"));
                    s.push_str(&format!("al_done_{tmp}:\n"));
                }
                SsaInstruction::AppendStringGlobal { slot, suffix } => {
                    let tmp = self.fresh_id();
                    let str_idx = self.intern_string(suffix);
                    let len = suffix.len();
                    s.push_str(&format!(
                        "  %as_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 21\n"
                    ));
                    s.push_str(&format!(
                        "  %as_fn_{tmp} = load void (%Context*, i32, i8*, i32)*, void (%Context*, i32, i8*, i32)** %as_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %as_s_raw_{tmp} = getelementptr inbounds [{} x i8], [{} x i8]* @kria_str_{}, i32 0, i32 0\n",
                        len, len, str_idx
                    ));
                    s.push_str(&format!(
                        "  call void %as_fn_{tmp}(%Context* %ctx, i32 {}, i8* %as_s_raw_{tmp}, i32 {})\n",
                        slot, len
                    ));
                }
                SsaInstruction::LoopIncLess {
                    slot,
                    limit,
                    step,
                    local,
                } => {
                    let tmp = self.fresh_id();
                    s.push_str(&format!("  br label %loop_inc_cond_{tmp}\n"));
                    s.push_str(&format!("loop_inc_cond_{tmp}:\n"));
                    if *local {
                        s.push_str(&format!(
                            "  %lic_cur_{tmp} = load %Value, %Value* %local_{}\n",
                            slot
                        ));
                    } else {
                        s.push_str(&format!(
                            "  %lic_g_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 0\n"
                        ));
                        s.push_str(&format!(
                            "  %lic_g_{tmp} = load %Value*, %Value** %lic_g_ptr_{tmp}\n"
                        ));
                        s.push_str(&format!(
                            "  %lic_sl_{tmp} = getelementptr %Value, %Value* %lic_g_{tmp}, i32 {}\n",
                            slot
                        ));
                        s.push_str(&format!(
                            "  %lic_cur_{tmp} = load %Value, %Value* %lic_sl_{tmp}\n"
                        ));
                    }
                    s.push_str(&format!(
                        "  %lic_tag_{tmp} = extractvalue %Value %lic_cur_{tmp}, 0\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_is_int_{tmp} = icmp eq i64 %lic_tag_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  br i1 %lic_is_int_{tmp}, label %loop_inc_fast_{tmp}, label %loop_inc_slow_{tmp}\n"
                    ));

                    s.push_str(&format!("loop_inc_fast_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %lic_num_{tmp} = extractvalue %Value %lic_cur_{tmp}, 1\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_cmp_{tmp} = icmp slt i64 %lic_num_{tmp}, {}\n",
                        limit
                    ));
                    s.push_str(&format!(
                        "  br i1 %lic_cmp_{tmp}, label %loop_inc_body_{tmp}, label %loop_inc_exit_{tmp}\n"
                    ));

                    s.push_str(&format!("loop_inc_body_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %lic_next_{tmp} = add i64 %lic_num_{tmp}, {}\n",
                        step
                    ));
                    s.push_str(&format!(
                        "  %lic_new_v_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 %lic_next_{tmp}, 1\n"
                    ));
                    if *local {
                        s.push_str(&format!(
                            "  store %Value %lic_new_v_{tmp}, %Value* %local_{}\n",
                            slot
                        ));
                    } else {
                        s.push_str(&format!(
                            "  store %Value %lic_new_v_{tmp}, %Value* %lic_sl_{tmp}\n"
                        ));
                    }
                    s.push_str(&format!("  br label %loop_inc_cond_{tmp}\n"));

                    s.push_str(&format!("loop_inc_slow_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %lic_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 2\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_fn_{tmp} = load %Value (%Context*, i32, %Value, %Value)*, %Value (%Context*, i32, %Value, %Value)** %lic_fn_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_lim_v_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 {}, 1\n",
                        limit
                    ));
                    s.push_str(&format!(
                        "  %lic_cmp_v_{tmp} = call %Value %lic_fn_{tmp}(%Context* %ctx, i32 7, %Value %lic_cur_{tmp}, %Value %lic_lim_v_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_err_p1_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 3\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_err1_{tmp} = load i32, i32* %lic_err_p1_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_has_err1_{tmp} = icmp ne i32 %lic_err1_{tmp}, 0\n"
                    ));
                    s.push_str(&format!(
                        "  br i1 %lic_has_err1_{tmp}, label %kria_err_exit, label %loop_inc_slow_chk_{tmp}\n"
                    ));
                    s.push_str(&format!("loop_inc_slow_chk_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %lic_slow_go_{tmp} = call i1 @kria_is_truthy(%Value %lic_cmp_v_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  br i1 %lic_slow_go_{tmp}, label %loop_inc_slow_body_{tmp}, label %loop_inc_exit_{tmp}\n"
                    ));
                    s.push_str(&format!("loop_inc_slow_body_{tmp}:\n"));
                    s.push_str(&format!(
                        "  %lic_step_v_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 {}, 1\n",
                        step
                    ));
                    s.push_str(&format!(
                        "  %lic_next_slow_{tmp} = call %Value %lic_fn_{tmp}(%Context* %ctx, i32 0, %Value %lic_cur_{tmp}, %Value %lic_step_v_{tmp})\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_err_p2_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 3\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_err2_{tmp} = load i32, i32* %lic_err_p2_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %lic_has_err2_{tmp} = icmp ne i32 %lic_err2_{tmp}, 0\n"
                    ));
                    s.push_str(&format!(
                        "  br i1 %lic_has_err2_{tmp}, label %kria_err_exit, label %loop_inc_slow_store_{tmp}\n"
                    ));
                    s.push_str(&format!("loop_inc_slow_store_{tmp}:\n"));
                    if *local {
                        s.push_str(&format!(
                            "  store %Value %lic_next_slow_{tmp}, %Value* %local_{}\n",
                            slot
                        ));
                    } else {
                        s.push_str(&format!(
                            "  store %Value %lic_next_slow_{tmp}, %Value* %lic_sl_{tmp}\n"
                        ));
                    }
                    s.push_str(&format!("  br label %loop_inc_cond_{tmp}\n"));

                    s.push_str(&format!("loop_inc_exit_{tmp}:\n"));
                }
                SsaInstruction::Return { .. } => {
                    // Handled by SsaTerminator::Return
                }
            }
        }
    }

    fn emit_block_terminator(
        &mut self,
        term: &SsaTerminator,
        _next_block: Option<u32>,
        is_entry: bool,
    ) -> String {
        let mut s = String::new();
        match term {
            SsaTerminator::Fallthrough => {
                if is_entry {
                    s.push_str("  ret void\n");
                } else {
                    s.push_str("  ret %Value { i64 0, i64 0 }\n");
                }
            }
            SsaTerminator::Jump(target) => {
                s.push_str(&format!("  br label %block_{}\n", target.0));
            }
            SsaTerminator::Branch {
                condition,
                then_block,
                else_block,
            } => {
                let tmp = self.fresh_id();
                s.push_str(&format!(
                    "  %br_c_{tmp} = load %Value, %Value* %reg_{}\n",
                    condition.0
                ));
                s.push_str(&format!(
                    "  %br_truthy_{tmp} = call i1 @kria_is_truthy(%Value %br_c_{tmp})\n"
                ));
                s.push_str(&format!(
                    "  br i1 %br_truthy_{tmp}, label %block_{}, label %block_{}\n",
                    then_block.0, else_block.0
                ));
            }
            SsaTerminator::CompareLessConst {
                slot,
                limit,
                local,
                then_block,
                else_block,
            } => {
                let tmp = self.fresh_id();
                if *local {
                    s.push_str(&format!(
                        "  %clc_v_{tmp} = load %Value, %Value* %local_{}\n",
                        slot
                    ));
                } else {
                    s.push_str(&format!(
                        "  %clc_g_ptr_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 0\n"
                    ));
                    s.push_str(&format!(
                        "  %clc_g_{tmp} = load %Value*, %Value** %clc_g_ptr_{tmp}\n"
                    ));
                    s.push_str(&format!(
                        "  %clc_sl_{tmp} = getelementptr %Value, %Value* %clc_g_{tmp}, i32 {}\n",
                        slot
                    ));
                    s.push_str(&format!(
                        "  %clc_v_{tmp} = load %Value, %Value* %clc_sl_{tmp}\n"
                    ));
                }
                s.push_str(&format!(
                    "  %clc_tag_{tmp} = extractvalue %Value %clc_v_{tmp}, 0\n"
                ));
                s.push_str(&format!(
                    "  %clc_is_int_{tmp} = icmp eq i64 %clc_tag_{tmp}, 1\n"
                ));
                s.push_str(&format!(
                    "  br i1 %clc_is_int_{tmp}, label %clc_fast_{tmp}, label %clc_slow_{tmp}\n"
                ));
                s.push_str(&format!("clc_fast_{tmp}:\n"));
                s.push_str(&format!(
                    "  %clc_num_{tmp} = extractvalue %Value %clc_v_{tmp}, 1\n"
                ));
                s.push_str(&format!(
                    "  %clc_cmp_{tmp} = icmp slt i64 %clc_num_{tmp}, {}\n",
                    limit
                ));
                s.push_str(&format!(
                    "  br i1 %clc_cmp_{tmp}, label %block_{}, label %block_{}\n",
                    then_block.0, else_block.0
                ));
                s.push_str(&format!("clc_slow_{tmp}:\n"));
                s.push_str(&format!(
                    "  %clc_fn_ptr_{tmp} = getelementptr %Runtime, %Runtime* %rt, i32 0, i32 2\n"
                ));
                s.push_str(&format!(
                    "  %clc_fn_{tmp} = load %Value (%Context*, i32, %Value, %Value)*, %Value (%Context*, i32, %Value, %Value)** %clc_fn_ptr_{tmp}\n"
                ));
                s.push_str(&format!(
                    "  %clc_lim_v_{tmp} = insertvalue %Value {{ i64 1, i64 0 }}, i64 {}, 1\n",
                    limit
                ));
                s.push_str(&format!(
                    "  %clc_cmp_v_{tmp} = call %Value %clc_fn_{tmp}(%Context* %ctx, i32 7, %Value %clc_v_{tmp}, %Value %clc_lim_v_{tmp})\n"
                ));
                s.push_str(&format!(
                    "  %clc_err_p_{tmp} = getelementptr %Context, %Context* %ctx, i32 0, i32 3\n"
                ));
                s.push_str(&format!(
                    "  %clc_err_{tmp} = load i32, i32* %clc_err_p_{tmp}\n"
                ));
                s.push_str(&format!(
                    "  %clc_has_err_{tmp} = icmp ne i32 %clc_err_{tmp}, 0\n"
                ));
                s.push_str(&format!(
                    "  br i1 %clc_has_err_{tmp}, label %kria_err_exit, label %clc_slow_br_{tmp}\n"
                ));
                s.push_str(&format!("clc_slow_br_{tmp}:\n"));
                s.push_str(&format!(
                    "  %clc_slow_go_{tmp} = call i1 @kria_is_truthy(%Value %clc_cmp_v_{tmp})\n"
                ));
                s.push_str(&format!(
                    "  br i1 %clc_slow_go_{tmp}, label %block_{}, label %block_{}\n",
                    then_block.0, else_block.0
                ));
            }
            SsaTerminator::TailCall {
                function_index,
                args,
            } => {
                let tmp = self.fresh_id();
                let mut arg_strs = Vec::new();
                for (ai, arg) in args.iter().enumerate() {
                    s.push_str(&format!(
                        "  %tc_a_{}_{} = load %Value, %Value* %reg_{}\n",
                        tmp, ai, arg.0
                    ));
                    arg_strs.push(format!("%Value %tc_a_{}_{}", tmp, ai));
                }
                let args_joined = if arg_strs.is_empty() {
                    String::new()
                } else {
                    format!(", {}", arg_strs.join(", "))
                };
                s.push_str(&format!(
                    "  %tc_res_{tmp} = musttail call %Value @kria_func_direct_{}(%Context* %ctx, %Runtime* %rt, i64 0{})\n",
                    function_index, args_joined
                ));
                if is_entry {
                    s.push_str("  ret void\n");
                } else {
                    s.push_str(&format!("  ret %Value %tc_res_{tmp}\n"));
                }
            }
            SsaTerminator::Return(value) => {
                let tmp = self.fresh_id();
                if let Some(v) = value {
                    s.push_str(&format!(
                        "  %tret_v_{tmp} = load %Value, %Value* %reg_{}\n",
                        v.0
                    ));
                    if is_entry {
                        s.push_str("  ret void\n");
                    } else {
                        s.push_str(&format!("  ret %Value %tret_v_{tmp}\n"));
                    }
                } else {
                    if is_entry {
                        s.push_str("  ret void\n");
                    } else {
                        s.push_str("  ret %Value { i64 0, i64 0 }\n");
                    }
                }
            }
        }
        s
    }
}

#[cfg(target_os = "windows")]
fn lower_windows_runtime_abi(ir: &str) -> String {
    let mut output = String::with_capacity(ir.len() + 4096);
    let mut function_lines = Vec::new();
    let mut runtime_fields = HashMap::new();
    let mut callbacks = HashMap::new();
    let mut temporary_index = 0usize;
    let mut exported_sret: Option<String> = None;

    for line in ir.lines() {
        if line.starts_with("define ") {
            flush_windows_function(&mut output, &mut function_lines);
            exported_sret = None;
        }

        if function_lines.is_empty() && !line.starts_with("define ") {
            output.push_str(line);
            output.push('\n');
            continue;
        }

        if line.starts_with("define ") {
            if let Some((definition, return_pointer)) = lower_windows_exported_function(line) {
                function_lines.push(definition);
                exported_sret = Some(return_pointer);
                continue;
            }
        }

        if line.trim() == "}" {
            function_lines.push(line.to_string());
            flush_windows_function(&mut output, &mut function_lines);
            runtime_fields.clear();
            callbacks.clear();
            exported_sret = None;
            continue;
        }

        if let Some(return_pointer) = &exported_sret {
            let trimmed = line.trim();
            if let Some(value) = trimmed.strip_prefix("ret %Value ") {
                function_lines.push(format!(
                    "  store %Value {value}, %Value* {return_pointer}, align 8"
                ));
                function_lines.push("  ret void".to_string());
                continue;
            }
        }

        if let Some((pointer_name, field)) = runtime_field_pointer(line) {
            runtime_fields.insert(pointer_name, field);
            function_lines.push(line.to_string());
            continue;
        }

        if let Some((function_name, signature, pointer_name)) = loaded_runtime_callback(line) {
            if runtime_fields.contains_key(pointer_name.as_str()) {
                if let Some(abi_signature) = windows_callback_signature(&signature) {
                    let abi_name = format!("{}_kria_abi", function_name.trim_start_matches('%'));
                    let abi_function = format!("%{abi_name}");
                    function_lines.push(line.to_string());
                    function_lines.push(format!(
                        "  {abi_function} = bitcast {}* {function_name} to {}*",
                        signature, abi_signature.llvm_type
                    ));
                    callbacks.insert(function_name, (abi_function, abi_signature));
                    continue;
                }
            }
        }

        if let Some((result_name, return_type, function_name, arguments)) =
            runtime_callback_call(line)
        {
            if let Some((abi_function, signature)) = callbacks.get(function_name.as_str()) {
                let mut call_arguments = Vec::new();
                let mut setup = Vec::new();
                let mut argument_index = 0;

                let output_name = if signature.returns_value {
                    let name = format!("%kria_abi_{temporary_index}_out");
                    temporary_index += 1;
                    function_lines.push(format!("  {name} = alloca %Value, align 8"));
                    call_arguments.push(format!("%Value* sret([16 x i8]) align 8 {name}"));
                    Some(name)
                } else {
                    None
                };

                for (argument_type, argument_value) in arguments {
                    if argument_type == "%Value" {
                        let name = format!("%kria_abi_{temporary_index}_arg_{argument_index}");
                        temporary_index += 1;
                        setup.push(format!("  {name} = alloca %Value, align 8"));
                        setup.push(format!(
                            "  store %Value {argument_value}, %Value* {name}, align 8"
                        ));
                        call_arguments.push(format!("%Value* align 8 {name}"));
                        argument_index += 1;
                    } else {
                        call_arguments.push(format!("{argument_type} {argument_value}"));
                    }
                }

                function_lines.extend(setup);
                let call_return_type = if signature.returns_value {
                    "void"
                } else {
                    &return_type
                };
                let call_result = if signature.returns_value {
                    String::new()
                } else {
                    result_name
                        .as_deref()
                        .map(|name| format!("{name} = "))
                        .unwrap_or_default()
                };
                function_lines.push(format!(
                    "  {call_result}call {call_return_type} {abi_function}({})",
                    call_arguments.join(", ")
                ));
                if let (Some(result_name), Some(output_name)) = (result_name, output_name) {
                    function_lines.push(format!(
                        "  {result_name} = load %Value, %Value* {output_name}, align 8"
                    ));
                }
                continue;
            }
        }

        function_lines.push(line.to_string());
    }

    flush_windows_function(&mut output, &mut function_lines);
    output
}

#[cfg(target_os = "windows")]
struct WindowsCallbackSignature {
    llvm_type: String,
    returns_value: bool,
}

#[cfg(target_os = "windows")]
fn windows_callback_signature(signature: &str) -> Option<WindowsCallbackSignature> {
    let open = signature.find('(')?;
    let close = signature.rfind(')')?;
    let return_type = signature[..open].trim();
    let parameters = split_llvm_arguments(&signature[open + 1..close]);
    let returns_value = return_type == "%Value";
    let mut lowered_parameters = Vec::with_capacity(parameters.len() + usize::from(returns_value));

    if returns_value {
        lowered_parameters.push("%Value*".to_string());
    }
    for parameter in parameters {
        let parameter = parameter.trim();
        lowered_parameters.push(if parameter == "%Value" {
            "%Value*".to_string()
        } else {
            parameter.to_string()
        });
    }

    let lowered_return_type = if returns_value { "void" } else { return_type };
    Some(WindowsCallbackSignature {
        llvm_type: format!(
            "{} ({})",
            lowered_return_type,
            lowered_parameters.join(", ")
        ),
        returns_value,
    })
}

#[cfg(target_os = "windows")]
fn lower_windows_exported_function(line: &str) -> Option<(String, String)> {
    let declaration = line.strip_prefix("define %Value @kria_func_")?;
    let name_end = declaration.find('(')?;
    let function_suffix = &declaration[..name_end];
    if function_suffix.starts_with("direct_") {
        return None;
    }

    let return_pointer = "%kria_result".to_string();
    let parameters = &declaration[name_end + 1..declaration.rfind(')')?];
    Some((
        format!(
            "define void @kria_func_{function_suffix}(%Value* sret([16 x i8]) align 8 {return_pointer}, {parameters}) {{"
        ),
        return_pointer,
    ))
}

#[cfg(target_os = "windows")]
fn runtime_field_pointer(line: &str) -> Option<(String, usize)> {
    if !line.contains("getelementptr %Runtime") {
        return None;
    }
    let (name, _) = line.trim().split_once(" = ")?;
    let field = line.rsplit_once(", i32 ")?.1.trim().parse().ok()?;
    Some((name.to_string(), field))
}

#[cfg(target_os = "windows")]
fn loaded_runtime_callback(line: &str) -> Option<(String, String, String)> {
    if !line.contains(" = load ") {
        return None;
    }
    let (name, expression) = line.trim().split_once(" = load ")?;
    let parts = split_llvm_arguments(expression);
    let function_type = parts.first()?.trim().strip_suffix('*')?.trim();
    let pointer_name = expression.rsplit_once(' ')?.1.trim();
    if !function_type.contains('(') || !pointer_name.starts_with('%') {
        return None;
    }
    Some((
        name.to_string(),
        function_type.to_string(),
        pointer_name.to_string(),
    ))
}

#[cfg(target_os = "windows")]
fn runtime_callback_call(
    line: &str,
) -> Option<(Option<String>, String, String, Vec<(String, String)>)> {
    let trimmed = line.trim();
    let call_index = trimmed.find("call ")?;
    let prefix = trimmed[..call_index].trim();
    let result_name = prefix
        .strip_suffix('=')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string);
    let call = &trimmed[call_index + "call ".len()..];
    let open = call.find('(')?;
    let close = call.rfind(')')?;
    let mut header = call[..open].split_whitespace();
    let return_type = header.next()?.to_string();
    let function_name = header.next()?.to_string();
    if !function_name.starts_with('%') {
        return None;
    }
    let arguments = split_llvm_arguments(&call[open + 1..close])
        .into_iter()
        .map(|argument| {
            let argument = argument.trim();
            let split = argument.find(' ')?;
            Some((
                argument[..split].to_string(),
                argument[split + 1..].trim().to_string(),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some((result_name, return_type, function_name, arguments))
}

#[cfg(target_os = "windows")]
fn split_llvm_arguments(arguments: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, ch) in arguments.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&arguments[start..index]);
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    if start < arguments.len() {
        parts.push(&arguments[start..]);
    }
    parts
}

#[cfg(target_os = "windows")]
fn flush_windows_function(output: &mut String, function_lines: &mut Vec<String>) {
    if function_lines.is_empty() {
        return;
    }
    let alloca_index = function_lines
        .iter()
        .position(|line| line.trim() == "entry:")
        .map(|index| index + 1);
    if let Some(index) = alloca_index {
        let mut allocation_lines = Vec::new();
        for line in function_lines.iter() {
            let trimmed = line.trim();
            if trimmed.starts_with("%kria_abi_") && trimmed.contains(" = alloca %Value") {
                allocation_lines.push(line.clone());
            }
        }
        function_lines.retain(|line| {
            let trimmed = line.trim();
            !(trimmed.starts_with("%kria_abi_") && trimmed.contains(" = alloca %Value"))
        });
        for (offset, line) in allocation_lines.into_iter().enumerate() {
            function_lines.insert(index + offset, line);
        }
    }
    for line in function_lines.drain(..) {
        output.push_str(&line);
        output.push('\n');
    }
}

fn escape_llvm_string(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        if b >= 32 && b <= 126 && b != b'\\' && b != b'"' {
            out.push(b as char);
        } else {
            out.push_str(&format!("\\{:02X}", b));
        }
    }
    out
}
