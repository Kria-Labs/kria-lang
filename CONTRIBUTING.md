# Contributing to Kria

Thank you for your interest in Kria. This document explains how to get set up, make changes, and open pull requests.

## Getting started

1. **Fork** the repository and clone your fork.
2. Install a recent **stable Rust** toolchain ([rustup](https://rustup.rs/))
   and the native toolchain for your platform (see below).
3. Build and run tests:

```bash
cargo build
cargo test
cargo test --all-targets
cargo build --release
./target/release/kria test.krx
```

On Windows, run the built executable as `.\target\release\kria.exe test.krx`.

Run the following checks before submitting a change:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

4. Explore [`examples/`](examples/) to see language features in context.

### Platform toolchains

Contributors need the same native toolchain as JIT users (see
[Platform requirements](README.md#platform-requirements) in the README):
Rust uses it to link Kria, and `cargo test` runs the JIT tests in
`src/jit/tests.rs`, which call `clang` to compile and load native code.

| Platform | Install |
|----------|---------|
| **Windows** | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload (MSVC v14x + Windows SDK), required by Rust's default `x86_64-pc-windows-msvc` target and by the JIT linker. Plus [LLVM for Windows](https://github.com/llvm/llvm-project/releases) with `clang` on `PATH`. |
| **Linux** | `clang` and the usual build tools: `sudo apt install build-essential clang` (Debian/Ubuntu), `sudo dnf install gcc clang` (Fedora), `sudo pacman -S base-devel clang` (Arch). |
| **macOS** | Xcode Command Line Tools: `xcode-select --install` (provides `clang`, the linker, and the SDK). |

Verify with `clang --version` and `cargo --version`. Without `clang`, the
build still succeeds and the Register VM tests pass, but the JIT tests fail.
Run the Register VM manually with `KRIA_BACKEND=register`.

If you change how the JIT invokes `clang` or links native code, update the
README's platform requirements and the description in
`release/kria-setup.nsi` to match.

## Project layout

| Path | Purpose |
|------|---------|
| `src/lexer.rs` | Tokenization |
| `src/parser.rs` | AST / syntax |
| `src/compiler.rs` | Legacy bytecode compiler retained for internal tests |
| `src/ir/` | Legacy bytecode utilities retained for internal tests |
| `src/register.rs` | Register/SSA lowering and Register VM instructions |
| `src/optimizer.rs` | Legacy bytecode optimization retained for internal tests |
| `src/bytecode.rs` | Legacy bytecode format retained for internal tests |
| `src/vm.rs` | Register VM implementation |
| `src/jit/` | LLVM-based native JIT compiler and runtime |
| `src/ksl/` | Kria Standard Library (KSL) modules (`time`, `math`, `string`) |
| `src/repl.rs` | Interactive REPL |
| `src/modules.rs` | Multi-file import graph |
| `src/project.rs` | Entry-file compilation for Register VM and JIT |
| `examples/` | Sample `.krx` programs (including `examples/ksl/`) |
| `benchmarks/` | Performance scripts and `.krx` benches |

Register pipeline: **Lexer → Parser → Register/SSA lowering → Register VM**.

The default CLI file backend lowers the Register VM's SSA module to native code
via the LLVM JIT; the REPL and `KRIA_BACKEND=register` use the Register VM.

New syntax usually touches the lexer, parser, and register lowering; runtime
behavior lives in `vm.rs`.

## Making changes

### Language / VM changes

- Keep diffs focused; one feature or fix per PR when possible.
- Add or update an example under `examples/` when behavior is user-visible.
- Run `cargo test`, `cargo test --all-targets`, and at least `test.krx` plus
  any related example before submitting.
- Test language/runtime changes with both the default LLVM JIT and the
  Register VM when appropriate: `KRIA_BACKEND=jit` and `KRIA_BACKEND=register`.
- Keep new KSL modules isolated under `src/ksl/` and registered via
  `src/ksl/mod.rs` so standard library bugs do not affect the core runtime.
- If you change performance-sensitive paths, consider running `./benchmarks/benchmarks.sh` (or `.\benchmarks\benchmarks.ps1` on Windows) and noting results in the PR.

### Documentation

- Update **README.md** for user-facing behavior.
- Keep README concise; long tutorials belong in `examples/` or future docs.

### Code style

- Match existing Rust style in the repo (naming, module structure, error messages as `String` with clear text).
- Avoid drive-by refactors unrelated to your change.
- Prefer readable code over clever abstractions; comments only where intent is non-obvious.

## Pull requests

1. Create a branch from `main` (or the default branch) with a descriptive name, e.g. `feat/object-keys` or `fix/repl-import-error`.
2. Ensure the project builds and tests pass.
3. Describe **what** changed and **why** in the PR description.
4. Link any related issue if one exists.

Reviewers may ask for tests, examples, or README updates before merge.

## Reporting bugs

Open an issue with:

- Kria version / commit (or `cargo build` output)
- OS and architecture
- Minimal `.krx` snippet or steps to reproduce
- Expected vs actual behavior

## Feature requests

Kria is actively evolving. For larger features, open an issue first to discuss design — especially syntax and backward compatibility.

## Code of conduct

Be respectful and constructive in issues, reviews, and discussions. We want contributions to be welcoming and technical.

## License

By contributing, you agree that your contributions will be licensed under the same [MIT License](LICENSE) as the project.
