
# CEP&CC 0.4

## Cycle-Exact Performance & Clean Code

### Psychopathic Tier

Target dialect: **C++26**  
Version: **0.4**  
Status: **Draft standard**  
---

## Revision history

**0.3 (2026-11-05).** Enforcement-completeness revision; no existing rule's detection semantics changed.

- Chapter 50's DOC-SYNC contract is now mechanical in BOTH coverage directions: a rule documented in the chapter but absent from the configuration is a lint failure, and the document's `Version:` line must equal the configuration's `standard.version`. The previous any-line version pattern was satisfiable by stale cross-references elsewhere in this document and had silently drifted (the configuration enforced `CEP&CC 0.1` while this document was already 0.2).
- `CEP-LINT-MACRO-PREFIX` is configured and enforced; it was documented in 50.3 but shipped unconfigured. In Rust sources, `macro_rules!` definitions are the object-like macro analog of `#define` and obey the same name and guard patterns.
- The `--self-test` manifest (`tools/cep_lint/tests/manifest.json`, 50.6 item 3) and the `--version` tool-and-standard banner (50.1) are implemented; the manifest ships one violating and one compliant scenario per configured rule with exact expected finding counts.
- Applicability: the mechanical comment-discipline rules apply to the first-party source dialects declared by the configuration's `file_globs`. In this repository that is the Rust tree; C++-specific constructs map to their Rust analogs (macro definitions per the MACRO-PREFIX rule, include guards per its guard pattern).

# 1. Purpose

CEP&CC 0.4 is a coding standard for C++26 codebases that require both of the following properties simultaneously:

1. **Cycle-exact performance discipline**  
   Performance is treated as a correctness requirement, not as a vague goal.

2. **Clean-code discipline**  
   The code must remain explicit, auditable, reviewable, failure-aware, and free of hidden assumptions.

This standard is intended for systems where performance surprises are unacceptable and code clarity is mandatory. Examples include:

- compilers,
- linkers,
- assemblers,
- disassemblers,
- profilers,
- debuggers,
- virtual machines,
- interpreters,
- JIT compilers,
- game engines,
- renderers,
- audio engines,
- video codecs,
- DSP systems,
- embedded firmware,
- deterministic simulators,
- real-time control systems,
- high-performance parsers,
- network data-plane systems,
- low-latency trading systems,
- operating-system-adjacent userland code.

The standard is deliberately strict. It assumes that:

- humans will forget rules,
- reviewers will miss details,
- compilers will change behavior,
- targets will evolve,
- benchmarks will regress,
- assumptions will become stale,
- comments will rot.

Therefore, CEP&CC favors mechanical enforcement, explicit documentation, measured evidence, and compile-time proof wherever possible.

---

# 2. What “CEP&CC” means

## 2.1 CEP: Cycle-Exact Performance

CEP means that the cost of code is explicit, bounded, and measured.

A function is not CEP-compliant merely because it is fast in one test. It is CEP-compliant only if its cost behavior is understood and documented.

A CEP-compliant hot function must be able to answer all of the following questions:

- What does it do?
- What is its worst-case behavior?
- What is its expected-case behavior?
- What branches does it contain?
- What are the branch probabilities?
- What memory does it read?
- What memory does it write?
- Are accesses aligned?
- Are accesses sequential or random?
- Are accesses cache-friendly?
- Does it cause cache pressure?
- Does it cause TLB pressure?
- Does it cause branch mispredictions?
- Does it allocate memory?
- Does it free memory?
- Does it lock anything?
- Does it perform atomic operations?
- Does it perform system calls?
- Does it perform I/O?
- Does it format text?
- Does it throw exceptions?
- Does it rely on RTTI?
- Does it rely on virtual dispatch?
- Does it rely on indirect function calls?
- Does it rely on compiler-generated temporaries?
- Does it rely on compiler-generated initialization?
- Does it rely on target-specific instructions?
- Does it rely on implementation-defined behavior?
- Does it rely on undefined behavior?
- Does it rely on floating-point behavior that is not explicitly controlled?
- Does it rely on input distribution?
- Does it rely on alignment?
- Does it rely on endianness?
- Does it rely on ABI details?
- Does it rely on OS behavior?
- Does it rely on allocator behavior?
- Does it rely on thread scheduling?
- Does it rely on locale?
- Does it rely on filesystem?
- Does it rely on environment variables?
- Does it rely on time?
- Does it rely on randomness?

If the answer to any of these questions is “I don’t know,” then the function is not CEP-compliant.

---

## 2.2 CC: Clean Code

Clean code in CEP&CC does not mean “short code,” “minimal code,” or “elegant code” in a subjective sense.

Clean code means that the code is explicit enough to be reviewed without guessing.

A clean function must make the following obvious:

- what it does,
- why it exists,
- what it assumes,
- what it owns,
- what it borrows,
- what it returns,
- what can fail,
- what cannot fail,
- what its cost class is,
- whether it is complete, partial, stubbed, or placeholder.

Clean code rejects cleverness that hides cost. It rejects abstractions that make control flow, allocation, or failure behavior invisible.

CEP&CC therefore treats the following as clean-code defects when they hide cost:

- clever template metaprogramming,
- macro-generated control flow,
- exception-based control flow,
- virtual dispatch in hot paths,
- type-erased callables in hot paths,
- implicit conversions,
- hidden constructors,
- hidden destructors,
- hidden allocations,
- hidden global initialization,
- hidden thread-local initialization,
- hidden locale behavior,
- hidden I/O,
- hidden formatting,
- hidden synchronization,
- hidden filesystem access,
- hidden random behavior,
- hidden nondeterministic iteration.

---

## 2.3 Psychopathic Tier

“Psychopathic tier” means the standard does not rely on good intentions.

It assumes that violations will occur unless prevented by:

- compiler warnings,
- static analysis,
- lint,
- comment parsers,
- CI checks,
- benchmark gates,
- unit tests,
- property tests,
- sanitizers,
- review checklists,
- signed exceptions,
- explicit waiver notes.

A rule that cannot be enforced is weak. CEP&CC rules are designed to be enforceable.

---

# 3. Normative terms

The following terms have normative meaning in this standard.

- **Must**: mandatory requirement.
- **Must not**: mandatory prohibition.
- **Should**: strong recommendation; deviation requires justification.
- **Should not**: strong discouragement; deviation requires justification.
- **May**: permitted optional behavior.
- **Banned**: forbidden in the specified context.
- **Restricted**: allowed only under explicit conditions.
- **Cold-only**: allowed only outside hot paths.
- **Hot code**: code where cycle cost, latency, jitter, throughput, or memory traffic matters.
- **Cold code**: code where correctness matters but exact cycle cost does not.
- **CEP-0**: cycle-exact hot code class.
- **CEP-1**: deterministic non-hot runtime code class.
- **CEP-2**: offline or non-deterministic tooling code class.
- **Complete**: implementation is finished, tested, documented, and measured if hot.
- **Partial**: implementation is intentionally incomplete for known cases.
- **Stub**: interface exists but behavior is intentionally minimal or absent.
- **Placeholder**: reserved for future implementation; not production behavior.

---

# 4. Core laws

These laws override all other preferences.

---

## Law 1: No hidden cost

Any mechanism that can introduce hidden cost must be explicitly approved and documented.

Hidden cost includes, but is not limited to:

- heap allocation,
- heap deallocation,
- virtual dispatch,
- indirect calls,
- type erasure,
- exception handling,
- RTTI,
- formatting,
- I/O,
- locale,
- filesystem access,
- syscalls,
- locks,
- atomic reference counting,
- thread creation,
- dynamic initialization,
- lazy initialization,
- guard variables,
- coroutine heap frames,
- dynamic library loading,
- nondeterministic hash iteration,
- unpredictable branch generation,
- hidden compiler builtins,
- hidden template instantiation cost,
- hidden code generation from reflection or macros.

If a feature can cause hidden cost, it must be either:

1. banned in the relevant code class,
2. restricted with explicit conditions,
3. measured and documented.

---

## Law 2: No silent assumptions

Every assumption must be explicit.

Assumptions include:

- alignment,
- endianness,
- integer width,
- pointer size,
- cache line size,
- page size,
- ABI,
- OS behavior,
- allocator behavior,
- floating-point rounding,
- floating-point contraction,
- errno behavior,
- thread interleaving,
- input validity,
- input size,
- lifetime,
- ownership,
- reentrancy,
- interrupt safety,
- signal safety,
- compiler optimization behavior.

If an assumption is not written down and enforced, it does not exist.

---

## Law 3: No comment-only invariants

Comments have literal zero runtime cost. That is required. But it also means they cannot enforce anything by themselves.

If a comment says:

```cpp
// Assumes input is sorted.
```

then the code must also have one of:

- a `static_assert` where possible,
- a debug assertion,
- a runtime check,
- a contract,
- a type constraint,
- a documented caller requirement with test coverage,
- a compile-time proof.

A comment alone is not enough.

---

## Law 4: No unmeasured hot code

Hot code must be measured.

Measurement must include at least:

- disassembly,
- benchmark results,
- target description,
- compiler version,
- compile flags,
- input description,
- date or artifact ID.

A performance claim without evidence is invalid.

---

## Law 5: No unreadable hot code

Hot code must be clean enough to be audited.

If a reviewer cannot understand the control flow, memory access pattern, or failure behavior, the code is not acceptable.

---

## Law 6: No unbounded failure

Failure behavior must be explicit.

Every function must declare whether it can fail and how.

Failure includes:

- invalid input,
- resource exhaustion,
- overflow,
- underflow,
- division by zero,
- NaN,
- infinity,
- alignment violation,
- lifetime violation,
- aliasing violation,
- allocation failure,
- syscall failure,
- hardware error,
- interruption,
- cancellation,
- timeout,
- deadlock,
- priority inversion,
- race condition,
- exception,
- assertion,
- contract violation.

If a function cannot fail, the reason must be documented or provable.

---

## Law 7: No hard-coded assumptions

Hard-coded assumptions are banned.

A hard-coded assumption is a literal or implicit belief about the environment that is not named, justified, and enforced.

Examples:

```cpp
constexpr int cache_line = 64;
```

```cpp
if (x < 4096) ...
```

```cpp
reinterpret_cast<std::uintptr_t>(p) & 15
```

```cpp
sizeof(long) == 8
```

```cpp
sizeof(int) == 4
```

```cpp
char is signed
```

```cpp
double is IEEE 754 binary64
```

These may be true on some targets, but they are not allowed as silent assumptions.

They must become named target configuration values, static assertions, debug assertions, or explicit runtime checks.

---

## Law 8: No stale documentation

A comment that no longer matches the code is a defect.

A performance claim that no longer matches the benchmark is a defect.

A status tag that no longer matches the implementation is a defect.

---

# 5. Conformance classes

CEP&CC defines several code classes. Different rules apply to different classes.

---

## 5.1 CEP-0: Cycle-exact hot code

CEP-0 is the strictest class.

CEP-0 code includes:

- inner loops,
- hot compiler passes,
- instruction scheduling,
- register allocation,
- parsing hot paths,
- opcode dispatch,
- render loops,
- audio callbacks,
- interrupt handlers,
- real-time control loops,
- lock-free data structure fast paths.

CEP-0 requirements:

- No dynamic allocation after initialization.
- No exceptions.
- No RTTI.
- No virtual dispatch unless explicitly waived.
- No `std::function` or `std::any`.
- No I/O.
- No formatting.
- No locale.
- No filesystem.
- No regex.
- No random number generation unless deterministic and budgeted.
- No syscalls.
- No locks.
- No blocking.
- No thread creation.
- No coroutine allocation.
- No hidden static initialization.
- No nondeterministic iteration order.
- No unbounded recursion.
- No unbounded loops.
- No uninitialized reads.
- No undefined behavior.
- No implementation-defined behavior unless documented and target-controlled.
- No platform-specific intrinsics unless isolated and documented.
- No inline assembly unless isolated and measured.
- No hidden copies.
- No hidden temporaries.
- No hidden constructors.
- No hidden destructors.
- No hidden exception unwind tables in hot code if exceptions are disabled.

CEP-0 functions must be marked as hot and must have:

- full CEP comment block,
- measured cost,
- evidence artifact,
- explicit failure list,
- explicit assumptions.

---

## 5.2 CEP-1: Deterministic runtime code

CEP-1 code is not cycle-exact, but it must still be deterministic and explicit.

Examples:

- startup code,
- shutdown code,
- configuration loading,
- compilation passes that are not hot,
- diagnostics,
- error reporting,
- file loading,
- module loading,
- test utilities,
- benchmark setup.

CEP-1 may use:

- controlled allocation,
- `std::expected`,
- exceptions if policy allows,
- logging,
- formatting,
- filesystem,
- threading,
- synchronization,

but only if the behavior is bounded and documented.

CEP-1 code still requires clean-code comments and explicit assumptions.

---

## 5.3 CEP-2: Offline or non-deterministic tooling

CEP-2 code includes tools where determinism and cycle-exactness are not required.

Examples:

- documentation generators,
- code generators run at build time,
- test dashboards,
- profiling utilities,
- experimental utilities.

CEP-2 still requires clean code, but performance rules are relaxed.

---

## 5.4 CC: Clean-code class

CC applies to all code, regardless of performance class.

Every file, module, type, function, and nontrivial block must satisfy clean-code rules.

---

# 6. Build and toolchain requirements

## 6.1 C++26 mode

The project must compile in C++26 mode.

Examples:

```text
-std=c++26
```

or compiler equivalent.

If the compiler does not fully support C++26, the project must gate unavailable features and document the minimum required compiler version.

---

## 6.2 Feature gating

Every optional C++26 feature must be gated by its official feature-test macro.

The project should maintain a central header or module:

```cpp
// cep/features.hpp
```

or:

```cpp
export module cep.features;
```

This module must define boolean constants such as:

```cpp
inline constexpr bool cep_has_modules = ...;
inline constexpr bool cep_has_consteval = ...;
inline constexpr bool cep_has_mdspan = ...;
inline constexpr bool cep_has_expected = ...;
```

Do not scatter feature checks across the codebase.

A feature that is not available must either:

1. be excluded cleanly, or
2. cause a compile-time error with a clear diagnostic.

Silent fallback is banned unless the fallback is explicitly documented.

---

## 6.3 Warnings

Warnings must be treated as errors.

Minimum recommended GCC/Clang flags:

```text
-Wall
-Wextra
-Wpedantic
-Wconversion
-Wsign-conversion
-Wshadow
-Wnon-virtual-dtor
-Wold-style-cast
-Woverloaded-virtual
-Wformat=2
-Werror
```

Minimum recommended MSVC flags:

```text
/W4
/WX
/permissive-
/utf-8
/Zc:__cplusplus
```

Additional warnings should be enabled where available.

---

## 6.4 Forbidden compiler options

The following options are banned in CEP-0 unless explicitly waived:

- `-ffast-math`
- `-funsafe-math-optimizations`
- equivalents that change floating-point semantics
- options that remove undefined behavior traps without documentation
- options that make builds nondeterministic
- options that embed local paths unintentionally
- options that depend on machine-specific state without target configuration

Profile-guided optimization may be used only if:

- the profile is checked in,
- the profile generation is reproducible,
- the benchmark suite is deterministic,
- performance regressions are gated.

---

## 6.5 Deterministic builds

Builds must be deterministic.

That means identical source, compiler, flags, and dependencies must produce identical binaries, except for intentionally embedded version metadata.

Builds must not depend on:

- locale,
- timezone,
- environment variables,
- random seed,
- file iteration order,
- hash seed,
- absolute source paths,
- user name,
- machine name,
- current date/time, unless versioning intentionally requires it.

---

## 6.6 Sanitizers

CI must run:

- AddressSanitizer,
- UndefinedBehaviorSanitizer,
- ThreadSanitizer where concurrency exists,
- MemorySanitizer where supported and relevant,
- debug assertions,
- contract checks if available.

CEP-0 code must be clean under all enabled sanitizers.

Sanitizers are not sufficient for cycle-exact verification, but they are necessary for correctness.

---

# 7. Source organization

## 7.1 Hot/cold separation

Hot code and cold code must be separated.

Recommended namespace layout:

```cpp
namespace cep::hot {}
namespace cep::cold {}
namespace cep::target {}
namespace cep::detail {}
```

Hot code should not depend on cold code except through explicit, documented, cold-entry interfaces.

Cold code may call hot code.

Hot code should not call cold code.

Examples of cold calls banned from hot code:

- logging,
- formatting,
- exception throwing,
- file I/O,
- allocation,
- mutex locking,
- dynamic loading,
- environment queries.

---

## 7.2 Target abstraction

Target-specific behavior must be isolated.

Recommended:

```cpp
namespace cep::target {
    inline constexpr std::size_t cache_line_bytes = CEP_TARGET_CACHE_LINE_BYTES;
    inline constexpr std::size_t page_bytes = CEP_TARGET_PAGE_BYTES;
    inline constexpr bool little_endian = CEP_TARGET_LITTLE_ENDIAN;
}
```

Target-specific code must not leak into generic hot code.

Bad:

```cpp
if (is_x86) {
    ...
}
```

Good:

```cpp
target::do_memory_barrier();
```

or:

```cpp
template <Target T>
void lower_instruction(const Instruction& insn);
```

---

## 7.3 Module boundaries

Modules should be used for all first-party code.

Module interfaces should export only stable API.

Implementation details should live in module partitions or implementation units.

Modules must not leak macros.

Modules must not depend on include order.

Modules must not require the consumer to define configuration macros before importing unless documented.

---

# 8. Detailed C++26 language feature policy

This section explains which language features to use, when to use them, why to use them, and when not to use them.

The general rule is:

> If a feature is not explicitly allowed here, it is restricted in CEP-0 until proven safe and measured.

---

## 8.1 Modules

### What they are

Modules replace textual header inclusion with compiled interface units.

### Use

Use modules for all first-party components.

Use modules to:

- define public interfaces,
- hide implementation details,
- reduce accidental macro leakage,
- improve build determinism,
- improve compile-time isolation.

### Why

Modules are cleaner than headers because they:

- avoid repeated textual inclusion,
- avoid include-order bugs,
- reduce macro pollution,
- make dependencies more explicit,
- support better tooling.

### When not to use

Do not use modules as a thin wrapper around chaotic headers.

Do not create module interfaces that re-export everything indiscriminately.

Do not use module interface units for generated code unless the generator is deterministic and reviewed.

### CEP comment requirements

Every module interface should have:

```cpp
// CEP:WHAT: Module interface for ...
// CEP:WHY: Provides ...
// CEP:STATUS: complete
// CEP:FAILURE: none
// CEP:ASSUMES: ...
// CEP:COST: compile-time only
// CEP:EVIDENCE: build graph / review
```

---

## 8.2 Header units

### What they are

Header units allow legacy headers to be imported instead of included.

### Use

Use header units to isolate third-party or legacy C headers.

### Why

They reduce macro leakage and can improve build consistency.

### When not to use

Do not use header units as the primary architecture if native modules are possible.

Do not import unstable generated headers into hot module interfaces.

Do not allow header units to hide missing dependencies.

---

## 8.3 Namespaces

### Use

All project code must be inside namespaces.

Use nested namespaces to express architecture:

```cpp
namespace cep::codegen {}
namespace cep::ir {}
namespace cep::target::arm64 {}
```

### Why

Namespaces prevent name collisions and communicate structure.

### When not to use

Do not use `using namespace` in module interfaces.

Do not use `using namespace std;` anywhere.

Do not use namespace aliases to hide important origin information in public APIs.

### Rules

- No `using namespace` in headers/module interfaces.
- `using namespace` may be allowed inside function bodies in implementation units, but only if it does not hurt clarity.
- `using enum` is allowed in limited scope when it improves clarity.

---

## 8.4 Preprocessor

### Policy

The preprocessor is banned for logic.

Allowed uses:

- include guards only where modules are not used,
- feature-test gating,
- target configuration macros,
- compiler workaround macros if documented,
- version macros.

Banned uses:

- macro-generated control flow,
- macro DSLs,
- macro-based reflection,
- macro-based serialization,
- macro-based loops,
- macro-based function generation,
- macro-based type generation, except where required by compiler bug workarounds.

### Why

Macros hide syntax, defeat type checking, defeat scoping, and make diagnostics worse.

### When macros are allowed

Macros are allowed only when:

- there is no language alternative,
- the macro is isolated,
- the macro has a `CEP_` prefix,
- the macro is documented,
- the macro is tested,
- the macro does not generate hidden control flow.

---

## 8.5 `auto`, `decltype`, and CTAD

### Use

Use `auto` when:

- the type is obvious from context,
- the type is long and does not matter semantically,
- avoiding truncation is important,
- generic programming requires it.

Use `decltype` and `decltype(auto)` when:

- exact type deduction is required,
- writing the type manually would be fragile.

Use class template argument deduction only when:

- the deduced type is obvious,
- there is no surprising ownership change,
- the deduction guide is explicit and reviewed.

### Why

These features reduce verbosity and prevent accidental narrowing.

### When not to use

Do not use `auto` when the exact type matters for:

- ABI,
- serialization,
- binary layout,
- overflow behavior,
- signedness,
- width,
- alignment,
- API clarity.

Do not use CTAD for owning resource types unless the deduction guide is explicit.

Bad:

```cpp
auto x = get_value();
```

Good when type matters:

```cpp
std::uint32_t x = get_value();
```

---

## 8.6 Structured bindings

### Use

Use structured bindings to decompose:

- pairs,
- tuples,
- structs,
- arrays,
- map iteration results.

### Why

They improve readability and reduce accidental misuse of tuple indices.

### When not to use

Do not use structured bindings when:

- they hide copies,
- they bind large objects by value,
- they create unused variables in hot code,
- they obscure lifetimes.

Use reference bindings when needed:

```cpp
auto&& [key, value] = *it;
```

---

## 8.7 Designated initializers

### Use

Use designated initializers for aggregate configuration structs.

Example:

```cpp
struct SchedulerConfig {
    bool enable_ra;
    bool enable_ls;
    std::size_t max_pressure;
};

constexpr SchedulerConfig cfg{
    .enable_ra = true,
    .enable_ls = false,
    .max_pressure = 64,
};
```

### Why

Designated initializers prevent positional mistakes and make configuration explicit.

### When not to use

Do not use them for:

- non-aggregates,
- types with hidden constructors,
- types where initialization order has side effects.

---

## 8.8 Aggregate initialization

### Use

Use aggregate initialization for plain data structures.

### Why

It is explicit, simple, and avoids constructor overhead.

### When not to use

Do not use aggregate initialization when:

- invariants must be enforced,
- construction can fail,
- resource ownership must be validated,
- initialization order is subtle.

If a type has invariants, give it a constructor or factory function.

---

## 8.9 `std::initializer_list`

### Use

Use `std::initializer_list` only in cold code or convenience APIs.

### Why

It is readable for small literal lists.

### When not to use

Do not use it in CEP-0 unless the generated code is measured.

Do not use it for large data.

Do not use it where allocation or temporary array creation is unacceptable.

---

## 8.10 `constexpr`

### Use

Use `constexpr` for:

- constants,
- lookup tables,
- compile-time computation,
- configuration values,
- math that can be done at compile time.

### Why

`constexpr` moves cost to compile time and can produce literal zero runtime cost.

### When not to use

Do not mark functions `constexpr` as decoration.

Do not use `constexpr` functions that perform dynamic allocation at compile time unless the compiler and library support it and the compile-time cost is controlled.

Do not rely on constant evaluation if the function can also run at runtime unless behavior is identical.

---

## 8.11 `consteval`

### Use

Use `consteval` for functions that must only run at compile time.

### Why

It guarantees no runtime residue.

### When not to use

Do not use `consteval` for functions that may need to run at runtime.

Do not use `consteval` if the function depends on runtime configuration.

---

## 8.12 `constinit`

### Use

Use `constinit` for global variables that are initialized at compile time but may be mutable.

### Why

It prevents dynamic initialization order bugs.

### When not to use

Do not use `constinit` for variables that can be `constexpr`.

Do not use `constinit` for variables with nontrivial destructors unless justified.

---

## 8.13 `if consteval`

### Use

Use `if consteval` to separate compile-time and runtime behavior.

### Why

It is clearer than older constant-evaluation checks.

### When not to use

Do not use it to create different observable semantics without documentation.

If compile-time and runtime behavior differ, the difference must be explained in comments.

---

## 8.14 Concepts

### Use

Use concepts to constrain templates.

Use concepts to express:

- numeric requirements,
- iterator requirements,
- callable requirements,
- layout requirements,
- target requirements,
- compile-time configuration requirements.

### Why

Concepts improve diagnostics and prevent invalid instantiations.

They are zero runtime cost.

### When not to use

Do not create overly complex concept chains that explode compile time.

Do not use concepts to encode runtime policy unless the policy is compile-time decidable.

Do not use concepts as a substitute for runtime validation.

---

## 8.15 Templates

### Use

Use templates for static polymorphism in hot code.

Templates are preferred over virtual dispatch in CEP-0.

### Why

Templates can inline and remove indirect dispatch.

### When not to use

Do not allow template instantiation explosion.

Do not use deeply recursive template metaprogramming in hot compile paths unless compile-time cost is measured.

Do not hide control flow in template specialization unless documented.

Template instantiations must be auditable.

---

## 8.16 Fold expressions

### Use

Use fold expressions for variadic operations where the operation is obvious.

### Why

They are concise and often generate good code.

### When not to use

Do not use fold expressions for complex control flow.

Do not use them when evaluation order matters and is not obvious.

---

## 8.17 Lambdas

### Use

Use lambdas for local function objects.

Use stateless lambdas in hot code when possible.

### Why

Lambdas inline well and avoid named function clutter.

### When not to use

Do not use lambdas with:

- complex captures,
- mutable hidden state,
- references with unclear lifetimes,
- large captures,
- runtime polymorphism,
- side effects in hot loops, unless explicitly documented.

Avoid:

```cpp
auto f = [x, y, z]() mutable { ... };
```

in CEP-0 unless the state machine is explicit.

---

## 8.18 Generic lambdas and template lambdas

### Use

Use generic lambdas for local generic algorithms.

### Why

They reduce boilerplate.

### When not to use

Do not use them if they obscure the exact type being processed.

Do not use them if they cause excessive instantiation.

---

## 8.19 Deducing this / explicit object parameters

### Use

Use deducing this when:

- recursive lambdas are needed,
- overload sets are simplified,
- explicit object parameter improves clarity.

### Why

It can reduce boilerplate and make overload control cleaner.

### When not to use

Do not use it in hot code without inspecting generated code.

Do not use it if it makes call semantics unclear.

---

## 8.20 Attributes

Attributes must be used carefully.

### `[[nodiscard]]`

Required for:

- error types,
- status types,
- factory functions,
- resource handles,
- validation functions.

Do not remove `[[nodiscard]]` to silence warnings.

### `[[fallthrough]]`

Required when switch cases intentionally fall through.

Do not rely on comments alone.

### `[[maybe_unused]]`

Allowed for intentionally unused variables in templates or debug-only code.

Do not use it to hide dead code.

### `[[deprecated]]`

Use for deprecated APIs with a message.

Do not allow deprecated APIs in CEP-0.

### `[[likely]]` and `[[unlikely]]`

Restricted.

Use only when profiling evidence exists.

Do not use them as aesthetic hints.

### `[[assume]]`

Restricted.

Use only when:

- the assumption is proven,
- debug assertion checks it,
- the assumption is documented,
- failure behavior is defined.

Never use `[[assume]]` as validation.

### `[[no_unique_address]]`

Conditional.

Use for empty allocator/tag members when ABI impact is understood.

Do not use in shared libraries without ABI review.

---

## 8.21 `static_assert`

### Use

Use `static_assert` for every compile-time assumption.

Examples:

- type width,
- alignment,
- endianness,
- layout,
- ABI compatibility,
- enum values,
- feature availability.

### Why

`static_assert` is literal zero runtime cost and makes assumptions visible.

### Rules

Every `static_assert` must have a meaningful message.

Bad:

```cpp
static_assert(sizeof(T) == 4);
```

Good:

```cpp
static_assert(sizeof(T) == 4, "T must be exactly 32 bits for binary format compatibility");
```

---

## 8.22 Contracts

If your C++26 toolchain provides contracts, use them.

### Use

Use contracts for:

- preconditions,
- postconditions,
- invariants.

### Why

Contracts make assumptions explicit and can be checked in debug or audit builds.

### When not to use

Do not use contracts for:

- side effects,
- logging in hot code,
- allocation,
- runtime error handling,
- replacing proper validation,
- changing observable behavior.

Contract checking must be configurable.

For CEP-0 release builds, contracts must either:

- be compiled out, or
- trap deterministically.

They must not allocate, format, or throw.

---

## 8.23 Static reflection

If your C++26 toolchain provides static reflection, treat it as a powerful but dangerous feature.

### Use

Use static reflection for:

- compile-time code generation,
- enum-to-string tables,
- serialization metadata,
- visitor generation,
- invariant checking,
- documentation generation,
- compile-time validation.

### Why

Static reflection can be zero runtime cost if it generates compile-time tables or inline functions.

### When not to use

Do not use static reflection if:

- generated code is not reviewed,
- generated code is not tested,
- generated code introduces hidden branches,
- generated code explodes compile time,
- generated code is difficult to debug,
- generated code depends on nondeterministic reflection ordering.

Generated code is not exempt from CEP&CC. It must satisfy the same rules as handwritten code.

---

## 8.24 Pattern matching

If your C++26 toolchain provides pattern matching, use it conditionally.

### Use

Use pattern matching for:

- closed state machines,
- tagged unions,
- opcode dispatch,
- IR node classification,
- exhaustive enum handling.

### Why

Pattern matching can improve clarity and generate jump tables.

### When not to use

Do not use pattern matching when:

- patterns allocate,
- patterns call opaque predicates,
- patterns hide side effects,
- patterns create temporary copies,
- pattern guards make branch prediction unclear,
- codegen is worse than explicit switch.

For CEP-0, inspect generated assembly.

---

## 8.25 Coroutines

### Policy

Coroutines are restricted.

### Use

Use coroutines only for:

- asynchronous orchestration,
- generator-like cold pipelines,
- state machines where clarity outweighs cost.

### Why

Coroutines can make asynchronous control flow easier to read.

### When not to use

Do not use coroutines in CEP-0 unless all of the following are true:

- no heap allocation occurs,
- promise type is explicit,
- allocator behavior is deterministic,
- resume points are deterministic,
- destruction is deterministic,
- generated state machine is measured,
- no hidden locking occurs.

Coroutines often hide:

- allocation,
- indirect resume,
- heap frames,
- destructor ordering,
- cancellation behavior.

Therefore they are banned by default in hot code.

---

## 8.26 Exceptions

### Policy

Exceptions are restricted.

### Use

Exceptions may be used in CEP-1 if:

- the project explicitly enables exceptions,
- exceptions are not used for control flow,
- destructors are noexcept,
- exception objects are small and non-allocating,
- hot boundaries are exception-free.

### Why

Exceptions can simplify cold error handling.

### When not to use

Exceptions are banned in CEP-0.

Do not use exceptions for:

- expected failures,
- parsing failures,
- validation failures,
- resource exhaustion,
- control flow,
- hot-path diagnostics,
- destructors,
- move constructors that must not fail,
- allocator failure in hot code.

Use `std::expected`, status codes, or result types instead.

---

## 8.27 RTTI

### Policy

RTTI is banned in hot code.

### Use

RTTI may be used in cold diagnostic or serialization code if required.

### Why

RTTI can simplify dynamic type queries in cold code.

### When not to use

Do not use RTTI in CEP-0.

Do not use `dynamic_cast` in hot paths.

Do not use `typeid` for dispatch in hot paths.

Use static dispatch, tagged enums, or concepts instead.

---

## 8.28 Virtual functions

### Policy

Virtual functions are banned in CEP-0 unless waived.

### Use

Use virtual functions for:

- plugin interfaces,
- cold abstraction boundaries,
- replaceable tools,
- diagnostic hooks.

### Why

Virtual functions provide runtime polymorphism.

### When not to use

Do not use virtual functions in:

- inner loops,
- dispatch loops,
- IR traversal hot paths,
- instruction selection,
- register allocation,
- renderer hot paths,
- audio callbacks.

Virtual dispatch hides indirect branch cost and prevents inlining.

Preferred alternatives:

- templates,
- concepts,
- CRTP,
- tagged unions,
- enums,
- function pointer tables,
- compile-time dispatch.

---

## 8.29 `new` and `delete`

### Policy

`new` and `delete` are banned in CEP-0.

### Use

Use `new` only in initialization phases or allocator implementations.

### Why

Dynamic allocation is expensive and nondeterministic.

### When not to use

Do not allocate after initialization in hot code.

Use:

- stack allocation,
- arena allocation,
- fixed buffers,
- `std::inplace_vector`,
- static storage.

---

## 8.30 Move semantics

### Use

Use move semantics for transferring ownership of resources.

### Why

Move semantics avoid unnecessary copies.

### Rules

- Move constructors should be `noexcept` when possible.
- Move assignment should leave objects in a valid but unspecified state.
- Moved-from objects must not be used except to destroy or reassign.
- Hot code should avoid move operations that hide deallocation.

---

## 8.31 Perfect forwarding

### Use

Use perfect forwarding in factory functions and emplacement APIs.

### Why

It avoids copies and preserves value category.

### When not to use

Do not use perfect forwarding when:

- the forwarded type is unclear,
- diagnostics become unreadable,
- hot code becomes dependent on template instantiation,
- forwarding hides allocation.

---

## 8.32 Operator overloading

### Use

Overload operators only when the operator meaning is conventional.

Examples:

- arithmetic types,
- iterators,
- mathematical vectors,
- strongly typed units.

### Why

Natural operator use can improve clarity.

### When not to use

Do not overload operators to create DSLs.

Do not overload operators that hide:

- allocation,
- I/O,
- locking,
- formatting,
- network calls,
- filesystem calls.

Do not overload `&&`, `||`, or `,`.

---

## 8.33 User-defined literals

### Use

User-defined literals may be used for strongly typed units:

- bytes,
- cycles,
- hertz,
- milliseconds,
- degrees.

### Why

They improve expressiveness and prevent unit mistakes.

### When not to use

Do not use them if they hide runtime work.

Do not use them for parsing complex strings.

Do not use them in hot code if they allocate.

---

## 8.34 Enumerations

### Use

Use `enum class` for all enumerations.

Do not use unscoped enums unless interfacing with C.

### Why

Scoped enums prevent implicit conversion and name pollution.

### Rules

- Give enums explicit underlying type if binary size matters.
- Use `std::to_underlying` for conversion.
- Do not cast raw integers to enums without validation.

---

## 8.35 `using enum`

### Use

Use `using enum` in local scopes where it improves readability.

### When not to use

Do not use `using enum` in module interfaces.

Do not use it in large scopes where it creates ambiguity.

---

## 8.36 Three-way comparison

### Use

Use `operator<=>` when:

- ordering is meaningful,
- the type is value-like,
- comparison is simple.

### Why

It reduces boilerplate.

### When not to use

Do not use three-way comparison if:

- comparison is expensive,
- comparison is nondeterministic,
- comparison depends on locale,
- comparison depends on uninitialized memory,
- comparison is not total.

For hot code, compare only fields that matter and document cost.

---

## 8.37 `noexcept`

### Use

Mark functions `noexcept` when they truly cannot throw.

Use `noexcept` for:

- move constructors,
- move assignment,
- destructors,
- swap,
- low-level accessors,
- hot functions when exceptions are disabled.

### Why

`noexcept` improves optimization and exception safety.

### Rules

Do not lie.

If a function can throw, do not mark it `noexcept`.

If a function is `noexcept` but calls potentially throwing code, that is a defect.

---

## 8.38 `volatile`

### Policy

`volatile` is restricted.

### Use

Use `volatile` only for memory-mapped I/O or hardware registers.

### When not to use

Do not use `volatile` for:

- concurrency,
- atomics,
- timing,
- preventing optimization of benchmarks,
- preventing compiler reordering in lock-free code.

Use `std::atomic` for concurrency.

---

## 8.39 Inline assembly

### Policy

Inline assembly is restricted and must be isolated.

### Use

Use inline assembly only when:

- a required instruction is not exposed by the compiler,
- exact instruction sequence is required,
- performance-critical sequence cannot be generated reliably.

### Why

Inline assembly gives exact control.

### When not to use

Do not use inline assembly in generic code.

Do not use it for trivial operations the compiler can do well.

Do not use it without documenting:

- clobbers,
- inputs,
- outputs,
- alignment,
- side effects,
- target constraints,
- cycle cost.

Inline assembly must live in target-specific modules.

---

## 8.40 Alignment

### Use

Use `alignas` to enforce alignment.

Use alignment for:

- SIMD,
- cache-line separation,
- DMA buffers,
- lock-free structures.

### Why

Alignment affects performance and correctness.

### Rules

Do not assume alignment.

Prove alignment with:

- `alignas`,
- allocator guarantees,
- static assertions,
- debug checks.

Do not use `reinterpret_cast` to infer alignment without checks.

---

## 8.41 `std::assume_aligned` equivalent

If using aligned pointer hints:

### Use

Use only when alignment is proven.

### Why

It can improve vectorization.

### When not to use

Do not use alignment hints without debug assertion or static proof.

An incorrect alignment hint is undefined behavior.

---

## 8.42 `thread_local`

### Policy

`thread_local` is restricted.

### Use

Use `thread_local` for:

- per-thread arenas,
- per-thread buffers,
- per-thread diagnostic state.

### Why

It can avoid false sharing and locks.

### When not to use

Do not use `thread_local` in CEP-0 unless:

- initialization cost is known,
- access cost is measured,
- destruction cost is known,
- TLS model is understood.

Do not use `thread_local` for hidden lazy initialization.

---

## 8.43 Atomics

### Use

Use atomics for concurrency.

Use explicit memory orders.

### Why

Atomics prevent data races.

### When not to use

Do not use atomics in hot code unless necessary.

Do not use default `std::memory_order_seq_cst` in hot code without justification.

Do not use atomics for:

- logging counters that can be batched,
- metrics that can be thread-local,
- reference counting in hot loops unless measured.

Every atomic operation must document:

- memory order,
- ordering rationale,
- failure points,
- ABA considerations,
- lifetime assumptions.

---

## 8.44 Source character set and string literals

### Use

Use UTF-8 source encoding.

Use `u8`, `u`, `U` string literals only when encoding matters.

### Why

Text encoding assumptions are a common portability defect.

### When not to use

Do not assume `char` is signed.

Do not assume `char` can hold arbitrary Unicode.

Do not use narrow strings for user-visible text without explicit encoding policy.

---

# 9. Detailed C++26 standard library policy

This section covers major standard library feature classes.

General rule:

> If a library feature is not explicitly allowed here, it is restricted in CEP-0 until proven safe and measured.

---

## 9.1 `std::array`

### Use

Use `std::array` for fixed-size arrays.

### Why

It provides bounds-aware access without heap allocation.

### When not to use

Do not use it for runtime-sized data.

Do not use it for large objects on small stacks.

---

## 9.2 `std::vector`

### Use

Use `std::vector` in CEP-1 for dynamic storage.

Use `reserve` when final size is known.

### Why

It is the default dynamic sequence container.

### When not to use

Do not use `std::vector` in CEP-0 unless:

- capacity is reserved before entering hot code,
- no reallocation occurs,
- no exceptions are used,
- element type is trivially relocatable or proven safe.

Do not use `std::vector<bool>` in performance-sensitive code.

---

## 9.3 `std::inplace_vector` or equivalent bounded vector

### Use

Use bounded inline vectors for small collections that must not allocate.

### Why

They avoid heap allocation while retaining vector-like API.

### When not to use

Do not use them when maximum capacity is unknown.

Do not use them for large objects.

Document behavior on overflow.

---

## 9.4 `std::span`

### Use

Use `std::span` for non-owning contiguous views.

### Why

It makes bounds explicit and avoids raw pointer/size pairs.

### When not to use

Do not use `std::span` for ownership.

Do not store spans to temporaries.

Do not use dynamic-extent spans in CEP-0 if static extent is possible.

---

## 9.5 `std::mdspan`

### Use

Use `std::mdspan` for multidimensional non-owning views.

### Why

It makes layout and stride explicit.

### When not to use

Do not use dynamic layout objects in hot code unless measured.

Do not allow hidden bounds checks in CEP-0 release builds.

---

## 9.6 `std::mdspan` subview facilities

If available, use subviews carefully.

### Use

Use subviews for slicing matrices or tensors without copying.

### Why

They avoid allocation.

### When not to use

Do not use subviews if they create hidden temporaries or complex stride calculations in hot code.

---

## 9.7 `std::string`

### Use

Use `std::string` for owning text in cold code.

### Why

It is convenient and safe compared to raw C strings.

### When not to use

Do not use `std::string` in CEP-0.

Do not use it for:

- hot parsing,
- hot formatting,
- hot logging,
- hot diagnostics.

Use `std::string_view` for read-only text.

---

## 9.8 `std::string_view`

### Use

Use `std::string_view` for non-owning read-only text.

### Why

It avoids allocation and copying.

### When not to use

Do not store string views to temporaries.

Do not assume null termination.

Do not use string views for text that may be mutated.

---

## 9.9 `std::optional`

### Use

Use `std::optional` for values that may be absent.

### Why

It makes absence explicit without using pointers.

### When not to use

Do not use `std::optional` when:

- absence is an error,
- absence requires allocation,
- the contained type is large and hot,
- the optional branch is unpredictable and costly.

Do not use `std::optional` as a substitute for proper initialization.

---

## 9.10 `std::optional` reference-like facilities

If C++26 provides optional references:

### Use

Use optional references for nullable reference semantics.

### Why

They can be clearer than raw pointers.

### When not to use

Do not use them if they hide nullability.

Do not use them if pointer codegen is better and the pointer is already non-owning.

---

## 9.11 `std::expected`

### Use

Use `std::expected` for recoverable errors.

### Why

It avoids exceptions and makes failure explicit.

### Rules

- Error type must be small.
- Error type must not allocate.
- Error type must not throw.
- Error construction must be cheap.
- Error paths must be documented.

### When not to use

Do not use `std::expected` for impossible failures.

Do not use it for control flow that is expected in the normal path unless performance is measured.

---

## 9.12 `std::variant`

### Use

Use `std::variant` for closed sum types.

### Why

It is type-safe compared to unions.

### When not to use

Do not use `std::variant` in CEP-0 unless:

- discriminant access is measured,
- visitation codegen is inspected,
- no allocation occurs,
- no exceptions occur,
- active index changes are controlled.

Do not use recursive variants in hot code.

---

## 9.13 `std::any`

### Policy

Banned in hot code.

### Use

Only allowed in cold reflective tooling if absolutely necessary.

### Why banned

It hides type erasure, allocation, and indirect access.

---

## 9.14 `std::function`

### Policy

Banned in hot code.

### Use

Allowed only in cold callback registration.

### Why banned

It hides:

- type erasure,
- allocation,
- indirect calls,
- possible virtual-like dispatch.

Use templates, concepts, or function pointers instead.

---

## 9.15 `std::bind`

### Policy

Banned.

Use lambdas instead.

---

## 9.16 `std::reference_wrapper`

### Use

Use for containers of references or temporary reference wrappers.

### When not to use

Do not use it to hide lifetime problems.

Do not use it in public APIs unless reference semantics are obvious.

---

## 9.17 `std::tuple` and `std::pair`

### Use

Use for simple heterogeneous aggregates.

### Why

They avoid boilerplate for small return types.

### When not to use

Do not use large tuples in hot code.

Do not use tuple indices when named struct fields would be clearer.

If a tuple has semantic meaning, create a struct.

---

## 9.18 `std::bitset`

### Use

Use for fixed-size bit flags.

### Why

It is explicit and compact.

### When not to use

Do not use it when dynamic size is needed.

Do not use it for performance-critical bitmask operations if generated code is worse than manual integers.

---

## 9.19 `std::vector<bool>`

### Policy

Banned in performance-sensitive code.

Use `std::vector<std::uint8_t>` or custom bitmask with explicit layout.

---

## 9.20 Associative containers

### `std::map` / `std::set`

Use only when ordered tree semantics are required.

Avoid in hot code due to pointer chasing.

### `std::unordered_map` / `std::unordered_set`

Restricted.

Use only when:

- hash is deterministic,
- bucket count is fixed,
- rehashing is disabled or budgeted,
- collision behavior is documented,
- iteration order is not relied upon.

Banned in CEP-0 unless fully measured.

### `std::flat_map` / `std::flat_set` if available

Use for read-mostly sorted associative data.

Avoid for high mutation.

Document insertion and deletion cost.

---

## 9.21 `std::list` and `std::forward_list`

### Policy

Banned in hot code.

### Use

Only for rare cases requiring stable iterators and node-based insertion in cold code.

### Why banned

Pointer chasing and allocation are poor for performance.

---

## 9.22 `std::deque`

### Use

Use for double-ended queues in cold or CEP-1 code.

### When not to use

Avoid in CEP-0 due to chunked layout and indirect access.

---

## 9.23 `std::hive` or equivalent stable container

If available:

### Use

Use when element stability is required and allocation is controlled.

### When not to use

Do not use in CEP-0 unless:

- chunk layout is measured,
- pointer chasing is acceptable,
- allocation is bounded.

---

## 9.24 Algorithms

### Use

Use standard algorithms when their behavior is clear.

Examples:

- `std::copy`,
- `std::fill`,
- `std::move`,
- `std::transform`,
- `std::find`,
- `std::sort` in cold code.

### Why

They are well-tested and often optimized.

### When not to use

Do not use algorithms with capturing lambdas if they prevent inlining.

Do not use parallel algorithms in CEP-0.

Do not use algorithms that hide allocation or comparison cost.

---

## 9.25 Ranges

### Policy

Restricted.

### Use

Use ranges in CEP-1 or CEP-2 for readable transformations.

### Why

Ranges can express pipelines cleanly.

### When not to use

Do not use ranges in CEP-0 unless:

- generated assembly is inspected,
- no hidden temporaries exist,
- no hidden allocations exist,
- no hidden branches exist,
- no indirect calls exist.

Prefer explicit loops in hot code when performance matters.

---

## 9.26 Views

### Use

Use views for non-owning transformations in cold code.

### When not to use

Do not use complex view adaptors in hot code.

Do not use filters with expensive predicates in hot code unless measured.

---

## 9.27 Execution policies

### Policy

Banned in CEP-0.

### Use

Use only for offline batch processing where nondeterminism and scheduling are acceptable.

### Why banned

Execution policies introduce scheduling, synchronization, and nondeterminism.

---

## 9.28 `std::execution` senders/receivers if available

### Policy

Restricted.

### Use

Use for structured asynchronous orchestration outside hot paths.

### Why restricted

Async frameworks hide scheduling, allocation, and cancellation behavior.

### When not to use

Do not use in CEP-0.

Do not use for deterministic frame loops or interrupt paths.

---

## 9.29 Threads

### Use

Use `std::thread` or `std::jthread` for control-plane concurrency.

### When not to use

Do not create threads in hot code.

Do not use threads for short work unless measured.

Use `std::jthread` for scoped lifetime and cancellation where appropriate.

---

## 9.30 Mutexes and locks

### Policy

Banned in CEP-0.

### Use

Use mutexes for coarse-grained protection in cold code.

### Why banned

Locks introduce priority inversion, cache contention, and nondeterministic latency.

### When allowed

Allowed in CEP-1 if:

- lock scope is documented,
- deadlock analysis exists,
- lock ordering is documented,
- contention is bounded.

---

## 9.31 Condition variables

### Use

Use for thread coordination in cold or control-plane code.

### When not to use

Do not use in real-time hot paths.

Document spurious wakeup handling.

---

## 9.32 Latches, barriers, semaphores

### Use

Use for synchronization patterns where their semantics fit.

### When not to use

Do not use in CEP-0.

Document memory ordering and lifetime assumptions.

---

## 9.33 `std::atomic`

Already covered in language section, but library rules:

- Use explicit memory orders.
- Use `std::atomic_ref` only when necessary.
- Avoid atomic reference counting in hot code.
- Avoid atomic arithmetic for metrics in hot loops; use thread-local accumulation.

---

## 9.34 Hazard pointers and RCU if available

### Policy

Restricted.

### Use

Use only for specialized lock-free reclamation.

### When not to use

Do not use without rigorous proof and measurement.

Do not use in CEP-0 unless reclamation cost is budgeted.

---

## 9.35 `std::chrono`

### Use

Use for timing, clocks, and durations in cold or measurement code.

### Why

Portable time representation.

### When not to use

Do not call clock functions inside CEP-0 unless the clock source is budgeted and deterministic.

Do not use `std::chrono` for per-frame hot timestamps without measuring overhead.

---

## 9.36 `std::format`

### Policy

Banned in hot code.

### Use

Use for cold diagnostics and logs.

### Why banned

Formatting is expensive and often allocates.

---

## 9.37 `std::print` / `std::println`

### Policy

Banned in hot code.

### Use

Use for cold output.

### Why banned

I/O is expensive and nondeterministic.

---

## 9.38 Iostreams

### Policy

Banned in hot code.

### Use

Use only for legacy or cold diagnostics.

### Why banned

Iostreams can be heavy, locale-sensitive, and synchronized.

Prefer explicit binary I/O or cold logging interfaces.

---

## 9.39 `std::filesystem`

### Policy

Banned in hot code.

### Use

Use for file operations in cold code.

### Why banned

Filesystem operations involve syscalls, allocations, and nondeterminism.

---

## 9.40 `std::regex`

### Policy

Banned in hot code.

### Use

Use only for cold text processing if absolutely necessary.

### Why banned

Regex engines are expensive and often nondeterministic in performance.

Prefer explicit parsers.

---

## 9.41 Locale facilities

### Policy

Banned in hot code.

### Use

Use only when user-facing localization is required.

### Why banned

Locale behavior is expensive, stateful, and nondeterministic for performance.

---

## 9.42 Random number generation

### Policy

Restricted.

### Use

Use deterministic engines with explicit seeds for testing or simulation.

### When not to use

Do not use random number generation in CEP-0 unless:

- deterministic,
- bounded,
- measured,
- required by algorithm.

Do not use nondeterministic random devices in hot code.

---

## 9.43 Numeric facilities

Use:

- `std::bit_cast`,
- `std::byteswap`,
- `std::countl_zero`,
- `std::countr_zero`,
- `std::popcount`,
- `std::rotl`,
- `std::rotr`,
- `std::bit_ceil`,
- `std::bit_floor`,
- `std::bit_width`,
- `std::midpoint`,
- `std::numbers`.

### Why

These are explicit, portable, and often map to hardware.

### When not to use

Do not assume hardware support.

Gate target-specific intrinsics and provide fallbacks.

---

## 9.44 Math functions

### Use

Use math functions only when needed.

### Why restricted

Math functions may:

- allocate,
- set errno,
- have target-specific behavior,
- have unpredictable latency.

### Rules

- Document required precision.
- Document NaN/Inf behavior.
- Document errno behavior.
- Use `std::fma` only when intended.
- Avoid transcendental functions in CEP-0 unless budgeted.

---

## 9.45 Floating-point types

### Use

Use fixed-width floating-point types if available:

- `std::float32_t`
- `std::float64_t`
- `std::bfloat16_t`

### Why

They make precision explicit.

### When not to use

Do not use `long double` unless target support is documented.

Do not assume `float` or `double` sizes in binary formats.

---

## 9.46 `std::complex`

### Use

Use for complex arithmetic in cold or measured numeric code.

### When not to use

Do not use in CEP-0 unless codegen is measured.

---

## 9.47 `std::valarray`

### Policy

Should not be used.

Use explicit arrays, spans, or numeric libraries instead.

---

## 9.48 `std::linalg` if available

### Policy

Restricted.

### Use

Use only if backend kernels are audited.

### Why restricted

Linear algebra libraries can hide allocation, threading, and blocking behavior.

### When not to use

Do not use in CEP-0 without inspecting generated kernels.

---

## 9.49 Type traits

### Use

Use type traits for compile-time decisions.

### Why

Zero runtime cost.

### Rules

Use `std::is_trivially_copyable`, `std::is_nothrow_move_constructible`, etc., to enforce assumptions.

Do not use type traits to silently select dangerous behavior without comments.

---

## 9.50 `std::source_location`

### Use

Use for diagnostics and assertions.

### Why

Better than macros.

### When not to use

Do not store source locations in hot structures.

Do not pass them through CEP-0 inner loops.

---

## 9.51 `std::stacktrace`

### Policy

Cold-only.

### Use

Use for crash reporting.

### Why banned in hot code

Stacktrace capture is expensive.

---

## 9.52 Error handling facilities

Use:

- `std::error_code`,
- `std::error_category`,
- `std::system_error` in cold code,
- `std::expected` for recoverable errors.

Avoid exceptions in hot code.

---

## 9.53 Memory facilities

### Use

- `std::allocator` only in generic containers where unavoidable.
- `std::pmr` only with explicit arenas.
- `std::addressof` when overloading `&` is possible.
- `std::construct_at` / `std::destroy_at` in allocator-aware code.

### When not to use

Do not use polymorphic allocators in CEP-0 unless the resource is fixed and allocation is budgeted.

---

## 9.54 Smart pointers

### `std::unique_ptr`

Use for unique ownership.

Allowed in CEP-1.

Restricted in CEP-0 because deletion may be hidden.

### `std::shared_ptr`

Banned in hot code.

Atomic reference counting is expensive.

### `std::weak_ptr`

Banned in hot code.

Use only in cold ownership graphs.

### Intrusive reference counting

Allowed only if measured and explicitly implemented.

---

## 9.55 `std::function` and callable wrappers

Already covered, but important:

- Banned in CEP-0.
- Use templates/concepts in hot code.
- Use function pointers only when indirect call is budgeted.

---

## 9.56 `std::invoke`

### Use

Use for generic invocation in cold code.

### When not to use

Do not use if it obscures call target in hot code.

---

## 9.57 `std::mem_fn`

Banned.

Use lambdas.

---

## 9.58 `std::not_fn`

Use sparingly.

Do not use if it harms clarity.

---

## 9.59 `std::bind_front` / `std::bind_back`

Conditional.

Use only if clearer than lambda and no hidden allocation.

---

## 9.60 `std::integer_sequence`

Use for compile-time integer sequences.

Why: zero runtime cost.

Do not use to generate huge instantiation chains without compile-time budget.

---

## 9.61 `std::spanstream` or equivalent if available

### Use

Use for buffered text over fixed spans in cold or measured code.

### When not to use

Do not use for hot formatting.

---

## 9.62 `std::charconv`

### Use

Use for fast integer and floating-point conversion when needed.

### Why

It is generally faster than iostreams.

### When not to use

Do not use in CEP-0 unless measured.

Do not assume all formats are supported.

---

# 10. Comment standard

This is one of the most important parts of CEP&CC.

Comments must be:

- zero runtime cost,
- machine-parseable,
- maintained,
- explicit,
- failure-aware,
- assumption-aware,
- cost-aware,
- status-aware.

---

## 10.1 Literal zero-cost requirement

Comments must have literal zero runtime cost.

That means:

- comments are removed by the compiler,
- comments do not create runtime strings,
- comments do not create debug strings unless explicitly intended,
- comments do not affect ABI,
- comments do not affect code generation,
- comments do not create reflection metadata at runtime,
- comments do not create log messages by themselves.

If a comment is parsed by a tool, the generated artifact is not a comment. The generated artifact must satisfy all CEP&CC rules.

---

## 10.2 Required comment fields

Every nontrivial file, module, type, function, hot loop, unsafe block, stub, placeholder, partial implementation, and target-specific block must include these fields:

```cpp
// CEP:WHAT:
// CEP:WHY:
// CEP:STATUS:
// CEP:FAILURE:
// CEP:ASSUMES:
// CEP:COST:
// CEP:EVIDENCE:
```

Optional fields:

```cpp
// CEP:OWNER:
// CEP:TICKET:
// CEP:TARGET:
// CEP:SECURITY:
// CEP:PORTABILITY:
// CEP:REVIEW:
```

---

## 10.3 `CEP:WHAT`

This field describes what the entity is.

It must be a clear noun phrase or short paragraph.

Good:

```cpp
// CEP:WHAT: Decodes a 32-bit instruction into an opcode descriptor.
```

Bad:

```cpp
// decode
```

The WHAT field must not merely repeat the name.

Bad:

```cpp
// CEP:WHAT: decode_instruction function
```

Good:

```cpp
// CEP:WHAT: Decodes a 32-bit RISC instruction into opcode, operand, and privilege metadata.
```

---

## 10.4 `CEP:WHY`

This field explains why the entity exists and why this approach was chosen.

Good:

```cpp
// CEP:WHY: Table lookup is faster than nested switches for the 7-bit opcode space and keeps dispatch data-driven.
```

Bad:

```cpp
// CEP:WHY: fast
```

The WHY field must include rejected alternatives when the choice is non-obvious.

Example:

```cpp
// CEP:WHY: A sorted vector is used instead of unordered_map because the table is read-mostly and cache locality dominates lookup cost.
```

---

## 10.5 `CEP:STATUS`

This field must be one of:

```text
complete
partial
stub
placeholder
```

### Complete

```cpp
// CEP:STATUS: complete
```

Means:

- implemented,
- tested,
- documented,
- reviewed,
- measured if hot.

### Partial

```cpp
// CEP:STATUS: partial
```

Means:

- implemented for a known subset,
- missing cases are listed,
- owner/ticket exists.

Example:

```cpp
// CEP:STATUS: partial
// CEP:TODO(alice): CEP-314: Handle vector predicated instructions.
```

### Stub

```cpp
// CEP:STATUS: stub
```

Means:

- interface exists,
- body is intentionally minimal,
- behavior is not production-complete.

Stubs must fail loudly in debug.

Example:

```cpp
// CEP:STATUS: stub
// CEP:FAILURE: Debug assertion fires if called.
```

### Placeholder

```cpp
// CEP:STATUS: placeholder
```

Means:

- reserved for future implementation,
- should not be used in production paths,
- may not have meaningful behavior.

Placeholders must not be callable in release builds without explicit error handling.

---

## 10.6 `CEP:FAILURE`

This field lists failure points.

If there are no failure points, write:

```cpp
// CEP:FAILURE: none
```

Do not write vague phrases like:

```cpp
// should not fail
```

Good:

```cpp
// CEP:FAILURE: Returns parse_error::bad_opcode if opcode is outside the valid range. No allocation. No throw.
```

Good for hot loop:

```cpp
// CEP:FAILURE: none; input size is bounded and arithmetic uses wrapping u32 by design.
```

Failure points to consider:

- invalid input,
- empty input,
- oversized input,
- overflow,
- underflow,
- NaN,
- infinity,
- division by zero,
- misalignment,
- aliasing,
- dangling reference,
- allocation failure,
- syscall failure,
- timeout,
- interruption,
- race condition,
- deadlock,
- priority inversion,
- unsupported target,
- compiler divergence,
- hardware fault,
- contract violation.

---

## 10.7 `CEP:ASSUMES`

This field lists assumptions.

If there are no assumptions, write:

```cpp
// CEP:ASSUMES: none
```

Do not allow hard-coded assumptions.

Bad:

```cpp
// CEP:ASSUMES: x86-64, little endian
```

Good:

```cpp
// CEP:ASSUMES: target endianness is little; enforced by static_assert in cep::target.
```

Good:

```cpp
// CEP:ASSUMES: data is 4-byte aligned; checked by debug assertion.
```

Every assumption must be enforced by one of:

- `static_assert`,
- debug assertion,
- runtime check,
- contract,
- type constraint,
- target configuration,
- documented caller contract with tests.

---

## 10.8 `CEP:COST`

This field describes performance cost.

For cold code:

```cpp
// CEP:COST: cold; not performance-critical.
```

For compile-time code:

```cpp
// CEP:COST: compile-time only; no runtime instructions.
```

For hot code:

```cpp
// CEP:COST: 3 cycles/element on target cortex-m7, -O3, measured 2026-09-01.
```

Or:

```cpp
// CEP:COST: 12 cycles expected, 18 cycles worst-case on target arm64-a78, artifact bench-193.
```

If cost is not measured:

```cpp
// CEP:COST: not measured; not valid for CEP-0.
```

A CEP-0 function cannot be `complete` without measured cost.

---

## 10.9 `CEP:EVIDENCE`

This field points to proof.

Evidence may be:

- benchmark ID,
- unit test ID,
- fuzz test ID,
- disassembly artifact,
- compiler explorer link hash,
- review record,
- ticket ID.

Examples:

```cpp
// CEP:EVIDENCE: bench CEP-0019, asm artifact a41c9e2.
```

```cpp
// CEP:EVIDENCE: unit test cep::decode::test_opcode_table.
```

```cpp
// CEP:EVIDENCE: review 2026-09-12 by alice.
```

If there is no evidence, the code cannot be marked complete for hot paths.

---

## 10.10 `CEP:OWNER` and `CEP:TICKET`

Required for:

- partial,
- stub,
- placeholder,
- known defects,
- waivers.

Example:

```cpp
// CEP:OWNER: alice
// CEP:TICKET: CEP-512
```

Do not allow anonymous TODOs.

Bad:

```cpp
// TODO: fix later
```

Good:

```cpp
// CEP:TODO(alice): CEP-512: Handle predicated vector encodings.
```

---

## 10.11 `CEP:TARGET`

Use when code is target-specific.

Example:

```cpp
// CEP:TARGET: arm64
```

or:

```cpp
// CEP:TARGET: riscv64
```

This field must exist for:

- inline assembly,
- intrinsics,
- target-specific alignment,
- target-specific cache assumptions,
- target-specific instruction latency.

---

## 10.12 `CEP:SECURITY`

Use when security-sensitive behavior exists.

Examples:

- parsing untrusted input,
- handling secrets,
- cryptographic operations,
- privilege transitions,
- memory safety boundaries.

Example:

```cpp
// CEP:SECURITY: Input may be untrusted; all bounds are checked before read.
```

---

## 10.13 `CEP:PORTABILITY`

Use when behavior depends on portability concerns.

Examples:

- endianness,
- ABI,
- floating-point format,
- character encoding,
- file path semantics.

---

## 10.14 Comment anti-patterns

The following are defects:

### Repeating code

Bad:

```cpp
// increment i
++i;
```

### Vague performance claims

Bad:

```cpp
// fast path
```

Required:

```cpp
// CEP:COST: ...
// CEP:EVIDENCE: ...
```

### Comment-only assumptions

Bad:

```cpp
// assumes aligned
```

Required:

```cpp
// CEP:ASSUMES: aligned to 16 bytes; enforced by CEP_ASSERT.
```

### Commented-out code

Banned.

Use version control.

### Stale comments

Defect.

### Jokes or personal notes

Banned in normative code comments.

### Secrets

Banned.

### TODO without owner/ticket

Banned.

---

# 11. Hard-coded assumptions ban

This section expands the hard-coded assumption rule.

---

## 11.1 What counts as a hard-coded assumption?

Any literal or implicit belief that is not named and enforced.

Examples:

```cpp
if (size > 4096)
```

```cpp
alignas(64)
```

if 64 is not a named target constant.

```cpp
x & 63
```

if 63 assumes 64-byte cache line.

```cpp
sizeof(int) == 4
```

```cpp
sizeof(void*) == 8
```

```cpp
std::endian::native == std::endian::little
```

without static assertion.

---

## 11.2 Required handling

Every assumption must be handled in one of these ways.

### 1. Named constant

```cpp
namespace cep::target {
    inline constexpr std::size_t page_bytes = CEP_TARGET_PAGE_BYTES;
}
```

### 2. Static assertion

```cpp
static_assert(sizeof(std::uint32_t) == 4, "u32 must be exactly 4 bytes");
```

### 3. Debug assertion

```cpp
CEP_ASSERT(is_aligned(ptr, 16));
```

### 4. Runtime check

```cpp
if (!is_aligned(ptr, 16)) return error::misaligned;
```

### 5. Contract

If C++26 contracts are available:

```cpp
pre(is_aligned(ptr, 16));
```

### 6. Type constraint

Use types that make invalid states unrepresentable.

Example:

```cpp
template <std::size_t Alignment>
class AlignedPtr;
```

---

## 11.3 Magic numbers

Magic numbers are banned except for trivial arithmetic identities where meaning is obvious.

Even then, prefer named constants.

Bad:

```cpp
if (opcode == 0x7F)
```

Good:

```cpp
inline constexpr Opcode kVectorOpcode = static_cast<Opcode>(0x7F);
```

Better:

```cpp
enum class Opcode : std::uint8_t {
    vector = 0x7F,
};
```

---

# 12. Failure-point documentation

Every function must document failure behavior.

---

## 12.1 Failure classes

The comment must identify relevant classes:

- input validation failure,
- resource exhaustion,
- arithmetic overflow,
- arithmetic underflow,
- NaN,
- infinity,
- misalignment,
- aliasing violation,
- lifetime violation,
- allocation failure,
- syscall failure,
- concurrency race,
- deadlock,
- timeout,
- cancellation,
- interruption,
- unsupported feature,
- target mismatch,
- compiler divergence,
- hardware fault.

---

## 12.2 Failure behavior

For each failure, state what happens:

- returns error,
- traps,
- asserts,
- throws (if allowed),
- logs cold,
- aborts,
- retries,
- ignores safely.

Do not leave failure behavior implicit.

---

# 13. Cycle-exact measurement requirements

## 13.1 Measurement artifacts

For every CEP-0 function, store:

- source revision,
- compiler version,
- compiler flags,
- target CPU,
- target frequency state,
- input dataset,
- benchmark harness version,
- measured cycles,
- measured instructions,
- disassembly excerpt or hash.

---

## 13.2 Benchmark environment

Benchmarks should:

- pin threads,
- disable turbo where possible,
- use fixed frequency,
- isolate CPUs,
- disable background work,
- use huge pages if relevant,
- lock memory if relevant,
- warm caches if measuring steady state,
- flush caches if measuring cold behavior.

The benchmark configuration must be documented.

---

## 13.3 Cost categories

Cost comments should distinguish:

- best case,
- expected case,
- worst case,
- cache miss case,
- branch mispredict case,
- fault case.

Example:

```cpp
// CEP:COST: expected 14 cycles, worst 34 cycles with L1 miss, artifact bench-201.
```

---

## 13.4 Regression gates

CI must fail if:

- CEP-0 benchmark regresses beyond allowed threshold,
- disassembly changes unexpectedly,
- branch count changes unexpectedly,
- allocation appears in hot code,
- exceptions appear in hot code,
- virtual calls appear in hot code.

---

# 14. Clean-code requirements

## 14.1 Naming

Use one consistent style.

Recommended:

```cpp
namespace cep::codegen {}

class InstructionScheduler {};

struct RegisterMask {};

constexpr std::size_t kMaxOpcodeTableEntries = 512;

auto schedule_instruction() -> ScheduleResult;

std::int32_t frame_index;
```

Rules:

- types: `PascalCase`,
- functions/variables: `snake_case`,
- constants: `kPascalCase`,
- macros: `CEP_UPPER_SNAKE_CASE`,
- namespaces: `snake_case`.

No single-letter names except loop indices, template parameters, and mathematical conventions.

---

## 14.2 Ownership

Ownership must be explicit.

| Type | Meaning |
|---|---|
| `T` | value ownership |
| `T*` | non-owning, nullable |
| `T&` | non-owning, non-null |
| `std::unique_ptr<T>` | exclusive ownership |
| `std::shared_ptr<T>` | shared ownership, banned in hot code |
| `std::span<T>` | non-owning contiguous mutable view |
| `std::span<const T>` | non-owning contiguous read-only view |
| `std::string_view` | non-owning read-only text view |

Raw pointers must not own resources.

---

## 14.3 Const correctness

Default to `const`.

Use `constexpr` for compile-time constants.

Use `constinit` for global variables that are not `constexpr`.

Use `mutable` only with a comment explaining why mutation is logically const.

---

## 14.4 Explicitness

Required:

- `explicit` constructors unless copy/move,
- explicit integer widths,
- explicit casts,
- `noexcept` where guaranteed,
- `[[nodiscard]]` on status/error/factory functions.

Banned:

- C-style casts,
- implicit narrowing,
- implicit signed/unsigned comparisons,
- implicit conversion constructors,
- implicit exception paths in hot code.

Use:

```cpp
static_cast<T>
```

or named conversion functions.

---

## 14.5 Functions

Every function must answer:

1. What does it do?
2. What does it assume?
3. What can fail?
4. What is its cost?
5. Is it complete?

Recommended limits:

- one function, one responsibility,
- avoid functions over ~80 lines unless hot-loop structure requires it,
- avoid deep nesting,
- prefer early returns for error handling,
- no output parameters where a return is clearer,
- no in/out parameters unless required by performance and documented.

---

## 14.6 Headers and modules

Module interfaces must not:

- export macros,
- include unnecessary implementation details,
- leak private implementation types,
- depend on include order.

Use partitions for large components.

Use implementation units for non-public code.

---

# 15. Compiler-specific additions

If the codebase is itself a compiler, these additional rules apply.

---

## 15.1 Deterministic diagnostics

Diagnostics must not depend on:

- pointer addresses,
- hash iteration order,
- locale,
- time,
- environment,
- unstable file ordering.

Diagnostic output must be stable across runs.

---

## 15.2 Pass ordering

Compiler passes must be explicit and versioned.

No pass may silently depend on another pass’s output unless documented.

Pass pipelines must be testable in isolation.

---

## 15.3 IR stability

Intermediate representations must:

- be printable,
- be hashable deterministically,
- have stable IDs,
- avoid hidden target assumptions.

IR must not rely on pointer values for semantic identity.

---

## 15.4 Target hooks

All target-specific behavior must go through explicit target hooks.

No generic backend code may contain:

```cpp
if (is_x86) ...
```

Use target policy objects or concept-constrained target interfaces.

---

## 15.5 Compiler memory

Compiler allocations must use arena/pool allocators per compilation phase.

Do not use global `new` in passes.

---

# 16. Enforcement and CI

CI must enforce:

- C++26 mode,
- warnings as errors,
- sanitizer cleanliness,
- comment schema presence,
- no TODO without owner/ticket,
- no stub in CEP-0 without waiver,
- no placeholder in production hot path,
- benchmark regression gates,
- disassembly golden checks,
- no magic constants lint,
- no banned features in hot code,
- no hard-coded assumptions lint.

---

# 17. Review checklist

A change is compliant only if all are true.

## Build

- [ ] Compiles as C++26.
- [ ] All optional features are feature-test gated.
- [ ] Warnings as errors.
- [ ] Sanitizers clean.
- [ ] No undefined behavior.

## Performance

- [ ] No hidden allocation in hot code.
- [ ] No exceptions in hot code.
- [ ] No RTTI in hot code.
- [ ] No virtual dispatch in hot code.
- [ ] No I/O in hot code.
- [ ] No formatting in hot code.
- [ ] No locks in hot code.
- [ ] All hot branches documented.
- [ ] All hot loops have measured cost.

## Clean code

- [ ] Ownership is explicit.
- [ ] Lifetimes are explicit.
- [ ] Error handling is explicit.
- [ ] No magic constants.
- [ ] No commented-out code.
- [ ] No stale comments.
- [ ] All public APIs are `[[nodiscard]]` where appropriate.

## Comments

- [ ] `CEP:WHAT` present.
- [ ] `CEP:WHY` present.
- [ ] `CEP:STATUS` present.
- [ ] `CEP:FAILURE` present.
- [ ] `CEP:ASSUMES` present.
- [ ] `CEP:COST` present for performance-relevant code.
- [ ] `CEP:EVIDENCE` present for measured claims.

## Assumptions

- [ ] No hard-coded endianness.
- [ ] No hard-coded alignment.
- [ ] No hard-coded cache line size.
- [ ] No hard-coded page size.
- [ ] No hard-coded ABI assumptions.
- [ ] No hard-coded floating-point behavior.
- [ ] All assumptions are enforced or cited.

---

# 18. Example: compliant CEP&CC function

```cpp
// CEP:WHAT: Computes a 64-bit additive checksum over a contiguous u32 buffer.
// CEP:WHY: Control-plane validation needs a cheap, allocation-free checksum.
// CEP:STATUS: complete
// CEP:FAILURE: Returns kChecksumEmpty for empty input. No allocation. No UB.
// CEP:ASSUMES: data.data() is 4-byte aligned; enforced by debug assert.
// CEP:COST: 1 cycle/element on target cortex-m7, -O3, measured 2026-09-01.
// CEP:EVIDENCE: bench CEP-0019, asm artifact a41c9e2.
[[nodiscard]]
constexpr auto compute_checksum(std::span<const std::uint32_t> data) noexcept
    -> std::uint64_t
{
    // CEP:WHAT: Empty-input sentinel.
    // CEP:WHY: Lets caller distinguish empty buffer from zero checksum.
    // CEP:STATUS: complete
    // CEP:FAILURE: none
    // CEP:ASSUMES: none
    // CEP:COST: constant
    // CEP:EVIDENCE: unit test cep::checksum::empty
    if (data.empty()) {
        return kChecksumEmpty;
    }

    CEP_ASSERT(
        (reinterpret_cast<std::uintptr_t>(data.data()) % alignof(std::uint32_t)) == 0
    );

    std::uint64_t sum = 0;

    // CEP:WHAT: Main accumulation loop.
    // CEP:WHY: 64-bit accumulator prevents overflow for any bounded input size.
    // CEP:STATUS: complete
    // CEP:FAILURE: none
    // CEP:ASSUMES: data.size() <= kMaxChecksumElements; checked by caller.
    // CEP:COST: 1 cycle/element measured.
    // CEP:EVIDENCE: bench CEP-0019
    for (std::size_t i = 0; i != data.size(); ++i) {
        sum += data[i];
    }

    return sum;
}
```

---

# 19. Example: stub

```cpp
// CEP:WHAT: Lowers target-specific vector intrinsics.
// CEP:WHY: Required for vector codegen, not yet implemented.
// CEP:STATUS: stub
// CEP:FAILURE: Debug assertion fires if called in debug. Release returns unsupported error.
// CEP:ASSUMES: only called from cold lowering phase.
// CEP:COST: not applicable; stub.
// CEP:EVIDENCE: ticket CEP-512.
[[nodiscard]]
auto lower_vector_intrinsics([[maybe_unused]] const VectorOp& op) noexcept
    -> std::expected<LoweredOp, LowerError>
{
    CEP_ASSERT(false && "vector lowering stub");
    return std::unexpected(LowerError::unsupported);
}
```

---

# 20. Example: placeholder

```cpp
// CEP:WHAT: Reserved hook for future register pressure feedback.
// CEP:WHY: Scheduler API must remain stable while allocator integration is designed.
// CEP:STATUS: placeholder
// CEP:FAILURE: static_assert if instantiated in production build.
// CEP:ASSUMES: no production call sites.
// CEP:COST: zero; not emitted.
// CEP:EVIDENCE: design doc CEP-ARCH-009.
```

---

Added. The following are new normative chapters to append to **CEP&CC 0.1**.

These additions introduce:

1. **Security requirements**.
2. **Literal optimal code definition**.
3. **Multi-language companion policy** for:
   - Rust,
   - C,
   - Zig,
   - Python/Lua tooling.

These chapters are written as direct additions to the existing standard.

---

# 22. Security

Security is a first-class correctness requirement in CEP&CC.

A function is not compliant if it is fast but exploitable.

Security rules apply to all code classes, with stricter rules for CEP-0 and FFI boundaries.

---

## 22.1 Security objective

The security objective is:

> No input, environment state, toolchain artifact, or FFI boundary may cause undefined behavior, memory unsafety, privilege escalation, secret leakage, denial of service, or silent corruption beyond the documented failure policy.

Security defects include:

- buffer overflow,
- out-of-bounds read,
- use-after-free,
- double-free,
- uninitialized read,
- uninitialized write,
- integer overflow,
- signed overflow,
- unchecked truncation,
- stack overflow,
- uncontrolled recursion,
- format string injection,
- path traversal,
- command injection,
- deserialization attack,
- TOCTOU race,
- side-channel leakage,
- secret leakage in logs,
- secret leakage in error messages,
- untrusted allocator control,
- untrusted code generation,
- supply-chain compromise,
- compiler/toolchain tampering.

---

## 22.2 Threat model requirement

Every component must have a threat model.

At minimum, the component must answer:

- What input is trusted?
- What input is untrusted?
- What boundaries exist?
- What privileges does the component have?
- What secrets does the component touch?
- What resources can be exhausted?
- What failure mode is acceptable under attack?
- What failure mode is forbidden under attack?

If no threat model exists, the component must treat all external input as untrusted.

---

## 22.3 Trust boundaries

Trust boundaries must be explicit.

Examples of trust boundaries:

- user input,
- network input,
- file input,
- IPC input,
- environment variables,
- command-line arguments,
- configuration files,
- plugin APIs,
- FFI calls,
- kernel interfaces,
- hypervisor interfaces,
- hardware registers,
- generated code,
- toolchain output,
- third-party libraries.

Data crossing a trust boundary must be validated before use.

Validation must include:

- size bounds,
- type bounds,
- alignment,
- encoding,
- lifetime,
- ownership,
- permissions,
- resource limits,
- semantic invariants.

A trust boundary must not be crossed by raw pointers, raw lengths, or unchecked enums without validation.

---

## 22.4 Memory safety

Memory safety is mandatory.

CEP&CC memory-safety rules:

- No out-of-bounds access.
- No use-after-free.
- No double-free.
- No uninitialized reads.
- No uninitialized writes.
- No dangling references.
- No dangling spans.
- No dangling string views.
- No hidden lifetime extension.
- No unsafe pointer arithmetic without bounds proof.
- No aliasing violations.
- No type punning through invalid casts.
- No stack overflow from recursion.
- No unbounded alloca-like behavior.
- No variable-length arrays.

In C++, use:

- `std::span` for contiguous views,
- `std::string_view` only with lifetime proof,
- `std::expected` for recoverable errors,
- RAII for resource ownership,
- static assertions for layout assumptions,
- sanitizers in CI.

In unsafe languages, unsafe blocks must be isolated and documented.

---

## 22.5 Input validation

All external input is untrusted until validated.

Input validation must be explicit.

Validation must answer:

- What is the minimum size?
- What is the maximum size?
- What is the required alignment?
- What is the required encoding?
- What is the required lifetime?
- What resource limits apply?
- What happens if validation fails?
- Does failure leak information?

Bad:

```cpp
parse_packet(data);
```

Good:

```cpp
auto packet = validate_packet(data);
if (!packet) return packet.error();
process_packet(*packet);
```

Validation functions must be documented with:

```cpp
// CEP:SECURITY: Validates untrusted network input.
// CEP:FAILURE: Returns error on malformed bounds. No allocation. No throw.
```

---

## 22.6 Integer safety

Integer misuse is a security defect.

Required rules:

- Use fixed-width integer types.
- Do not allow silent narrowing.
- Do not allow silent signed/unsigned mixing.
- Do not allow unchecked overflow.
- Do not allow unchecked underflow.
- Do not allow unchecked multiplication used for allocation sizing.
- Do not allow unchecked array index calculation.
- Do not allow unchecked pointer arithmetic.

Use:

- `std::uint8_t`,
- `std::uint16_t`,
- `std::uint32_t`,
- `std::uint64_t`,
- `std::int8_t`,
- `std::int16_t`,
- `std::int32_t`,
- `std::int64_t`,
- `std::size_t` for sizes,
- `std::ptrdiff_t` for differences.

Use safe comparison helpers:

- `std::cmp_less`,
- `std::cmp_equal`,
- `std::cmp_greater`,
- `std::in_range`.

If wrapping is intentional, it must be documented:

```cpp
// CEP:ASSUMES: u32 wrapping is intentional and part of checksum semantics.
```

If overflow is impossible, prove it:

```cpp
static_assert(kMaxEntries <= SIZE_MAX / sizeof(Entry));
```

---

## 22.7 Unsafe code

Unsafe code is restricted.

Unsafe code includes:

C++:

- raw pointer arithmetic,
- `reinterpret_cast`,
- union type punning where not permitted,
- inline assembly,
- `volatile` hardware access,
- manual lifetime management,
- placement new,
- custom allocator code.

Rust:

- `unsafe` blocks,
- raw pointers,
- FFI declarations,
- manual layout assumptions,
- `MaybeUninit`,
- inline assembly.

C:

- all pointer arithmetic,
- casts,
- unions,
- volatile,
- inline assembly.

Zig:

- pointer casts,
- `@ptrCast`,
- `@bitCast`,
- `@intFromPtr`,
- volatile loads/stores,
- inline assembly.

Unsafe code must have:

```cpp
// CEP:SECURITY: unsafe block
// CEP:WHAT:
// CEP:WHY:
// CEP:FAILURE:
// CEP:ASSUMES:
// CEP:COST:
// CEP:EVIDENCE:
```

Unsafe code must be isolated in small modules.

Unsafe code must not leak unsafe invariants into safe APIs.

---

## 22.8 FFI security

FFI is a security boundary.

FFI rules:

- Every FFI type must have explicit layout.
- Every FFI pointer must be validated where possible.
- Every FFI length must be validated.
- Every FFI enum must be validated before conversion.
- Every FFI callback must be documented.
- Every FFI error contract must be documented.
- Every FFI allocation ownership must be documented.
- Every FFI deallocation owner must be documented.
- Every FFI string encoding must be documented.
- Every FFI struct must be `repr(C)` or equivalent.
- Every FFI function must specify calling convention.
- Every FFI function must be `noexcept`/`extern "C"` or equivalent unless intentionally propagating exceptions, which is banned in CEP-0.

Do not assume safety guarantees cross language boundaries.

Rust references, C pointers, Zig slices, and C++ spans all lose validity guarantees at FFI boundaries unless explicitly checked.

---

## 22.9 Secrets and side channels

Secrets require special treatment.

Secrets include:

- cryptographic keys,
- passwords,
- tokens,
- session identifiers,
- private user data,
- hardware secrets,
- signing keys,
- decrypt keys,
- authentication material.

Rules:

- Secrets must not be logged.
- Secrets must not be formatted into error messages.
- Secrets must not appear in crash dumps unless redacted.
- Secrets must not be copied unnecessarily.
- Secrets must be zeroized according to policy if required.
- Secret-dependent branches are banned in cryptographic hot paths unless explicitly allowed.
- Secret-dependent memory indexing is banned in constant-time paths.
- Timing side channels must be documented.
- Cache side channels must be considered.
- Speculative execution side channels must be considered for security-critical targets.

Security-sensitive code must state:

```cpp
// CEP:SECURITY: constant-time path; no secret-dependent branches.
```

or:

```cpp
// CEP:SECURITY: not constant-time; must not process secret material.
```

---

## 22.10 Denial of service

CEP&CC security treats resource exhaustion as a security defect.

Components must define limits for:

- input size,
- recursion depth,
- allocation count,
- allocation size,
- file descriptors,
- threads,
- stack usage,
- CPU time,
- memory usage,
- open handles,
- queue depth,
- timeout behavior.

Hot paths must not allow untrusted input to cause unbounded work.

Banned:

- unbounded recursion,
- unbounded loop over untrusted length,
- unbounded allocation,
- unbounded string construction,
- unbounded container growth,
- unbounded regex matching,
- unbounded parsing depth,
- unbounded deserialization nesting.

If limits are enforced, the limit value must not be hard-coded without justification.

Bad:

```cpp
if (size > 4096) return error::too_large;
```

Good:

```cpp
if (size > cep::limit::max_packet_bytes) return error::too_large;
```

---

## 22.11 Supply-chain security

Dependencies must be controlled.

Required:

- pinned dependency versions,
- dependency lockfiles,
- dependency hashes,
- vendored third-party code where practical,
- SBOM generation,
- review of new dependencies,
- no network fetch during deterministic release builds unless explicitly approved.

Banned:

- unpinned dependencies,
- mutable dependency tags,
- build scripts that fetch arbitrary remote code in release builds,
- telemetry in build tools,
- undocumented post-install scripts,
- dependency code that violates CEP&CC security rules.

Generated code from dependencies is subject to the same review as handwritten code.

---

## 22.12 Toolchain security

The compiler toolchain is part of the trusted computing base.

Required:

- pinned compiler version,
- compiler hash or signature,
- reproducible builds,
- deterministic flags,
- no hidden environment dependence,
- no telemetry in release builds,
- audited linker behavior,
- audited standard library version.

If a compiler plugin is used, it is security-critical.

Compiler plugins must be:

- reviewed,
- versioned,
- deterministic,
- sandboxed where possible,
- documented.

---

## 22.13 Logging and diagnostics security

Logs are a security surface.

Rules:

- Logs must not contain secrets.
- Logs must not contain unvalidated user-controlled format strings.
- Logs must not contain unbounded user input.
- Logs must be rate-limited where appropriate.
- Error messages must not leak sensitive internal state.
- Stack traces must be disabled or redacted in production where required.
- Debug assertions must not expose secrets.

In CEP-0, logging is banned unless:

- logging is cold,
- logging is lock-free where required,
- logging cannot block the hot path,
- logging cannot allocate in the hot path.

---

## 22.14 Security comment fields

Security-sensitive code must include additional comment fields.

Required where relevant:

```cpp
// CEP:SECURITY:
// CEP:TRUST:
// CEP:THREAT:
// CEP:UNSAFE:
```

### `CEP:SECURITY`

Describes security role.

Examples:

```cpp
// CEP:SECURITY: Parses untrusted binary input.
```

```cpp
// CEP:SECURITY: constant-time comparison of authentication tags.
```

### `CEP:TRUST`

Describes input trust level.

Allowed values:

```text
trusted
validated
untrusted
```

Example:

```cpp
// CEP:TRUST: untrusted until validate_packet returns success.
```

### `CEP:THREAT`

Describes threats considered.

Example:

```cpp
// CEP:THREAT: malformed length, integer overflow, out-of-bounds read.
```

### `CEP:UNSAFE`

Describes unsafe operations.

Example:

```cpp
// CEP:UNSAFE: pointer arithmetic bounded by checked length.
```

If no unsafe behavior exists:

```cpp
// CEP:UNSAFE: none
```

---

## 22.15 Security checklist

A change is security-compliant only if:

- [ ] Threat model is documented.
- [ ] Trust boundaries are explicit.
- [ ] All untrusted input is validated.
- [ ] Integer operations are safe or explicitly documented.
- [ ] Memory safety is enforced.
- [ ] Unsafe code is isolated and documented.
- [ ] FFI boundaries validate all inputs.
- [ ] No secrets appear in logs or errors.
- [ ] Side-channel policy is documented.
- [ ] Resource limits are explicit.
- [ ] Dependencies are pinned and reviewed.
- [ ] Toolchain is pinned and reproducible.
- [ ] Sanitizers pass.
- [ ] Fuzz tests pass where input is untrusted.

---

# 23. Optimal code

This chapter defines what CEP&CC means by “optimal code.”

The term “optimal” must not be used as a vague compliment.

In CEP&CC, optimality is a normative claim with evidence.

---

## 23.1 Literal optimal code definition

CEP&CC defines three optimality classes.

### OPT-0: Locally optimal

A function is locally optimal if, under the documented target and cost model, no known implementation satisfying the same observable behavior has lower measured cost.

This is the minimum required claim for CEP-0 hot code.

### OPT-1: Lower-bound optimal

A function is lower-bound optimal if the implementer provides a lower-bound argument showing that the function cannot be faster under the documented cost model.

Examples of lower-bound arguments:

- must read N bytes,
- must write M bytes,
- must execute at least K dependent operations,
- must perform at least one branch due to input-dependent control flow,
- must call a hardware instruction with known latency,
- must touch at least P cache lines.

### OPT-2: Provably optimal

A function is provably optimal if a formal or exhaustive proof shows optimality under a precise cost model.

This is rare and only required where justified.

---

## 23.2 Practical meaning of “literally optimal”

For CEP&CC, “literally optimal” means:

> The implementation performs no instruction, memory access, branch, allocation, synchronization, or hidden work that is not required by the observable specification, target cost model, and chosen failure policy.

This means optimal code must not contain:

- redundant loads,
- redundant stores,
- redundant branches,
- redundant copies,
- hidden temporaries,
- hidden allocations,
- hidden synchronization,
- hidden initialization,
- hidden exception machinery,
- hidden type erasure,
- hidden virtual dispatch,
- hidden formatting,
- hidden logging,
- hidden locale behavior,
- hidden I/O,
- hidden allocator calls,
- hidden bounds checks in release unless required by security policy,
- hidden compiler runtime calls,
- hidden dynamic initialization,
- hidden destructor work,
- hidden cleanup paths that are semantically unnecessary.

---

## 23.3 Optimality is target-relative

There is no universal optimal code.

Optimality is always relative to:

- target ISA,
- target microarchitecture,
- compiler version,
- compile flags,
- memory hierarchy,
- branch predictor state,
- cache state,
- input distribution,
- failure policy,
- security policy,
- determinism policy.

Therefore every optimality claim must specify the target.

Bad:

```cpp
// optimal
```

Good:

```cpp
// CEP:OPTIMAL: target-optimal on arm64-a78 for aligned 64-byte cache-line inputs.
```

---

## 23.4 Optimality evidence

An optimality claim requires evidence.

Evidence may include:

- disassembly,
- instruction count,
- dependency-chain analysis,
- measured cycles,
- measured uops,
- measured cache misses,
- measured branch mispredictions,
- lower-bound argument,
- exhaustive search,
- compiler output comparison,
- handwritten assembly comparison,
- benchmark suite artifact.

Required comment fields:

```cpp
// CEP:OPTIMAL:
// CEP:OPTPROOF:
```

Examples:

```cpp
// CEP:OPTIMAL: target-optimal
// CEP:OPTPROOF: bench CEP-201; minimum required loads = 8; measured loads = 8.
```

```cpp
// CEP:OPTIMAL: lower-bound optimal
// CEP:OPTPROOF: function must read 32 bytes and write 16 bytes; measured memory ops match lower bound.
```

---

## 23.5 Optimality requirements for CEP-0

CEP-0 hot code must be at least OPT-0.

To claim OPT-0, the following must be true:

1. The function is measured.
2. The target is documented.
3. The input classes are documented.
4. The cost model is documented.
5. Alternatives were considered.
6. Disassembly was reviewed.
7. No hidden work exists.
8. No cheaper known implementation exists.
9. The claim is reviewed.
10. The evidence is stored.

A CEP-0 function cannot be marked:

```cpp
// CEP:STATUS: complete
```

unless it also has either:

```cpp
// CEP:OPTIMAL: target-optimal
```

or:

```cpp
// CEP:OPTIMAL: not-optimal
```

with an optimization ticket if performance matters.

If the function is not optimal but acceptable, it must say:

```cpp
// CEP:OPTIMAL: not-optimal
// CEP:OPTNOTE: acceptable due to maintainability; see CEP-771.
```

Do not lie about optimality.

---

## 23.6 Code-level optimality criteria

Optimal code should satisfy the following where applicable.

### 23.6.1 Minimal work

The function must not do unnecessary work.

Banned examples:

- recomputing invariant values inside loops,
- copying values that could be moved or referenced,
- formatting strings that are not used,
- checking conditions that are already proven,
- initializing memory that will be immediately overwritten,
- calling destructors for trivial objects unnecessarily,
- performing virtual dispatch where static dispatch is possible.

### 23.6.2 Minimal memory traffic

Optimal code minimizes memory traffic.

Required considerations:

- read each required input once,
- write each required output once,
- avoid false sharing,
- avoid cache-line splitting,
- avoid misaligned access,
- avoid unnecessary cache invalidation,
- avoid pointer chasing where contiguous layout is possible,
- prefer structure-of-arrays where vectorization matters.

### 23.6.3 Minimal branching

Optimal code avoids unnecessary branches.

Branch reduction requires:

- profile evidence,
- branchless alternatives considered,
- predication considered,
- lookup tables considered,
- jump tables considered,
- switch lowering inspected.

Do not remove branches if they are required for:

- security checks,
- overflow checks,
- bounds checks,
- failure handling,
- correctness.

Security checks are not “unnecessary work” unless proven redundant.

### 23.6.4 Minimal indirection

Optimal code avoids unnecessary indirection.

Banned in hot optimal code unless required:

- virtual functions,
- function pointers,
- `std::function`,
- type-erased iterators,
- dynamic dispatch,
- pointer-to-pointer chains,
- polymorphic allocators,
- runtime polymorphic containers.

### 23.6.5 Minimal allocation

Optimal hot code does not allocate.

Allocation is hidden work and usually nondeterministic.

Allowed allocation only if:

- done before entering hot path,
- arena-based,
- bounded,
- measured,
- documented.

### 23.6.6 Minimal compile-time residue

Optimal code should not leave unnecessary compile-time residue.

Prefer:

- `constexpr`,
- `consteval`,
- compile-time tables,
- template specialization only where necessary,
- static reflection only if generated code is audited.

Compile-time work is not free. It must be budgeted.

---

## 23.7 Optimality and security

Security checks may prevent some forms of micro-optimization.

CEP&CC rule:

> Security correctness beats micro-optimality.

A function that is faster but exploitable is not optimal.

If a security check costs cycles, it must be documented as required cost.

Example:

```cpp
// CEP:OPTNOTE: bounds check retained; required for untrusted input security.
```

Do not remove bounds checks to claim optimality unless the input is trusted or proven safe.

---

## 23.8 Optimality and clean code

Clean code is required for optimality because hidden cost hides in unclear code.

A reviewer cannot certify optimal code if:

- ownership is unclear,
- lifetimes are unclear,
- assumptions are unclear,
- failure behavior is unclear,
- branch probabilities are unclear,
- memory layout is unclear,
- target dependencies are unclear.

Therefore clean-code violations are optimality blockers.

---

## 23.9 Optimality comment examples

Good:

```cpp
// CEP:OPTIMAL: target-optimal
// CEP:OPTPROOF: bench CEP-301; 16 loads, 16 stores, 0 branches; matches required memory lower bound.
```

Good:

```cpp
// CEP:OPTIMAL: not-optimal
// CEP:OPTNOTE: uses scalar loop; vectorization blocked by target errata; see CEP-402.
```

Bad:

```cpp
// optimal
```

Bad:

```cpp
// fastest possible
```

Bad:

```cpp
// should inline well
```

---

# 24. Multi-language companion policy

CEP&CC recognizes that real systems are rarely pure C++.

However, the standard remains C++26-primary unless otherwise stated.

Companion languages are allowed only when their role is explicit and their code is adapted to CEP&CC rules.

The companion languages defined here are:

1. Rust — safe systems alternative / FFI boundary.
2. C — legacy/hardware interface.
3. Zig — modern low-level alternative.
4. Python / Lua — CEP-2 tooling only.

---

## 24.1 General companion-language rules

All companion-language code must obey the same high-level CEP&CC laws:

- no hidden cost,
- no silent assumptions,
- no comment-only invariants,
- no unmeasured hot code,
- no unreadable hot code,
- no unbounded failure,
- no hard-coded assumptions,
- no stale documentation,
- explicit security policy,
- explicit optimality policy.

Companion-language code must use the same CEP comment schema:

```text
CEP:WHAT
CEP:WHY
CEP:STATUS
CEP:FAILURE
CEP:ASSUMES
CEP:COST
CEP:EVIDENCE
CEP:SECURITY
CEP:OPTIMAL
CEP:OPTPROOF
```

If the language comment syntax differs, use the closest line-comment form.

---

# 25. Rust companion policy

## 25.1 Role

Rust is the primary safe-systems companion language.

Its role is:

- safe systems alternative,
- FFI boundary language,
- memory-safe component language,
- tool for isolating unsafe logic behind safe APIs.

Rust is allowed where:

- memory safety is critical,
- FFI boundaries require safer ownership,
- components can be built deterministically,
- runtime cost is compatible with CEP requirements.

---

## 25.2 Why Rust is allowed

Rust is allowed because it provides:

- zero-cost abstractions comparable to C++,
- memory safety without garbage collection,
- strong type system,
- explicit lifetimes,
- explicit ownership,
- explicit mutability,
- `no_std` support,
- explicit unsafe boundaries.

However, Rust is not automatically safe in performance-critical code. Rust can still hide:

- allocation,
- panics,
- dynamic dispatch,
- drop glue,
- formatting,
- iterator overhead,
- atomics,
- synchronization,
- FFI undefined behavior.

Therefore CEP&CC adapts Rust rules as follows.

---

## 25.3 Rust CEP-0 rules

For Rust CEP-0 hot code:

### 25.3.1 Runtime

Banned:

- `std` runtime dependence in hot code,
- `Box`,
- `Vec`,
- `String`,
- `format!`,
- `println!`,
- `eprintln!`,
- `panic!`,
- `unwrap`,
- `expect`,
- `todo!`,
- `unimplemented!`,
- `unreachable!` unless proven and documented,
- `Rc`,
- `Arc`,
- `Mutex`,
- `RwLock`,
- channels,
- thread spawning,
- dynamic allocation,
- `async` runtime dependence,
- `Future` allocation in hot paths,
- trait objects via `dyn`,
- dynamic dispatch,
- formatting machinery,
- `std::io`,
- `std::fs`,
- `std::net`,
- `std::env`,
- `std::time` in hot paths unless budgeted.

Required:

- use `core::` over `std::` for hot code,
- use fixed-size slices `&[T]` and `&mut [T]`,
- use references with explicit lifetimes,
- use explicit integer types,
- use explicit error enums or result types that do not allocate,
- use `#[inline]` only where justified,
- use `#[repr(C)]` or explicit layout for FFI types,
- use `#[no_mangle]` only for FFI exports,
- use `extern "C"` or explicit ABI for FFI functions.

---

## 25.4 Rust panic policy

CEP-0 Rust functions must be panic-free or have proof that panic cannot occur.

Use one of:

- `#![no_std]`,
- `panic = "abort"` in release profile,
- static analysis,
- review,
- tests,
- contracts,
- `#[should_panic]` banned in CEP-0 tests unless testing failure behavior.

Banned in CEP-0:

```rust
.unwrap()
.expect("...")
panic!("...")
```

Allowed only if proof exists:

```rust
// CEP:ASSUMES: index is checked immediately above.
// CEP:SECURITY: bounds check retained.
```

If a panic is possible, the function is not CEP-0-complete.

---

## 25.5 Rust allocation policy

Allocation is banned in Rust CEP-0.

Banned:

- `Box::new`,
- `Vec::new`,
- `Vec::push`,
- `String::new`,
- `String::push_str`,
- `alloc::vec::Vec` in hot paths,
- any global allocator dependence.

Allowed:

- stack allocation,
- fixed arrays,
- slices,
- caller-provided buffers,
- arena allocation if the arena is initialized before hot path and deterministic.

---

## 25.6 Rust trait object policy

Trait objects are banned in CEP-0.

Banned:

```rust
&dyn Trait
Box<dyn Trait>
Arc<dyn Trait>
```

Reason:

Trait objects introduce dynamic dispatch, which is equivalent to hidden virtual dispatch.

Allowed alternatives:

- generics,
- static dispatch,
- enums,
- function pointer tables if measured,
- compile-time polymorphism.

---

## 25.7 Rust unsafe policy

Unsafe Rust is restricted.

Allowed only when:

- safe Rust cannot express the operation,
- the unsafe block is isolated,
- invariants are documented,
- FFI requires it,
- hardware access requires it.

Every unsafe block must have:

```rust
// CEP:UNSAFE: pointer arithmetic bounded by checked slice length.
// CEP:ASSUMES: ptr is aligned to 4 bytes; checked above.
// CEP:SECURITY: input is untrusted; bounds validated.
```

Unsafe code must not leak invariants.

A safe function wrapping unsafe code must uphold all safe guarantees.

---

## 25.8 Rust FFI policy

Rust FFI types must have explicit layout.

Required:

```rust
#[repr(C)]
```

or:

```rust
#[repr(transparent)]
```

where appropriate.

FFI functions must specify ABI:

```rust
pub extern "C" fn cep_decode(...)
```

FFI functions must not unwind across the boundary.

Use:

```rust
#[no_mangle]
pub extern "C" fn ...
```

only when required.

FFI inputs must be validated:

- pointers checked for null if nullable,
- lengths checked,
- alignment checked,
- enum values checked,
- lifetimes cannot be assumed from C/C++.

---

## 25.9 Rust comment example

```rust
// CEP:WHAT: Decodes a fixed-size 32-bit opcode table entry.
// CEP:WHY: Table lookup is faster than match for hot decoder path.
// CEP:STATUS: complete
// CEP:FAILURE: Returns DecodeError::BadOpcode for invalid opcode.
// CEP:ASSUMES: opcode < 128; checked by caller.
// CEP:COST: 3 cycles expected on arm64-a78, artifact bench-rs-19.
// CEP:EVIDENCE: bench CEP-RS-0019
// CEP:SECURITY: opcode may come from untrusted input.
// CEP:OPTIMAL: target-optimal
// CEP:OPTPROOF: one table load, one branch, no allocation.
#[no_mangle]
pub extern "C" fn cep_decode_opcode(opcode: u8) -> DecodeResult {
    if opcode >= 128 {
        return DecodeResult::err(DecodeError::BadOpcode);
    }

    // CEP:WHAT: Safe table access.
    // CEP:WHY: Bounds check ensures no out-of-bounds read.
    // CEP:SECURITY: bounds check retained for untrusted input.
    let entry = OPCODE_TABLE[opcode as usize];
    DecodeResult::ok(entry)
}
```

---

# 26. C companion policy

## 26.1 Role

C is allowed for:

- ABI stability,
- kernel interfaces,
- hypervisor interfaces,
- embedded bare-metal code,
- hardware registers,
- legacy firmware interfaces,
- stable C ABI boundaries.

C is unavoidable in OS-adjacent and hardware-adjacent code.

However, C is unsafe by default and must be restricted.

---

## 26.2 C standard subset

C code must follow a strict subset.

Acceptable baseline:

- MISRA-C:2023, or
- CERT-C, or
- a project-defined subset that is at least as strict.

If MISRA-C and CEP&CC conflict, the stricter rule applies unless waived.

---

## 26.3 C language restrictions

For CEP-0 C code:

Banned:

- dynamic allocation,
- `malloc`,
- `calloc`,
- `realloc`,
- `free`,
- `alloca`,
- variable-length arrays,
- recursion,
- varargs,
- floating point unless required,
- standard library calls unless intrinsic-like and target-approved,
- implicit integer promotion surprises,
- implicit narrowing,
- implicit signed/unsigned mixing,
- macro logic,
- undefined behavior,
- uninitialized reads,
- out-of-bounds access,
- non-reentrant library functions,
- locale-dependent functions,
- I/O functions,
- formatted printing,
- file operations,
- environment access.

Required:

- fixed-width types only,
- explicit casts where conversion is intentional,
- explicit bounds checks,
- explicit alignment checks,
- explicit volatile only for MMIO,
- `_Static_assert` for compile-time assumptions,
- `static inline` for small hot functions where appropriate,
- deterministic failure behavior.

---

## 26.4 Fixed-width types

C code must use fixed-width types exclusively for binary, hardware, ABI, and performance-critical code.

Required headers:

```c
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
```

Use:

```c
uint8_t
uint16_t
uint32_t
uint64_t
int8_t
int16_t
int32_t
int64_t
uintptr_t
size_t
ptrdiff_t
```

Banned as primary types in hot or ABI code:

```c
int
long
unsigned
unsigned long
short
char
```

unless required by a documented C ABI.

---

## 26.5 C macro policy

Macros are treated as defects unless justified.

Allowed macros:

- include guards,
- feature gates,
- target configuration,
- compiler workaround macros,
- `CEP_` prefixed constants.

Banned macros:

- macro-generated control flow,
- macro-generated loops,
- macro-generated types,
- macro-generated functions,
- macro DSLs,
- macro-based reflection,
- macro-based serialization.

If a macro is required, it must have:

```c
// CEP:WHAT:
// CEP:WHY:
// CEP:STATUS:
// CEP:FAILURE:
// CEP:ASSUMES:
// CEP:COST:
// CEP:EVIDENCE:
```

---

## 26.6 C standard library policy

CEP-0 C code must not call the standard library except for:

- compiler intrinsics,
- inline assembly wrappers,
- freestanding headers,
- target-specific runtime hooks explicitly approved.

Banned:

- `printf`,
- `fprintf`,
- `snprintf`, unless cold and bounded,
- `memcpy`? Conditional.

Important note: `memcpy`, `memset`, `memcmp` may be acceptable if target libc implementations are deterministic and measured. However, in strict CEP-0, even these must be approved because they may call optimized library routines with variable behavior.

If `memcpy` is used, document:

```c
// CEP:ASSUMES: memcpy is inline or deterministic for size <= 64 bytes.
```

---

## 26.7 C pointer rules

Pointers must be explicit.

Rules:

- pointer arithmetic only within known bounds,
- no NULL dereference,
- no dangling pointers,
- no aliasing violations,
- no casts that violate alignment,
- no casts that violate strict aliasing,
- no pointer-to-integer assumptions unless target-defined.

Use `uintptr_t` only for target-specific proven cases.

---

## 26.8 C volatile rules

`volatile` is only for hardware registers and MMIO.

Do not use `volatile` for:

- locks,
- atomics,
- timing,
- preventing optimization of benchmarks,
- thread communication.

---

## 26.9 C comment example

```c
// CEP:WHAT: Reads a 32-bit MMIO register.
// CEP:WHY: Hardware register must not be reordered or cached.
// CEP:STATUS: complete
// CEP:FAILURE: none if address is target-valid.
// CEP:ASSUMES: addr is 4-byte aligned and target-mapped.
// CEP:COST: one volatile load; target-specific latency.
// CEP:EVIDENCE: target manual section 12.4, bench C-011.
// CEP:SECURITY: MMIO input may be untrusted; caller validates value.
// CEP:OPTIMAL: target-optimal
// CEP:OPTPROOF: single required load.
static inline uint32_t cep_mmio_read_u32(volatile uint32_t const* addr)
{
    return *addr;
}
```

---

# 27. Zig companion policy

## 27.1 Role

Zig is allowed as a modern low-level alternative.

Its role is:

- explicit allocator control,
- comptime metaprogramming,
- C-ABI interoperability,
- embedded code,
- explicit error handling,
- replacement for some C/C++ template patterns.

Zig is allowed where its explicitness improves CEP&CC compliance.

---

## 27.2 Why Zig is allowed

Zig provides:

- explicit allocators,
- comptime evaluation,
- no hidden function calls in many contexts,
- explicit error unions,
- straightforward C ABI interop,
- packed/extern structs,
- compile-time generics without C++ template syntax.

However, Zig can still hide cost through:

- allocator choice,
- runtime safety checks,
- comptime explosion,
- `anytype` instantiation,
- error handling paths,
- standard library dependencies.

Therefore CEP&CC adapts Zig rules as follows.

---

## 27.3 Zig CEP-0 rules

For Zig CEP-0 hot code:

Banned:

- default allocator dependence,
- heap allocation in hot paths,
- `std.debug.print`,
- `std.io`,
- `std.fs`,
- `std.Thread`,
- `std.Mutex` in hot paths unless justified,
- `panic` in hot paths,
- `unreachable` unless proven and documented,
- runtime recursion,
- unbounded comptime expansion,
- hidden error handling allocation,
- dynamic dispatch in hot paths,
- opaque interface-style dynamic dispatch unless measured.

Required:

- explicit allocator parameter where allocation is possible,
- fixed buffer allocator or arena allocator for bounded allocation,
- explicit error unions for recoverable errors,
- explicit alignment checks,
- explicit packed/extern structs for ABI,
- explicit target configuration,
- deterministic comptime output.

---

## 27.4 Zig allocator policy

Zig’s explicit allocator model is a CEP&CC strength.

Use it strictly.

Banned in CEP-0:

- `std.heap.page_allocator`,
- `std.heap.c_allocator`,
- `std.heap.wasm_allocator`,
- any default allocator that may perform hidden OS allocation.

Allowed:

- stack allocation,
- fixed buffer allocator,
- caller-provided arena,
- static arena initialized before hot path.

Example:

```zig
// CEP:ASSUMES: allocator is a fixed buffer allocator initialized before hot path.
```

---

## 27.5 Zig `anytype` policy

`anytype` is restricted.

Allowed:

- compile-time-only contexts,
- generic utilities with explicit instantiation list,
- code where all instantiations are reviewed.

Banned:

- runtime-polymorphic use,
- unbounded generic instantiation,
- hidden dynamic behavior,
- hot code where the concrete type is not obvious.

`anytype` is analogous to C++ templates and generic lambdas. It must not hide cost.

---

## 27.6 Zig error policy

CEP-0 Zig functions must use explicit error unions for recoverable failure.

Required:

```zig
!ReturnType
```

or explicit error enum.

Banned as primary failure mechanism in CEP-0:

- `panic`,
- `unreachable`,
- `std.debug.assert` as release validation,
- crash-on-error unless the failure policy is fatal.

If `unreachable` is used, it must be proven:

```zig
// CEP:ASSUMES: state enum is exhaustive; invalid state prevented by type.
// CEP:FAILURE: unreachable in valid builds.
```

---

## 27.7 Zig comptime policy

Comptime is powerful and must be controlled.

Allowed:

- compile-time tables,
- compile-time validation,
- compile-time code generation,
- layout computation,
- constant folding.

Banned:

- comptime code that produces unreadable generated code,
- comptime code with nondeterministic output,
- comptime code that explodes compile time,
- comptime code that hides runtime branches,
- comptime code that depends on unstable environment.

Generated Zig code is subject to CEP&CC review.

---

## 27.8 Zig ABI and FFI

FFI types must use explicit layout.

Use:

```zig
extern struct
```

or:

```zig
packed struct
```

depending on ABI requirement.

FFI functions must specify calling convention:

```zig
extern "C"
```

or Zig equivalent.

FFI boundaries must validate:

- pointers,
- lengths,
- alignment,
- enum values,
- error codes.

---

## 27.9 Zig comment example

```zig
// CEP:WHAT: Computes bounded checksum over u32 slice.
// CEP:WHY: Validation requires allocation-free checksum.
// CEP:STATUS: complete
// CEP:FAILURE: Returns error.Empty for empty slice.
// CEP:ASSUMES: slice pointer is 4-byte aligned; Zig slice guarantees non-null.
// CEP:COST: 1 cycle/element on target, bench ZIG-010.
// CEP:EVIDENCE: bench CEP-ZIG-0010
// CEP:SECURITY: input may be untrusted; length bounded by caller.
// CEP:OPTIMAL: target-optimal
// CEP:OPTPROOF: one load and one add per element.
pub fn checksum(items: []const u32) !u64 {
    if (items.len == 0) return error.Empty;

    var sum: u64 = 0;
    for (items) |x| {
        sum += x;
    }
    return sum;
}
```

---

# 28. Python and Lua companion policy

## 28.1 Role

Python and Lua are allowed only for CEP-2 tooling.

Allowed roles:

- build scripts,
- code generators,
- test harnesses,
- benchmark orchestration,
- report generation,
- configuration validation,
- tooling glue.

They are not allowed for CEP-0 or CEP-1 runtime components unless a separate waiver is granted.

---

## 28.2 Why Python/Lua are allowed

They are useful for:

- rapid tooling,
- orchestration,
- test automation,
- code generation,
- benchmark control,
- report generation.

Their runtime performance is usually irrelevant to CEP-0 because they operate offline.

However, their output is security-critical and performance-critical.

Therefore:

> Python/Lua tool performance is not important. Tool determinism and output compliance are mandatory.

---

## 28.3 Determinism requirement

Python/Lua tooling must be deterministic.

Required:

- stable iteration order,
- sorted output where order is not semantic,
- fixed seeds,
- fixed locale,
- fixed timezone if time is used,
- no dependence on environment unless explicit,
- no dependence on current working directory unless explicit,
- no dependence on file iteration order,
- no dependence on hash randomization,
- no nondeterministic parallelism unless output is deterministic.

Python-specific:

- set `PYTHONHASHSEED` to fixed value,
- sort directory listings,
- use `pathlib` with explicit normalization,
- avoid `set` iteration for output order,
- avoid `dict` insertion-order nondeterminism if input order varies,
- pin dependency versions.

Lua-specific:

- avoid `pairs` for output where order matters,
- use sorted keys,
- pin Lua version,
- avoid OS-dependent behavior unless configured.

---

## 28.4 Generated code rule

Generated C++, Rust, C, or Zig code is fully subject to CEP&CC.

The generator is not exempt because it is written in Python or Lua.

Generated code must include CEP comments or the generator must emit them.

Generated code must not contain:

- hard-coded assumptions,
- magic numbers,
- commented-out code,
- unvalidated FFI,
- unsafe constructs without comments,
- nondeterministic layout,
- unstable ordering,
- hidden allocation in CEP-0.

Generated code must be reviewed either as source or via golden-file tests.

---

## 28.5 Tool security

Python/Lua tools are a supply-chain attack surface.

Required:

- pinned dependencies,
- lockfiles,
- no arbitrary network fetch during release builds,
- no telemetry,
- no secrets in scripts,
- no undocumented subprocess execution,
- sandboxed code generation where possible,
- validated input files,
- validated output paths.

Banned:

- `eval` of untrusted input,
- `exec` of untrusted input,
- dynamic import of untrusted modules,
- shell injection,
- path traversal,
- unpickling untrusted data in Python,
- loading untrusted Lua bytecode.

---

## 28.6 Python example: deterministic generator

```python
# CEP:WHAT: Generates opcode table header.
# CEP:WHY: Keeps opcode metadata synchronized with specification.
# CEP:STATUS: complete
# CEP:FAILURE: Exits with error if spec file is malformed.
# CEP:ASSUMES: spec file is UTF-8 and sorted by opcode value.
# CEP:COST: offline tool; runtime cost irrelevant.
# CEP:EVIDENCE: golden test cep_opcode_table.hpp.golden.
# CEP:SECURITY: input is trusted repository file; no network.

def generate_opcode_table(spec: list[OpcodeSpec]) -> str:
    lines = []
    lines.append("// Generated by cep_gen_opcode_table.py")
    lines.append("// Do not edit manually.")
    lines.append("")
    lines.append("inline constexpr std::array<OpcodeInfo, 128> kOpcodeTable{{")

    for entry in sorted(spec, key=lambda e: e.value):
        lines.append(f"    OpcodeInfo{{ .opcode = {entry.value}, .flags = {entry.flags} }},")

    lines.append("};")
    lines.append("")
    return "\n".join(lines)
```

---

# 29. FFI and cross-language integration

FFI is both a security boundary and a performance boundary.

Therefore FFI receives special rules.

---

## 29.1 FFI ownership rules

Every FFI API must answer:

- Who allocates?
- Who frees?
- Who owns pointers?
- Who owns buffers?
- Who owns error strings?
- Who owns callbacks?
- What happens on error?
- What is the alignment?
- What is the lifetime?
- What is the calling convention?
- What is the threading policy?
- What is the reentrancy policy?
- What is the signal-safety policy?
- What is the interrupt-safety policy?

If any answer is unknown, the FFI API is incomplete.

---

## 29.2 FFI layout rules

FFI structs must use explicit layout.

C++:

- use standard-layout types,
- avoid virtual functions,
- avoid exceptions in ABI,
- avoid `std::vector`, `std::string`, `std::optional`, etc., in stable ABI unless private implementation is controlled.

Rust:

- use `#[repr(C)]`,
- use explicit integer types,
- avoid `Vec`, `String`, `Box` in ABI unless ownership is documented.

Zig:

- use `extern struct` or `packed struct`,
- explicit integer types.

C:

- fixed-width types,
- no bitfields unless target-defined,
- no flexible array members unless reviewed.

---

## 29.3 FFI error rules

Do not propagate exceptions across FFI.

C++ FFI functions should be `extern "C"` and `noexcept`.

Rust FFI functions must not unwind.

Zig FFI functions must not panic across boundary.

C FFI functions must return error codes.

Error codes must be documented.

---

## 29.4 FFI validation

All FFI inputs must be validated on entry.

Even if the caller is trusted, validate where feasible because FFI callers may be wrong.

Validation includes:

- null checks,
- alignment checks,
- length checks,
- enum range checks,
- flag checks,
- callback validity,
- ownership validity.

FFI validation is security work, not optional performance overhead.

---

# 30. Updated review checklist

Add the following to the existing review checklist.

## Security

- [ ] Threat model documented.
- [ ] Trust boundaries explicit.
- [ ] Untrusted input validated.
- [ ] Integer safety checked.
- [ ] Memory safety checked.
- [ ] Unsafe code isolated.
- [ ] FFI boundary validated.
- [ ] No secrets in logs.
- [ ] Side-channel policy documented.
- [ ] Resource limits explicit.
- [ ] Supply chain pinned.
- [ ] Toolchain pinned.

## Optimality

- [ ] Optimality class declared.
- [ ] Target specified.
- [ ] Cost model specified.
- [ ] Evidence attached.
- [ ] Disassembly reviewed.
- [ ] Alternatives considered.
- [ ] Lower-bound argument provided if claimed.
- [ ] No hidden work.
- [ ] Security checks not removed without proof.
- [ ] Optimality comment present.

## Companion languages

- [ ] Language role justified.
- [ ] CEP comment schema present.
- [ ] Hot-path bans respected.
- [ ] FFI layout explicit.
- [ ] FFI errors explicit.
- [ ] Allocator policy explicit.
- [ ] Panic/abort policy explicit.
- [ ] Generated code reviewed.
- [ ] Tooling deterministic.

---

Added. Below are the new normative chapters for **file structure**, **naming**, and **violation handling**.

This includes the requested extermination policy.

The rule is simple:

> Non-compliant code is not merged.  
> If non-compliant code is discovered after merge, it is quarantined, reverted, or deleted.  
> We exterminate the code, not the person.

---

# 32. File structure

File structure is part of the standard because bad structure hides cost, ownership, assumptions, and security boundaries.

A compliant repository must make the following obvious from the directory tree alone:

- what is hot,
- what is cold,
- what is target-specific,
- what is generated,
- what is third-party,
- what is test code,
- what is benchmark code,
- what is tooling,
- what is configuration,
- what is security-sensitive,
- what is FFI,
- what is documentation.

If a reviewer cannot determine these from the layout, the repository structure is non-compliant.

---

## 32.1 Top-level repository layout

Recommended layout:

```text
repo/
├── modules/
├── source/
├── include/
├── target/
├── hot/
├── cold/
├── ffi/
├── generated/
├── tests/
├── benches/
├── tools/
├── config/
├── security/
├── docs/
├── scripts/
├── third_party/
├── quarantine/
└── .cep/
```

Meaning:

| Directory | Purpose |
|---|---|
| `modules/` | First-party C++26 module interface units |
| `source/` | First-party C++ implementation units |
| `include/` | Public headers only when headers are unavoidable |
| `target/` | Target-specific code: ISA, OS, ABI, hardware |
| `hot/` | CEP-0 hot code only |
| `cold/` | CEP-1/CEP-2 cold code |
| `ffi/` | FFI boundaries for C, Rust, Zig, C++ |
| `generated/` | Machine-generated code |
| `tests/` | Unit, property, contract, and integration tests |
| `benches/` | Benchmarks and cycle-cost evidence |
| `tools/` | Build tools, generators, harnesses |
| `config/` | Target configuration, feature configuration |
| `security/` | Threat models, security policies, audits |
| `docs/` | Human documentation |
| `scripts/` | Python/Lua tooling scripts |
| `third_party/` | Vendored third-party code |
| `quarantine/` | Non-compliant code awaiting deletion or repair |
| `.cep/` | CEP&CC lint config, waivers, evidence metadata |

---

## 32.2 Hot and cold separation

Hot and cold code must not live in the same file unless absolutely unavoidable.

Preferred:

```text
hot/decoder/opcode_decoder.cppm
hot/decoder/opcode_decoder.cpp
cold/decoder/opcode_decoder_diagnostics.cpp
```

Bad:

```text
decoder.cpp
```

where hot decoding, logging, file I/O, and diagnostics are mixed together.

Why:

- hot code must be auditable,
- cold code must not accidentally enter hot paths,
- benchmarking becomes easier,
- security boundaries become clearer,
- compile-time isolation improves.

---

## 32.3 Module directory rules

C++ modules should mirror architecture.

Example:

```text
modules/
├── cep/
│   ├── core/
│   │   ├── core.cppm
│   │   ├── types.cppm
│   │   ├── result.cppm
│   │   └── limits.cppm
│   ├── hot/
│   │   ├── decoder.cppm
│   │   ├── checksum.cppm
│   │   └── dispatch.cppm
│   ├── cold/
│   │   ├── diagnostics.cppm
│   │   └── config_parser.cppm
│   ├── target/
│   │   ├── arm64.cppm
│   │   ├── riscv64.cppm
│   │   └── x86_64.cppm
│   └── ffi/
│       ├── c_abi.cppm
│       └── rust_abi.cppm
```

Module names should use dotted form:

```cpp
export module cep.core.types;
export module cep.hot.decoder;
export module cep.target.arm64;
```

Namespace names should mirror module names:

```cpp
namespace cep::core::types {}
namespace cep::hot::decoder {}
namespace cep::target::arm64 {}
```

---

## 32.4 Source directory rules

Implementation units mirror module units.

Example:

```text
source/
├── cep/
│   ├── core/
│   │   ├── types.cpp
│   │   └── result.cpp
│   ├── hot/
│   │   ├── decoder.cpp
│   │   └── checksum.cpp
│   ├── cold/
│   │   └── config_parser.cpp
│   └── target/
│       └── arm64/
│           ├── cache.cpp
│           └── barriers.cpp
```

Rules:

- One primary component per file.
- No file may contain both CEP-0 and CEP-1 code unless separated by explicit sections and approved.
- No target-specific code may live in generic source directories.
- No generated code may live in handwritten source directories.
- No third-party code may live in first-party source directories.

---

## 32.5 Target directory rules

Target-specific code must be isolated.

Example:

```text
target/
├── arm64/
│   ├── cache.cppm
│   ├── barriers.cppm
│   └── intrinsics.cppm
├── riscv64/
│   ├── cache.cppm
│   └── barriers.cppm
├── x86_64/
│   ├── cache.cppm
│   ├── barriers.cppm
│   └── inline_asm.cppm
└── generic/
    └── fallback.cppm
```

Allowed inside target directories:

- inline assembly,
- intrinsics,
- cache-line constants,
- memory barriers,
- MMIO helpers,
- target-specific alignment rules,
- target-specific performance counters.

Forbidden outside target directories:

- inline assembly,
- target intrinsics,
- target-specific `if` checks,
- target-specific constants.

Bad:

```cpp
#if defined(__x86_64__)
...
#endif
```

inside generic hot code.

Good:

```cpp
#include <cep/target/barriers.hpp>
```

or:

```cpp
import cep.target.barriers;
```

---

## 32.6 FFI directory rules

FFI code must live in dedicated FFI directories.

Example:

```text
ffi/
├── cpp/
│   ├── decoder_api.cppm
│   └── decoder_api.cpp
├── c/
│   ├── cep_decoder.h
│   └── cep_decoder.c
├── rust/
│   ├── decoder_ffi.rs
│   └── Cargo.toml
└── zig/
    └── decoder_ffi.zig
```

FFI directories must contain:

- ABI definitions,
- validation code,
- layout tests,
- ownership documentation,
- error-code documentation.

FFI directories must not contain business logic.

FFI should be thin.

Good FFI:

```text
validate -> convert -> call internal API -> convert result -> return
```

Bad FFI:

```text
parse -> allocate -> optimize -> lower -> emit -> log
```

---

## 32.7 Generated code rules

Generated code must be isolated.

Example:

```text
generated/
├── opcode_table.hpp
├── opcode_table.cpp
├── error_codes.rs
├── ir_nodes.zig
└── diagnostics.c
```

Every generated file must begin with a generator comment.

Example:

```cpp
// GENERATED FILE
// Generator: tools/gen_opcode_table.py
// Generator CEP:STATUS: complete
// Generator CEP:EVIDENCE: golden test opcode_table.golden
// Do not edit manually.
```

Rules:

- generated files must not be manually edited,
- generated files must be reproducible,
- generated files must have golden tests,
- generated files must include generator identity,
- generated files must include CEP comments or emit them,
- generated files must not introduce hard-coded assumptions.

If a generator emits CEP-0 code, the generator itself is performance-critical and security-critical.

---

## 32.8 Test directory rules

Tests must mirror source and modules.

Example:

```text
tests/
├── unit/
│   ├── core/
│   │   ├── result_test.cpp
│   │   └── limits_test.cpp
│   ├── hot/
│   │   ├── decoder_test.cpp
│   │   └── checksum_test.cpp
│   └── ffi/
│       └── c_abi_test.cpp
├── property/
├── contract/
├── fuzz/
├── security/
└── golden/
```

Rules:

- every CEP-0 function requires tests,
- every security validation function requires adversarial tests,
- every FFI boundary requires layout tests,
- every generated file requires golden tests,
- every stub requires a test proving it fails loudly in debug,
- every placeholder requires a test proving it is not used in release.

---

## 32.9 Benchmark directory rules

Benchmarks are evidence, not decoration.

Example:

```text
benches/
├── hot/
│   ├── decoder_bench.cpp
│   └── checksum_bench.cpp
├── target/
│   ├── arm64/
│   └── x86_64/
└── artifacts/
```

Benchmark artifacts must include:

- compiler version,
- flags,
- target CPU,
- input data,
- date or artifact ID,
- measured cycles,
- disassembly hash,
- regression threshold.

Benchmarks must be deterministic.

---

## 32.10 Tools directory rules

Tooling lives here:

```text
tools/
├── gen_opcode_table.py
├── gen_error_codes.py
├── lint_comments.py
├── check_assumptions.py
├── bench_gate.py
└── exterminate.py
```

Python/Lua tools are CEP-2, but their output must be CEP-compliant.

Tools must be deterministic.

---

## 32.11 Config directory rules

Configuration values must live here:

```text
config/
├── target_arm64.hpp
├── target_riscv64.hpp
├── limits.hpp
├── feature_gates.hpp
└── security_policy.hpp
```

Config files must define named constants.

Bad:

```cpp
constexpr int cache_line = 64;
```

Good:

```cpp
namespace cep::target {
    inline constexpr std::size_t cache_line_bytes = CEP_TARGET_CACHE_LINE_BYTES;
}
```

All config constants must have comments:

```cpp
// CEP:WHAT: Target cache line size.
// CEP:WHY: Used for alignment and false-sharing avoidance.
// CEP:STATUS: complete
// CEP:FAILURE: static_assert if target config missing.
// CEP:ASSUMES: provided by target manifest.
// CEP:COST: compile-time only.
// CEP:EVIDENCE: target manual / bench config.
```

---

## 32.12 Security directory rules

Security documentation is normative.

Example:

```text
security/
├── threat_model.md
├── trust_boundaries.md
├── ffi_security.md
├── unsafe_audit.md
├── side_channels.md
└── supply_chain.md
```

Security documents must be versioned and reviewed.

---

## 32.13 Quarantine directory

Non-compliant code may be moved to:

```text
quarantine/
```

Quarantine code:

- is not compiled by default,
- is not linked,
- is not shipped,
- is not benchmarked,
- is not treated as compliant,
- must contain a quarantine manifest.

Quarantine manifest example:

```text
quarantine/
└── old_decoder/
    ├── QUARANTINE.md
    ├── decoder.cpp
    └── decoder.cppm
```

`QUARANTINE.md` must contain:

```text
Reason: hidden allocation in CEP-0
Violation: CEP&CC 9.2
Owner: alice
Ticket: CEP-901
Deadline: 2026-10-15
Disposition: repair or exterminate
```

Quarantine is temporary.

Quarantine is not storage.

If quarantine code is not repaired by its deadline, it is exterminated.

---

# 33. Naming

Naming is normative.

Bad names hide intent. Hidden intent hides cost. Hidden cost violates CEP&CC.

---

## 33.1 General naming principles

Names must be:

- explicit,
- searchable,
- pronounceable,
- consistent,
- non-clever,
- non-ambiguous,
- stable where ABI-stable,
- reflective of cost class where useful.

Avoid:

- jokes,
- puns,
- obscure abbreviations,
- temporary names,
- duplicated names across unrelated concepts,
- names that lie,
- names that imply speed without evidence,
- names that imply safety without proof.

Bad:

```cpp
fast_thing
```

Bad:

```cpp
do_it
```

Bad:

```cpp
helper2
```

Bad:

```cpp
optimized_parser
```

Good:

```cpp
decode_opcode
```

Good:

```cpp
validate_packet_bounds
```

Good:

```cpp
compute_checksum_u32
```

---

## 33.2 File names

Use lowercase snake_case.

Examples:

```text
opcode_decoder.cppm
opcode_decoder.cpp
packet_validator.cpp
arm64_barriers.cppm
checksum_bench.cpp
decoder_test.cpp
```

Rules:

- no spaces,
- no uppercase,
- no version numbers in file names unless ABI versioning requires it,
- no dates in file names,
- no “final”, “new”, “old”, “fixed”,
- no duplicated names in different layers unless intentional and documented.

Bad:

```text
DecoderFinal.cpp
```

Bad:

```text
parser_new.cpp
```

Bad:

```text
checksum2.cpp
```

---

## 33.3 Hot file names

CEP-0 files should be obviously hot.

Recommended:

```text
hot/decoder/opcode_decoder.cppm
hot/checksum/checksum_u32.cppm
```

or file-level tag:

```cpp
// CEP:CLASS: CEP-0
```

If a file contains hot code, the file header must say so.

Example:

```cpp
// CEP:FILE: hot/decoder/opcode_decoder.cppm
// CEP:CLASS: CEP-0
```

---

## 33.4 Cold file names

Cold files should be obviously cold.

Examples:

```text
cold/diagnostics/log_sink.cpp
cold/config/config_parser.cpp
```

File header:

```cpp
// CEP:FILE: cold/config/config_parser.cpp
// CEP:CLASS: CEP-1
```

---

## 33.5 Target file names

Target files must include target identity.

Examples:

```text
target/arm64/barriers.cppm
target/x86_64/cache.cppm
target/riscv64/mmio.cppm
```

Bad:

```text
target/barriers.cppm
```

unless generic.

Good generic fallback:

```text
target/generic/fallback_barriers.cppm
```

---

## 33.6 Test file names

Test files must state what they test.

Pattern:

```text
<component>_test.cpp
```

Examples:

```text
opcode_decoder_test.cpp
checksum_u32_test.cpp
ffi_c_abi_test.cpp
```

For property tests:

```text
opcode_decoder_property_test.cpp
```

For fuzz tests:

```text
packet_validator_fuzz_test.cpp
```

For security tests:

```text
packet_validator_security_test.cpp
```

---

## 33.7 Benchmark file names

Pattern:

```text
<component>_bench.cpp
```

Examples:

```text
opcode_decoder_bench.cpp
checksum_u32_bench.cpp
```

For target-specific benches:

```text
opcode_decoder_arm64_bench.cpp
```

---

## 33.8 Generated file names

Generated files should state their origin.

Examples:

```text
generated/opcode_table.hpp
generated/error_codes.rs
generated/ir_nodes.zig
```

Generated file header:

```cpp
// GENERATED FILE
// Generator: tools/gen_opcode_table.py
// Do not edit manually.
```

---

## 33.9 Namespace names

Namespaces must be lowercase and architectural.

Pattern:

```cpp
namespace cep::<layer>::<component> {}
```

Examples:

```cpp
namespace cep::core {}
namespace cep::hot::decoder {}
namespace cep::cold::config {}
namespace cep::target::arm64 {}
namespace cep::ffi::c {}
namespace cep::detail {}
```

Rules:

- no namespace aliases in public APIs unless stable,
- no `using namespace` in module interfaces,
- no namespace pollution,
- no one-letter namespaces except local lambda/template scope.

---

## 33.10 Module names

Use dotted module names.

Examples:

```cpp
export module cep.core.types;
export module cep.hot.decoder;
export module cep.target.arm64.barriers;
export module cep.ffi.c.decoder;
```

Module names must match directory and namespace structure.

---

## 33.11 Type names

Types use `PascalCase`.

Examples:

```cpp
struct OpcodeInfo {};
class InstructionDecoder {};
enum class DecodeError : std::uint8_t {};
using Checksum = std::uint64_t;
```

Rules:

- no Hungarian notation,
- no `C` prefix,
- no `I` interface prefix unless required by legacy policy,
- no abbreviations unless project-wide glossary defines them.

Bad:

```cpp
struct OpInfo {};
```

unless `Op` is a defined term.

Good:

```cpp
struct OpcodeInfo {};
```

---

## 33.12 Enum names

Enums use `enum class` and `PascalCase` names.

Enumerator names use `snake_case` or `PascalCase` depending on project choice, but one style must be chosen.

Recommended:

```cpp
enum class DecodeError : std::uint8_t {
    none = 0,
    bad_opcode = 1,
    bad_operand = 2,
    unsupported_extension = 3,
};
```

Or:

```cpp
enum class DecodeError : std::uint8_t {
    None = 0,
    BadOpcode = 1,
    BadOperand = 2,
    UnsupportedExtension = 3,
};
```

Do not mix styles.

Rules:

- enums must have explicit underlying type if ABI-stable,
- enums must not be implicitly converted to integers,
- use `std::to_underlying` when conversion is required.

---

## 33.13 Function names

Functions use `snake_case`.

Function names should describe the action.

Examples:

```cpp
auto decode_opcode(std::uint8_t opcode) noexcept -> DecodeResult;
auto validate_packet(PacketView packet) noexcept -> std::expected<Packet, PacketError>;
auto compute_checksum_u32(std::span<const std::uint32_t> data) noexcept -> std::uint64_t;
```

Use verb-first names:

- `decode_`
- `validate_`
- `parse_`
- `compute_`
- `lower_`
- `emit_`
- `schedule_`
- `allocate_`
- `reserve_`
- `flush_`
- `finish_`

Predicates use:

- `is_`
- `has_`
- `can_`
- `should_`

Examples:

```cpp
auto is_aligned(const void* ptr, std::size_t alignment) noexcept -> bool;
auto has_overflow(std::uint32_t a, std::uint32_t b) noexcept -> bool;
```

Factories use:

- `make_`
- `create_`

Examples:

```cpp
auto make_decoder_config() noexcept -> DecoderConfig;
```

Conversions use:

- `to_`
- `as_`
- `into_`

Examples:

```cpp
auto to_wire_format(const Packet& packet) noexcept -> WirePacket;
```

---

## 33.14 Variable names

Variables use `snake_case`.

Examples:

```cpp
std::uint32_t opcode;
std::size_t frame_index;
PacketError parse_error;
```

Rules:

- no single-letter variables except loops, math, template parameters,
- no abbreviations without glossary,
- loop indices may be `i`, `j`, `k` only when conventional,
- iterator names should describe the element.

Bad:

```cpp
auto x = decode();
```

Good:

```cpp
auto decoded_insn = decode();
```

---

## 33.15 Constant names

Constants use `kPascalCase`.

Examples:

```cpp
inline constexpr std::size_t kMaxPacketBytes = CEP_LIMIT_MAX_PACKET_BYTES;
inline constexpr std::uint32_t kInvalidOpcode = 0xFFFFFFFFu;
```

Magic constants are banned.

Bad:

```cpp
constexpr int kMax = 4096;
```

Good:

```cpp
inline constexpr std::size_t kMaxPacketBytes = CEP_LIMIT_MAX_PACKET_BYTES;
```

and the limit itself is documented.

---

## 33.16 Macro names

Macros are discouraged, but if used, they must be prefixed.

Required prefix:

```text
CEP_
```

Examples:

```cpp
#define CEP_TARGET_CACHE_LINE_BYTES 64
#define CEP_HAS_MDSPAN 1
```

Banned:

```cpp
#define MAX 4096
```

Banned:

```cpp
#define DO_DECODE() ...
```

---

## 33.17 Template parameter names

Template parameters use `PascalCase`.

Examples:

```cpp
template <typename Decoder>
auto decode_all(Decoder& decoder) -> DecodeStatus;

template <std::size_t Alignment>
class AlignedBuffer;
```

Concepts use `PascalCase`.

Examples:

```cpp
template <typename T>
concept ContiguousBuffer = requires(T buffer) {
    { buffer.data() } -> std::same_as<std::uint8_t*>;
    { buffer.size() } -> std::convertible_to<std::size_t>;
};
```

---

## 33.18 Error type names

Error types must be explicit.

Patterns:

```cpp
enum class <component>_error;
struct <component>_error;
using <component>_result = std::expected<T, <component>_error>;
```

Examples:

```cpp
enum class DecodeError : std::uint8_t;
using DecodeResult = std::expected<OpcodeInfo, DecodeError>;

enum class PacketError : std::uint8_t;
using PacketParseResult = std::expected<Packet, PacketError>;
```

Do not use generic `Error` unless the scope is tiny.

Bad:

```cpp
enum class Error {};
```

Good:

```cpp
enum class DecoderError {};
```

---

## 33.19 FFI names

FFI symbols must be stable and explicit.

C ABI example:

```c
extern "C" int cep_decode_opcode(uint8_t opcode, cep_opcode_info* out);
```

Rules:

- prefix all public C symbols with project prefix,
- use lowercase snake_case,
- use fixed-width types,
- avoid C++ types in C ABI,
- avoid exceptions,
- avoid allocation,
- document ownership.

Good:

```c
int32_t cep_decoder_validate(const uint8_t* data, size_t size);
```

Bad:

```c
int decode(const char* data, int len);
```

---

## 33.20 Rust naming

Rust follows standard Rust style, but CEP&CC additions apply.

Use:

```rust
snake_case
```

for functions and variables.

Use:

```rust
PascalCase
```

for types.

Use:

```rust
SCREAMING_SNAKE_CASE
```

for constants and statics.

FFI functions must be explicit:

```rust
#[no_mangle]
pub extern "C" fn cep_decode_opcode(opcode: u8) -> DecodeResult
```

Unsafe modules should be named clearly:

```rust
mod unsafe_decoder;
```

or:

```rust
mod ffi;
```

Do not hide unsafe in generic utility modules.

---

## 33.21 C naming

C uses lowercase snake_case.

Public symbols must have project prefix.

Example:

```c
uint32_t cep_mmio_read_u32(volatile uint32_t const* addr);
```

Internal functions may be `static`.

Bad:

```c
uint32_t read_reg(volatile uint32_t* p);
```

Good:

```c
uint32_t cep_mmio_read_u32(volatile uint32_t const* addr);
```

---

## 33.22 Zig naming

Zig uses standard Zig style.

Functions:

```zig
camelCase
```

Types:

```zig
PascalCase
```

Constants:

```zig
camelCase
```

or project-chosen stable style.

FFI functions should use C-compatible names:

```zig
export fn cep_decode_opcode(opcode: u8) callconv(.C) DecodeResult
```

Do not use ambiguous names.

Bad:

```zig
pub fn doThing(...)
```

Good:

```zig
pub fn decodeOpcode(...)
```

---

## 33.23 Python/Lua tool naming

Python:

```python
snake_case
```

for functions and variables.

```python
PascalCase
```

for classes.

```python
UPPER_SNAKE_CASE
```

for constants.

Files:

```text
gen_opcode_table.py
lint_comments.py
bench_gate.py
```

Lua:

```lua
snake_case
```

recommended.

Tool names must describe the tool.

Bad:

```text
gen.py
```

Good:

```text
gen_opcode_table.py
```

---

# 34. Violation handling and extermination

CEP&CC is not advisory.

Violations are defects.

Some defects are style issues.

Some defects are security hazards.

Some defects are performance hazards.

Some defects are all three.

The response is proportional to severity, but the default action for non-compliant code is rejection.

---

## 34.1 Prime extermination rule

> Non-compliant code is not allowed to enter the mainline.  
> If it is detected before merge, it is blocked.  
> If it is detected after merge, it is quarantined, reverted, or deleted.  
> The code is exterminated. The person is not.

This standard is about code hygiene, not punishment.

But code that violates security, cycle-exactness, or assumption rules is not allowed to remain alive in the tree.

---

## 34.2 Violation severity classes

### Severity 0: Exterminate immediately

Severity 0 violations are unacceptable.

Examples:

- undefined behavior,
- memory safety bug,
- buffer overflow,
- use-after-free,
- uninitialized read,
- uninitialized write,
- secret leakage,
- FFI boundary without validation,
- exception crossing FFI,
- panic crossing FFI,
- hidden allocation in CEP-0,
- hidden locking in CEP-0,
- hidden I/O in CEP-0,
- hot-path virtual dispatch,
- hot-path `dyn Trait` in Rust,
- hot-path `std::function`,
- hot-path `std::any`,
- hot-path macro-generated control flow,
- hard-coded target assumption,
- missing layout on FFI type,
- generated code without golden test,
- untrusted input parsed without validation,
- security check removed without proof,
- benchmark evidence falsified,
- stale optimality claim knowingly retained.

Response:

1. Block merge.
2. If already merged, revert or quarantine immediately.
3. Add regression test.
4. Add lint rule if possible.
5. Perform root-cause analysis.

---

### Severity 1: Exterminate unless emergency waiver

Severity 1 violations are serious but may have rare waivers.

Examples:

- missing CEP comment block on hot function,
- missing `CEP:COST` on CEP-0 function,
- missing `CEP:FAILURE` on security-sensitive function,
- missing `CEP:ASSUMES` where assumption exists,
- TODO without owner and ticket,
- stub used in production path without ticket,
- placeholder callable from release path,
- benchmark missing artifact,
- non-deterministic Python/Lua generator output,
- unsafe block without `CEP:UNSAFE`,
- target-specific code outside target directory,
- mixed hot/cold file without waiver.

Response:

1. Block merge.
2. Require repair or deletion.
3. If emergency waiver is granted, record it in `.cep/waivers/`.

Waivers must include:

```text
violation
reason
owner
ticket
security review
performance review
expiration date
```

Waivers without expiration are banned.

---

### Severity 2: Reject and request repair

Severity 2 violations are clean-code violations.

Examples:

- bad naming,
- missing file header,
- missing namespace structure,
- mixed directory placement,
- vague comment,
- stale comment,
- commented-out code,
- missing `[[nodiscard]]`,
- missing explicit constructor,
- magic number in cold code,
- missing test for cold utility.

Response:

1. CI may warn or fail depending on project strictness.
2. Reviewer should reject.
3. Author repairs.

If repeated, code may be quarantined.

---

### Severity 3: Warn and educate

Severity 3 violations are minor style or documentation issues.

Examples:

- inconsistent formatting where formatter is missing,
- minor comment wording issue,
- non-blocking naming preference,
- documentation typo.

Response:

- warn,
- request cleanup,
- do not block unless repeated.

---

## 34.3 Automated extermination pipeline

CI must enforce extermination.

Pipeline stages:

1. **Parse**
   - Check file structure.
   - Check file headers.
   - Check CEP comment tags.
   - Check status tags.
   - Check TODO owner/ticket.

2. **Compile**
   - C++26 mode.
   - Warnings as errors.
   - Feature gates.
   - No banned features in hot code.

3. **Static analysis**
   - Banned functions.
   - Banned types.
   - Banned macros.
   - Hard-coded constants.
   - Missing static assertions.
   - Unsafe block comments.

4. **Sanitizers**
   - ASan.
   - UBSan.
   - TSan.
   - MSan where relevant.

5. **Security**
   - Fuzz tests.
   - FFI validation tests.
   - Secret scanning.
   - Dependency pinning.
   - Supply-chain checks.

6. **Performance**
   - Benchmark gate.
   - Disassembly diff.
   - Allocation check.
   - Virtual call check.
   - Indirect call check.
   - Branch regression check.

7. **Determinism**
   - Generated code reproducibility.
   - Python/Lua tool determinism.
   - Golden file tests.

8. **Verdict**
   - PASS,
   - WARN,
   - FAIL,
   - EXTERMINATE.

If verdict is `EXTERMINATE`, merge is blocked.

---

## 34.4 Extermination actions

When code is exterminated, one of the following actions occurs.

### 34.4.1 Reject

For unmerged code.

The merge request is closed or marked blocked.

Reason must be recorded:

```text
EXTERMINATED: hidden allocation in CEP-0
Rule: CEP&CC 9.2
Evidence: CI run 2026-09-28-1432
```

### 34.4.2 Revert

For merged code that violates Severity 0 or Severity 1.

Revert commit message:

```text
Exterminate commit 8f3a2c1

Reason: hidden allocation in CEP-0 hot decoder.
Rule: CEP&CC 9.2
Ticket: CEP-901
Owner: alice
```

The revert is not optional.

The revert happens before repair if the violation is severe.

### 34.4.3 Quarantine

For code that may be repairable but must not remain active.

Move code to:

```text
quarantine/
```

Add manifest:

```text
QUARANTINE.md
```

Quarantined code is excluded from build.

### 34.4.4 Delete

For code that is not worth repairing.

Delete:

- dead code,
- obsolete stubs,
- expired quarantine,
- repeated violations,
- unowned code,
- code with no tests,
- code with no evidence,
- code with stale security claims.

Deletion is a valid maintenance action.

Dead code is a security liability and a performance lie.

---

## 34.5 Human handling

Do not attack people.

Attack the defect.

Good review comment:

```text
This violates CEP&CC 9.2: hidden allocation in CEP-0.
The code must be quarantined or repaired before merge.
```

Bad review comment:

```text
You wrote terrible code.
```

Repeated violations by a contributor should trigger:

- additional review,
- pairing,
- training,
- reduced merge privileges,
- mandatory CEP&CC checklist sign-off.

But the immediate object of extermination is the code.

---

## 34.6 Violation examples and required responses

### Example 1: Hidden allocation in CEP-0

Violation:

```cpp
auto decode_packet(PacketView view) -> Packet {
    std::vector<std::uint8_t> buffer;
    ...
}
```

Response:

```text
EXTERMINATE
Reason: std::vector allocation in CEP-0.
Rule: CEP&CC 9.2.
Action: revert or replace with caller-provided fixed buffer.
```

---

### Example 2: Missing CEP comments on hot function

Violation:

```cpp
auto decode_opcode(std::uint8_t opcode) noexcept -> OpcodeInfo;
```

No CEP block.

Response:

```text
FAIL
Reason: missing CEP comment block.
Rule: CEP&CC 10.2.
Action: repair before merge.
```

If function is already in CEP-0 and comments are missing after review, quarantine.

---

### Example 3: Hard-coded cache line size

Violation:

```cpp
alignas(64) struct Counter {};
```

No named constant.

Response:

```text
FAIL
Reason: hard-coded cache-line assumption.
Rule: CEP&CC 11.
Action: use cep::target::cache_line_bytes.
```

---

### Example 4: FFI without layout

Rust violation:

```rust
pub struct DecoderState {
    ...
}
```

exported through FFI without `#[repr(C)]`.

Response:

```text
EXTERMINATE
Reason: FFI type lacks explicit layout.
Rule: CEP&CC 25.8.
Action: add #[repr(C)] and layout tests.
```

---

### Example 5: Rust panic in hot path

Violation:

```rust
let value = table[index].unwrap();
```

Response:

```text
EXTERMINATE
Reason: possible panic in CEP-0.
Rule: CEP&CC 25.4.
Action: replace with explicit error handling or proof.
```

---

### Example 6: Zig default allocator in hot path

Violation:

```zig
var list = std.ArrayList(u8).init(std.heap.page_allocator);
```

Response:

```text
EXTERMINATE
Reason: heap allocation in CEP-0.
Rule: CEP&CC 27.4.
Action: replace with fixed buffer or arena.
```

---

### Example 7: C macro logic

Violation:

```c
#define DECODE(x) do { ... } while (0)
```

Response:

```text
EXTERMINATE
Reason: macro-generated control flow.
Rule: CEP&CC 26.5.
Action: replace with static inline function.
```

---

### Example 8: Python generator nondeterminism

Violation:

```python
for key in table.keys():
    emit(key)
```

Output depends on unstable order.

Response:

```text
FAIL
Reason: nondeterministic generated output.
Rule: CEP&CC 28.3.
Action: sort keys or use stable order.
```

If generated code already merged, regenerate golden files or revert.

---

## 34.7 Waiver process

Waivers are rare, temporary, and documented.

Waivers are stored in:

```text
.cep/waivers/
```

Example waiver file:

```text
.cep/waivers/CEP-901.yaml
```

Contents:

```yaml
id: CEP-901
rule: CEP&CC 9.2
component: hot/decoder/opcode_decoder.cpp
violation: inline assembly required due to target errata
owner: alice
security_review: bob
performance_review: carol
created: 2026-09-28
expires: 2026-12-31
status: active
```

Waivers must not:

- be verbal,
- be permanent,
- cover security vulnerabilities without security review,
- cover undefined behavior unless hardware errata is documented,
- apply to generated code without generator fix ticket.

Expired waivers automatically trigger extermination.

---

## 34.8 Extermination report

Every extermination produces a report.

Report location:

```text
.cep/exterminations/
```

Example:

```text
.cep/exterminations/2026-09-28-CEP-901.md
```

Report contents:

```markdown
# Extermination Report CEP-901

Date: 2026-09-28
Component: hot/decoder/opcode_decoder.cpp
Violation: hidden allocation in CEP-0
Rule: CEP&CC 9.2
Severity: 0
Detected by: CI benchmark gate
Action: reverted commit 8f3a2c1
Owner: alice
Follow-up: CEP-902
Regression test: tests/unit/hot/decoder_allocation_test.cpp
```

Extermination reports are not optional.

They are institutional memory.

---

## 34.9 Post-extermination process

After extermination, the team must:

1. Identify the root cause.
2. Add a regression test.
3. Add lint or CI rule if possible.
4. Update documentation.
5. Repair or delete quarantined code.
6. Close the ticket.

If the same violation recurs three times in the same component, the component is considered structurally non-compliant.

Structural non-compliance requires redesign or deletion.

---

# 35. File header requirements

Every first-party source file must begin with a file-level CEP block.

C++ example:

```cpp
// CEP:FILE: hot/decoder/opcode_decoder.cppm
// CEP:WHAT: Module interface for the hot opcode decoder.
// CEP:WHY: Provides allocation-free opcode decoding for CEP-0 dispatch.
// CEP:CLASS: CEP-0
// CEP:STATUS: complete
// CEP:FAILURE: Returns DecodeError for invalid opcodes. No allocation. No throw.
// CEP:ASSUMES: Input opcode is a raw untrusted byte; validated inside.
// CEP:COST: 3 cycles expected on arm64-a78, bench CEP-0019.
// CEP:EVIDENCE: bench CEP-0019, asm artifact a41c9e2.
// CEP:SECURITY: Handles untrusted opcode input.
```

C example:

```c
// CEP:FILE: target/arm64/mmio.c
// CEP:WHAT: MMIO access helpers for arm64 target.
// CEP:WHY: Hardware registers require volatile accesses with explicit ordering.
// CEP:CLASS: CEP-0
// CEP:STATUS: complete
// CEP:FAILURE: none if caller provides valid aligned target address.
// CEP:ASSUMES: address is 4-byte aligned and target-mapped.
// CEP:COST: one volatile load/store per access.
// CEP:EVIDENCE: target manual section 12.4.
// CEP:SECURITY: MMIO values are untrusted and must be validated by caller.
```

Rust example:

```rust
// CEP:FILE: ffi/decoder_ffi.rs
// CEP:WHAT: C ABI FFI for opcode decoder.
// CEP:WHY: Provides stable C interface to Rust decoder.
// CEP:CLASS: FFI
// CEP:STATUS: complete
// CEP:FAILURE: Returns error code; does not panic.
// CEP:ASSUMES: C caller validates pointer validity where possible.
// CEP:COST: one table lookup after validation.
// CEP:EVIDENCE: bench CEP-RS-0019.
// CEP:SECURITY: FFI boundary; all inputs validated.
```

Zig example:

```zig
// CEP:FILE: ffi/decoder_ffi.zig
// CEP:WHAT: C ABI FFI for opcode decoder.
// CEP:WHY: Exposes deterministic decoder to C/C++.
// CEP:CLASS: FFI
// CEP:STATUS: complete
// CEP:FAILURE: Returns error enum; no panic.
// CEP:ASSUMES: caller provides valid slice bounds.
// CEP:COST: one table lookup after validation.
// CEP:EVIDENCE: bench CEP-ZIG-0019.
// CEP:SECURITY: FFI boundary; inputs validated.
```

Python tool example:

```python
# CEP:FILE: tools/gen_opcode_table.py
# CEP:WHAT: Generates opcode table from opcode specification.
# CEP:WHY: Keeps opcode metadata synchronized and deterministic.
# CEP:CLASS: CEP-2
# CEP:STATUS: complete
# CEP:FAILURE: Exits with error if spec is malformed.
# CEP:ASSUMES: spec file is UTF-8 and repository-trusted.
# CEP:COST: offline tool; runtime cost irrelevant.
# CEP:EVIDENCE: golden test generated/opcode_table.hpp.golden.
# CEP:SECURITY: no network; no untrusted input.
```

---

# 36. Updated repository compliance checklist

A repository is compliant only if:

## Structure

- [ ] Hot and cold code are separated.
- [ ] Target-specific code is isolated.
- [ ] FFI code is isolated.
- [ ] Generated code is isolated.
- [ ] Tests mirror source.
- [ ] Benchmarks mirror hot code.
- [ ] Third-party code is vendored and separated.
- [ ] Quarantine exists and is excluded from builds.
- [ ] Config constants are centralized.

## Naming

- [ ] Files use lowercase snake_case.
- [ ] Modules match namespaces and directories.
- [ ] Types use PascalCase.
- [ ] Functions use snake_case.
- [ ] Constants use kPascalCase or equivalent.
- [ ] Macros use CEP_ prefix.
- [ ] FFI symbols use stable project prefix.
- [ ] No clever or misleading names.
- [ ] No dead names like `old`, `new`, `final`.

## Violation handling

- [ ] CI can block non-compliant merges.
- [ ] CI can detect banned hot-path constructs.
- [ ] CI can detect missing CEP comments.
- [ ] CI can detect missing evidence.
- [ ] CI can detect nondeterministic generators.
- [ ] Waivers are written, temporary, and reviewed.
- [ ] Extermination reports exist.
- [ ] Quarantine has deadlines.
- [ ] Expired quarantine is deleted.

---

# 37. Final extermination clause

The final rule is:

> CEP&CC does not negotiate with non-compliant code.

If code cannot prove:

- what it is,
- why it exists,
- what it assumes,
- how it fails,
- what it costs,
- whether it is secure,
- whether it is optimal,
- whether it is complete,

then it does not belong in the codebase.

It is either fixed, quarantined, or exterminated.


Add this as a new normative chapter.

I am using **HPC** here as **High-Performance Compiler**. If you meant **High-Performance Computing**, the chapter can be renamed and retargeted, but the strictness model stays the same.

---

# 38. HPC: High-Performance Compiler Conformance

This chapter extends CEP&CC for compilers, linkers, assemblers, JIT compilers, IR transformers, profile-guided optimizers, code generators, and binary instrumentation tools.

This chapter is normative.

A compiler is not compliant merely because it produces fast output. A compiler is compliant only if its translation behavior is correct, deterministic, measurable, secure, auditable, and reproducible.

For HPC compilers, the following are first-class correctness requirements:

1. semantic correctness,
2. deterministic translation,
3. bounded compile time,
4. bounded compile memory,
5. explicit optimization legality,
6. explicit target assumptions,
7. measurable codegen quality,
8. reproducible artifacts,
9. secure handling of untrusted input,
10. provable or evidence-backed optimality claims.

This chapter does not replace CEP&CC. It extends it. Where this chapter is stricter, this chapter wins. Where this chapter is silent, the rest of CEP&CC applies.

---

## 38.1 Scope

This chapter applies to all of the following:

- ahead-of-time compilers,
- JIT compilers,
- interpreters with optimizing tiers,
- IR-to-IR transformers,
- linkers,
- LTO pipelines,
- assemblers,
- disassemblers used as verification tools,
- binary rewriting tools,
- profile-guided optimization pipelines,
- code generators,
- instruction schedulers,
- register allocators,
- vectorizers,
- loop transformers,
- target-specific backends,
- compiler plugins,
- compiler driver pipelines,
- build-time code generators that emit compiler-relevant artifacts.

If a tool can change observable program semantics, it is inside the HPC boundary.

If a tool can affect generated machine code quality, it is inside the HPC boundary.

If a tool can affect compile-time performance determinism, it is inside the HPC boundary.

---

## 38.2 HPC prime law

The HPC prime law is:

> A compiler must never silently change the meaning of a program.
> A compiler must never silently trade correctness for performance.
> A compiler must never silently introduce nondeterministic translation.
> A compiler must never silently exceed compile-time budgets.
> A compiler must never silently exploit an assumption that is not documented and enforced.

Violations of the HPC prime law are Severity 0 unless proven otherwise by an explicit, reviewed, temporary waiver.

---

## 38.3 HPC conformance classes

HPC defines compiler component classes. These map onto CEP classes but add compiler-specific meaning.

### 38.3.1 HPC-0: Compiler-critical hot code

HPC-0 is the strictest compiler class.

HPC-0 code includes:

- lexer hot paths,
- parser hot paths,
- preprocessor hot paths,
- module import hot paths,
- AST lowering,
- IR construction,
- IR verification,
- IR normalization,
- optimization passes,
- alias analysis,
- value tracking,
- dependence analysis,
- loop analysis,
- vectorization,
- instruction selection,
- register allocation,
- instruction scheduling,
- machine IR lowering,
- emission,
- relocation handling,
- JIT patching,
- runtime code generation,
- deoptimization,
- binary hot rewriting.

HPC-0 components must satisfy all CEP-0 requirements unless explicitly waived.

HPC-0 components must additionally satisfy this chapter.

### 38.3.2 HPC-1: Deterministic compiler support code

HPC-1 includes compiler code that must be deterministic but is not necessarily cycle-exact.

Examples:

- diagnostics,
- configuration loading,
- target description loading,
- symbol table management,
- debug info construction,
- LTO merging,
- serialization,
- module cache handling,
- profile ingestion,
- remark generation,
- compile orchestration,
- linker script parsing,
- archive handling.

HPC-1 must be deterministic unless explicitly documented otherwise.

HPC-1 must satisfy CEP-1 requirements.

### 38.3.3 HPC-2: Offline compiler tooling

HPC-2 includes offline tools where runtime determinism is less important, but output correctness remains mandatory.

Examples:

- table generators,
- opcode generators,
- diagnostic generators,
- target description generators,
- benchmark harnesses,
- fuzz harness generators,
- documentation generators,
- compile-database tools.

HPC-2 tools must produce deterministic outputs if those outputs enter the compiler build.

Generated code is subject to the same rules as handwritten code.

---

## 38.4 Compiler correctness hierarchy

HPC compilers must obey the following correctness hierarchy.

Highest priority:

1. semantic correctness,
2. memory safety,
3. deterministic translation,
4. security,
5. compile-time boundedness,
6. generated-code performance,
7. compile-time speed,
8. compiler maintainability,
9. compiler convenience.

A lower-priority goal must never defeat a higher-priority requirement.

Examples:

- Faster compilation must not cause miscompilation.
- Better optimization must not break determinism.
- Better diagnostics must not change codegen silently.
- Smaller binaries must not remove required security checks.
- Simpler pass code must not rely on silent IR assumptions.

---

## 38.5 Miscompilation policy

Miscompilation is a Severity 0 defect.

A miscompilation exists if the compiler emits code that violates the observable behavior of the source program under the documented language standard, target ABI, and selected compiler options.

Miscompilation includes:

- incorrect control flow,
- incorrect data flow,
- incorrect memory ordering,
- incorrect floating-point behavior under selected flags,
- incorrect exception behavior,
- incorrect lifetime handling,
- incorrect initialization,
- incorrect destructor ordering,
- incorrect volatile behavior,
- incorrect atomic behavior,
- incorrect thread-local behavior,
- incorrect inline assembly handling,
- incorrect relocation,
- incorrect debug info that changes codegen semantics,
- incorrect profile-guided transformation,
- incorrect LTO merging,
- incorrect JIT patching,
- incorrect deoptimization state.

A miscompilation discovered after merge requires:

1. immediate revert or quarantine,
2. regression test,
3. minimal reproducer,
4. root-cause analysis,
5. lint or CI rule where possible,
6. extermination report.

---

## 38.6 Internal compiler error policy

An internal compiler error is a compiler crash, assertion failure, abort, or uncontrolled diagnostic failure.

### 38.6.1 Valid input

An internal compiler error on valid input is Severity 0.

Valid input means source code, IR, profile data, object files, or link inputs accepted by the documented compiler interface.

### 38.6.2 Invalid input

An internal compiler error on invalid input is Severity 1 unless it is exploitable.

For invalid input, the compiler should emit:

- clear diagnostics,
- source location where possible,
- no secret leakage,
- no unbounded resource usage,
- no memory unsafety.

### 38.6.3 Compiler robustness

The compiler must not:

- crash on malformed but syntactically bounded input without diagnostics,
- hang indefinitely,
- consume unbounded memory,
- emit partial invalid artifacts silently,
- continue translation after unrecoverable semantic failure.

If compilation cannot continue, the compiler must fail loudly and deterministically.

---

## 38.7 Language conformance requirements

An HPC compiler must document its language conformance state.

Required documentation:

- supported language standard,
- unsupported language features,
- partially supported features,
- implementation-defined behavior catalog,
- target-specific behavior catalog,
- ABI assumptions,
- library assumptions,
- feature-test macro behavior,
- module support status,
- contract support status,
- reflection support status,
- floating-point model,
- exception model,
- thread model,
- atomic model.

For C++26 compilers, the compiler must maintain a feature matrix.

Example:

```text
docs/compiler/cxx26_feature_matrix.md
```

The feature matrix must include:

```text
feature | status | gate | notes | tests | evidence
```

Silent language-feature fallback is banned.

If a feature is unavailable, the compiler must either:

1. reject the code with a clear diagnostic, or
2. gate the feature through an explicit documented mechanism.

---

## 38.8 Implementation-defined behavior policy

Implementation-defined behavior is allowed only if it is:

- named,
- documented,
- target-controlled,
- tested,
- visible in diagnostics where relevant.

The compiler must provide an implementation-defined behavior catalog.

The catalog must include:

- type sizes,
- signedness of `char`,
- alignment rules,
- endianness,
- floating-point model,
- exception ABI,
- name mangling rules,
- TLS model,
- attribute behavior,
- pragma behavior,
- diagnostic behavior,
- module cache behavior,
- initialization order rules,
- linkage rules,
- visibility rules.

Undocumented implementation-defined behavior is a Severity 1 defect.

If implementation-defined behavior affects security or optimization legality, it is Severity 0 until documented.

---

## 38.9 Undefined behavior policy

Compilers must not use undefined behavior as a silent optimization license.

Allowed optimization based on undefined behavior is only permitted if all of the following are true:

1. The language standard permits the assumption.
2. The compiler option explicitly enables the behavior.
3. The behavior is documented.
4. The optimization is diagnosable where possible.
5. The optimization does not break security-critical bounds checks unless explicitly allowed.
6. The optimization is testable.
7. The optimization can be disabled.

Banned:

- silently removing security checks because of UB assumptions,
- silently deleting overflow checks,
- silently removing bounds checks,
- silently assuming unreachable code is dead,
- silently transforming suspicious code into faster but semantically different code.

If a compiler exploits UB, the pass must state:

```cpp
// CEP:HPC-UB: Uses strict-aliasing UB assumption.
// CEP:HPC-UB-GATE: -fstrict-aliasing.
// CEP:HPC-UB-PROOF: no type-punning across analyzed region.
```

---

## 38.10 Deterministic translation

HPC compilers must be deterministic by default.

Deterministic translation means:

> Same source + same compiler version + same flags + same target configuration + same dependencies + same profile data + same environment contract = same diagnostics, same IR, same object output, same disassembly, same remarks, same debug artifacts.

Allowed exceptions must be explicit and documented.

Examples of allowed intentional variation:

- embedded build timestamp if enabled by explicit option,
- embedded source path if enabled by explicit option,
- randomized ASLR-related runtime behavior not present in object output.

Banned sources of nondeterminism:

- pointer address hashing,
- unordered container iteration order,
- hash map iteration order,
- file iteration order,
- directory iteration order,
- environment variables unless explicitly declared,
- locale,
- timezone,
- current time,
- random seeds,
- thread scheduling order,
- unstable module cache keys,
- unstable pass IDs,
- unstable symbol ordering,
- unstable diagnostic ordering,
- unstable temporary file names embedded into output,
- unstable build paths embedded into output unless remapped.

Parallel compilation must produce deterministic output.

If parallel compilation cannot be made deterministic, parallelism must be disabled by default or explicitly gated.

---

## 38.11 Compile-time performance class

Compile time is a performance cost.

HPC compilers must treat compile-time and compile-memory as CEP costs.

Every HPC-0 component must document:

- expected compile time,
- worst-case compile time,
- expected memory usage,
- worst-case memory usage,
- input-size complexity,
- IR-node complexity,
- token complexity,
- instantiation complexity,
- pass repetition behavior,

Required comment fields:

```cpp
// CEP:HPC-COMPILE-COST:
// CEP:HPC-COMPILE-MEM:
// CEP:HPC-COMPLEXITY:
```

Example:

```cpp
// CEP:HPC-COMPILE-COST: 18 ms for 10k IR nodes on reference machine.
// CEP:HPC-COMPILE-MEM: 96 MB peak for 10k IR nodes.
// CEP:HPC-COMPLEXITY: O(N) expected, O(N log N) worst-case.
```

Unbounded compile-time behavior is banned in HPC-0.

Quadratic or worse behavior is allowed only if:

- it is documented,
- input bounds exist,
- evidence exists,
- regression gates exist.

---

## 38.12 Compile-time budgets

HPC compiler projects must define compile-time budgets.

Recommended budget categories:

- lexer,
- parser,
- preprocessor,
- module import,
- template instantiation,
- `constexpr` evaluation,
- reflection expansion,
- AST lowering,
- IR construction,
- IR verification,
- optimization pipeline,
- target lowering,
- register allocation,
- scheduling,
- emission,
- debug info,
- link,
- LTO,
- JIT compilation,
- profile loading.

Budgets must be named constants, not magic numbers.

Bad:

```cpp
if (pass_time > 500) fail();
```

Good:

```cpp
if (pass_time > cep::limit::hpc_pass_max_ms) fail();
```

Budget violations are CI failures unless waived.

---

## 38.13 Compiler input trust model

Compiler input is untrusted until validated.

Compiler inputs include:

- source code,
- headers,
- modules,
- precompiled headers,
- IR,
- bitcode,
- object files,
- archives,
- linker scripts,
- profiles,
- configuration files,
- target descriptions,
- plugin binaries,
- debug info,
- symbol files.

The compiler must define trust boundaries for each input class.

Required questions:

- What input is trusted?
- What input is untrusted?
- What input can be malicious?
- What input can be huge?
- What input can be recursive?
- What input can exhaust memory?
- What input can exhaust compile time?
- What input can trigger code generation?
- What input can trigger plugin loading?
- What input can affect codegen legality?

If no trust model exists, all compiler input is treated as untrusted.

---

## 38.15 Diagnostics

Diagnostics are compiler output and therefore subject to determinism and security rules.

Diagnostics must be:

- stable across runs,
- deterministic in order,
- source-location accurate,
- machine-parseable where possible,
- free of pointer addresses,
- free of hash seeds,
- free of environment leaks,
- free of secret data,
- bounded in count,
- bounded in size.

Diagnostics must not affect codegen unless explicitly documented.

If diagnostics affect codegen, the effect must be gated and tested.

Required diagnostic metadata:

```text
diagnostic ID
severity
source location
component
message
suggestion
note
```

Diagnostic IDs must be stable.

Diagnostic text may change, but diagnostic meaning must not silently change.

---

## 38.16 Optimization remarks

Optimization remarks are evidence of compiler behavior.

HPC compilers should emit machine-readable remarks for:

- inlining,
- vectorization,
- loop unrolling,
- loop interchange,
- loop fusion,
- loop distribution,
- LICM,
- common subexpression elimination,
- dead code elimination,
- function specialization,
- register allocation spills,
- scheduling changes,
- branch elimination,
- profile use,
- PGO mismatches,
- target-specific lowering.

Remarks must be deterministic.

Remarks must not leak:

- secrets,
- environment paths unless remapped,
- unstable IDs,
- nondeterministic ordering.

Remarks are not a substitute for evidence, but they are useful evidence.

---

## 38.17 IR contract

The intermediate representation is a contract.

An HPC compiler IR must be:

- printable,
- hashable,
- versioned,
- verifiable,
- stable,
- canonicalizable,
- target-aware but not target-contaminated,
- serializable if used across stages,
- round-trippable if text IR is normative,
- documented with semantic invariants.

IR must not rely on:

- pointer identity,
- address order,
- hash iteration order,
- uninitialized metadata,
- hidden target assumptions,
- hidden pass ordering,
- hidden global state.

IR nodes must have stable identity within a compilation unit unless identity is explicitly documented as unstable.

---

## 38.18 IR verification

Every IR mutation must be verified.

Required verifier checks:

- type correctness,
- use-def validity,
- dominance validity,
- terminator validity,
- block linkage validity,
- metadata validity,
- target constraint validity,
- alignment validity,
- attribute validity,
- linkage validity,
- calling convention validity,
- debug info consistency if debug info is IR-visible.

IR verification must run:

- after parsing/lowering,
- after each HPC-0 pass,
- before target lowering,
- before emission,
- after JIT patching where feasible.

If verification is too expensive for a hot pass, the verifier may be split into cheap and full modes, but the full verifier must run in CI.

Skipping IR verification in release is allowed only if:

- the verifier cost is measured,
- the safety argument is documented,
- CI still runs full verification.

---

## 38.19 IR determinism

IR must be deterministic.

IR printing must use stable ordering:

- stable function order,
- stable block order,
- stable instruction order,
- stable metadata order,
- stable attribute order,
- stable debug order.

IR hashing must not depend on:

- pointer values,
- allocation order,
- hash seed,
- map iteration order,
- thread order.

If IR is serialized, serialization must be deterministic.

Serialized IR must include:

- IR version,
- compiler version,
- target configuration hash,
- pass pipeline hash,
- feature gate hash.

---

## 38.20 Pass pipeline contract

The pass pipeline must be explicit.

Required pipeline documentation:

- pass order,
- pass version,
- pass dependencies,
- pass options,
- pass enable/disable gates,
- pass cost model,
- pass target restrictions,
- pass required analyses,
- pass invalidated analyses,
- pass preserved invariants,
- pass evidence.

The pass pipeline must be versioned.

Bad:

```text
run optimizer
```

Good:

```text
pipeline: hpc-opt-2026-09
passes: verify, canonicalize, inline, licm, gv, dce, lower-target
```

Changing pass order is a semantic event.

Pass-order changes require:

- review,
- benchmark evidence,
- golden IR update,
- disassembly review,
- regression test.

---

## 38.21 Pass certification

Every HPC-0 pass must be certified.

A pass is certified only if it has:

1. purpose,
2. legality conditions,
3. input requirements,
4. output guarantees,
5. preserved invariants,
6. invalidated analyses,
7. cost model,
8. failure policy,
9. target dependencies,
10. tests,
11. golden IR,
12. benchmark evidence,
13. fuzz evidence where applicable.

Required pass comment fields:

```cpp
// CEP:HPC-PASS:
// CEP:HPC-PASS-KIND:
// CEP:HPC-PASS-INPUT:
// CEP:HPC-PASS-OUTPUT:
// CEP:HPC-PASS-ANALYSIS-REQUIRED:
// CEP:HPC-PASS-ANALYSIS-PRODUCED:
// CEP:HPC-PASS-ANALYSIS-INVALIDATED:
// CEP:HPC-PASS-LEGALITY:
// CEP:HPC-PASS-PRESERVES:
// CEP:HPC-PASS-COST:
// CEP:HPC-PASS-FAILURE:
// CEP:HPC-PASS-TARGET:
// CEP:HPC-PASS-EVIDENCE:
```

Example:

```cpp
// CEP:HPC-PASS: licm
// CEP:HPC-PASS-KIND: loop transformation
// CEP:HPC-PASS-INPUT: SSA IR with loop info
// CEP:HPC-PASS-OUTPUT: SSA IR with hoisted invariant operations
// CEP:HPC-PASS-ANALYSIS-REQUIRED: loop, dominance, alias, side-effect
// CEP:HPC-PASS-ANALYSIS-PRODUCED: updated loop invariants
// CEP:HPC-PASS-ANALYSIS-INVALIDATED: dominance, scalar evolution
// CEP:HPC-PASS-LEGALITY: no side effects, no alias conflict, no control dependence change
// CEP:HPC-PASS-PRESERVES: program semantics, memory ordering, exception behavior
// CEP:HPC-PASS-COST: O(N) expected, O(N log N) worst-case
// CEP:HPC-PASS-FAILURE: aborts transformation if legality cannot be proven
// CEP:HPC-PASS-TARGET: target-independent
// CEP:HPC-PASS-EVIDENCE: golden IR licm_01, fuzz licm_fuzz_04, bench HPC-113
```

---

## 38.22 Pass legality

A pass must not transform code unless legality is proven.

Legality proof may include:

- type rules,
- alias analysis,
- dependence analysis,
- control-flow analysis,
- memory-order analysis,
- overflow analysis,
- alignment analysis,
- initialization analysis,
- exception analysis,
- target constraint analysis.

If legality cannot be proven, the pass must not perform the transformation.

Silent conservative fallback is allowed only if documented.

Banned:

- transforming because it is usually safe,
- transforming because no test failed,
- transforming because profiling suggests it,
- transforming because target prefers it,
- transforming because another compiler does it.

Every transformation must answer:

> Under what exact conditions is this transformation legal?

If the answer is unknown, the transformation is not allowed.

---

## 38.23 Optimization assumption policy

Optimizations often rely on assumptions.

All optimization assumptions must be explicit.

Examples:

- no aliasing,
- aligned access,
- no overflow,
- no NaN,
- no side effects,
- no exception,
- no atomic synchronization,
- no volatile access,
- no signal interaction,
- no interrupt interaction,
- no concurrent mutation,
- initialized memory,
- finite loop,
- known trip count,
- known function visibility,
- no interposition,
- no dynamic loading interference.

Each assumption must be one of:

1. proven statically,
2. enforced by runtime check,
3. documented and gated by compiler option,
4. documented as target-specific,
5. rejected.

Comment-only assumptions are banned.

---

## 38.24 Floating-point optimization policy

Floating-point transformations are restricted.

HPC compilers must not change floating-point semantics unless explicitly enabled.

Banned by default:

- reassociation,
- contraction unless allowed,
- fast-math behavior,
- NaN elimination,
- infinity elimination,
- signed-zero elimination,
- reciprocal transformation,
- division-to-multiplication transformation,
- vectorization that changes rounding,
- errno behavior changes,
- math library substitution without proof.

Allowed floating-point optimizations must document:

- rounding mode assumptions,
- exception assumptions,
- NaN assumptions,
- infinity assumptions,
- errno assumptions,
- contraction policy,
- vector-width impact,
- target FMA behavior.

If floating-point behavior is target-specific, it must live in target policy.

---

## 38.25 Loop transformation policy

Loop transformations require dependence proof.

Loop transformations include:

- unrolling,
- peeling,
- fusion,
- fission,
- interchange,
- reversal,
- tiling,
- vectorization,
- parallelization,
- invariant code motion,
- induction variable simplification,
- bound strengthening,
- loop deletion,
- loop rotation.

Each loop transformation must document:

- loop bounds,
- trip count,
- dependence proof,
- alignment proof,
- side-effect proof,
- exit condition proof,
- overflow proof,
- exception behavior,
- floating-point behavior,
- vector legality,
- scalar fallback behavior.

Loop deletion is especially dangerous.

A loop may be deleted only if the compiler proves:

- no side effects,
- no observable memory effects,
- no volatile effects,
- no atomic effects,
- no exception effects,
- no observable control-flow effects,
- bounded or irrelevant execution.

---

## 38.26 Vectorization policy

Vectorization is allowed only when legality is proven.

Vectorizer must prove:

- data dependence safety,
- alignment,
- trip count,
- masked remainder handling,
- scalar fallback,
- memory ordering,
- exception behavior,
- floating-point semantics,
- target vector ABI,
- target register pressure,
- target cost benefit.

Vectorizer must not vectorize if:

- dependence is unknown,
- alignment is unknown and target requires alignment,
- floating-point semantics would change,
- exceptions would change,
- atomics are present,
- volatile accesses are present,
- target cost model predicts regression,
- code size regression exceeds budget.

Vectorization evidence must include:

- vector width,
- vector instruction used,
- scalar fallback path,
- remainder handling,
- alignment assumption,
- measured performance,
- disassembly hash.

---

## 38.27 Inlining policy

Inlining is an optimization with semantic and compile-time consequences.

Inlining decisions must be explainable.

Required inlining data:

- caller,
- callee,
- inlining cost,
- inlining benefit,
- code size impact,
- compile time impact,
- register pressure impact,
- recursion safety,
- exception safety,
- debug impact,
- target constraints.

Inlining must not:

- cause unbounded compile-time growth,
- cause unbounded code size growth,
- change observable initialization order,
- change exception semantics,
- change linkage semantics,
- expose private symbols incorrectly,
- break determinism.

Inline heuristics must be versioned.

---

## 38.28 Interprocedural optimization policy

Interprocedural optimization requires explicit visibility and linkage analysis.

IPO includes:

- cross-module inlining,
- constant propagation across modules,
- dead argument elimination,
- function specialization,
- global value numbering,
- LTO optimization,
- cross-TU alias analysis,
- cross-TU devirtualization,
- cross-TU whole-program analysis.

IPO must prove:

- linkage,
- visibility,
- interposition rules,
- dynamic loading constraints,
- symbol resolution rules,
- initialization order constraints,
- thread visibility constraints,
- exception ABI constraints.

If whole-program assumptions are used, they must be documented.

Banned:

- assuming no interposition without evidence,
- assuming no dynamic loading without evidence,
- assuming symbol visibility without checking,
- assuming no concurrent access without proof.

---

## 38.29 Profile-guided optimization policy

Profile data is compiler input.

Profile data is untrusted until validated.

Required profile validation:

- schema version,
- compiler version,
- target hash,
- binary hash,
- source revision,
- function ID validity,
- counter validity,
- checksum,
- timestamp policy,
- path normalization,
- size bounds,
- counter bounds.

PGO must not change program semantics.

PGO may influence:

- inlining order,
- block layout,
- branch prediction hints,
- function order,
- cold/hot splitting,
- register allocation heuristics,
- unrolling thresholds.

PGO must not:

- remove required checks,
- change memory ordering,
- change floating-point semantics,
- change exception behavior,
- change observable initialization,
- change diagnostics semantics.

Profile mismatch must be detected.

If profile mismatch is detected, the compiler must either:

1. fail,
2. ignore profile with diagnostic,
3. fall back to non-PGO pipeline.

Silent use of stale profile is banned.

---

## 38.30 Target hooks

All target-specific compiler behavior must go through explicit target hooks.

Banned in generic compiler code:

```cpp
if (is_arm64) ...
```

```cpp
if (is_x86_64) ...
```

```cpp
#if defined(__riscv)
...
#endif
```

Allowed:

```cpp
target.hook.lower_instruction(insn);
```

or:

```cpp
target_policy.schedule(instruction);
```

Target hooks must be:

- versioned,
- documented,
- deterministic,
- tested,
- measured,
- isolated in target directories.

Target hooks must declare:

- target name,
- target revision,
- ISA level,
- ABI,
- endianness,
- pointer width,
- register file,
- alignment rules,
- vector width,
- cache parameters,
- latency model,
- cost model version.

---

## 38.31 Target cost model

A target cost model is mandatory for HPC compilers.

The cost model must include:

- instruction latency,
- instruction throughput,
- issue width,
- register pressure,
- spill cost,
- branch cost,
- misprediction cost,
- memory latency,
- cache behavior,
- alignment cost,
- vector operation cost,
- scalar-to-vector transition cost,
- relocation cost,
- call cost,
- return cost,
- exception cost,
- TLS access cost,
- atomic cost,
- barrier cost.

Cost model values must not be magic numbers.

They must be named and sourced.

Good:

```cpp
// CEP:HPC-TARGET-COST: arm64-a78 load latency = 4 cycles, target manual rev B.
```

Bad:

```cpp
constexpr int load_latency = 4;
```

Cost model changes require evidence.

---

## 38.32 Register allocation policy

Register allocation is HPC-0.

Register allocator must document:

- register classes,
- allocation order,
- spill policy,
- eviction policy,
- coalescing policy,
- rematerialization policy,
- live range splitting,
- interference graph construction,
- target constraints,
- debug behavior.

Register allocation must be deterministic.

Required evidence:

- register pressure,
- spill count,
- spill code size,
- rematerialization count,
- copy count,
- coalescing success rate,
- allocation time,
- allocation memory.

Register allocator heuristics must be versioned.

---

## 38.33 Instruction scheduling policy

Instruction scheduling is HPC-0.

Scheduler must document:

- dependence graph,
- latency model,
- issue model,
- hazard model,
- register pressure feedback,
- branch handling,
- memory ordering constraints,
- target barriers,
- anti-dependence handling,
- output-dependence handling.

Scheduler must preserve:

- program order where required,
- memory ordering,
- volatile semantics,
- atomic semantics,
- exception semantics,
- signal/interrupt constraints where documented.

Scheduler must be deterministic.

If scheduling is target-specific, it must be isolated in target code.

---

## 38.34 Emission policy

Object emission is HPC-0.

Emitter must guarantee:

- deterministic object layout,
- deterministic section order,
- deterministic symbol order,
- deterministic relocation order,
- deterministic debug info order,
- deterministic exception table order,
- deterministic unwind info,
- deterministic note sections.

Emitter must not embed:

- absolute source paths unless remapped,
- user names,
- host names,
- timestamps unless explicitly enabled,
- environment variables,
- random values,
- unstable temporary identifiers.

Emitter evidence must include:

- object hash,
- section list,
- symbol table hash,
- relocation table hash,
- disassembly hash.

---

## 38.35 Codegen evidence

HPC compilers must provide codegen evidence for hot paths.

Required evidence categories:

- disassembly,
- instruction count,
- branch count,
- call count,
- indirect call count,
- memory load count,
- memory store count,
- alignment behavior,
- vector usage,
- spill count,
- stack usage,
- code size,
- relocation count,
- exception table size,
- debug info impact,
- target cost estimate.

For HPC-0 emitted functions, the compiler should provide:

```cpp
// CEP:HPC-CODEGEN:
// CEP:HPC-CODEGEN-PROOF:
```

Example:

```cpp
// CEP:HPC-CODEGEN: target-optimal scalar loop for checksum on arm64-a78.
// CEP:HPC-CODEGEN-PROOF: bench HPC-201, 1 load/add per element, 0 spills.
```

---

## 38.36 Debug info policy

Debug info must not silently change codegen.

If debug info affects codegen, the effect must be documented.

Examples:

- debug intrinsics affecting scheduling,
- debug variables affecting register allocation,
- line tables affecting block layout,
- debug labels affecting symbol order.

Debug info must be deterministic.

Debug info must not contain:

- secrets,
- environment variables,
- absolute paths unless remapped,
- unstable IDs,
- nondeterministic ordering.

Debug info generation must be budgeted.

---

## 38.37 Linker and LTO policy

Linking is part of the compiler translation system.

Linker requirements:

- deterministic symbol resolution,
- deterministic archive member order,
- deterministic section placement,
- deterministic relocation processing,
- deterministic output hash,
- no environment dependence,
- no time dependence,
- no locale dependence.

LTO requirements:

- deterministic bitcode merging,
- deterministic partitioning,
- deterministic optimization order,
- deterministic symbol internalization,
- deterministic dead stripping,
- deterministic profile use.

ThinLTO or equivalent parallel LTO must produce deterministic final output.

If deterministic parallel LTO is impossible, it must be disabled by default or gated.

---

## 38.38 Binary layout policy

Binary layout must be explicit.

Required documentation:

- section layout,
- segment permissions,
- alignment,
- page size assumptions,
- relocation types,
- symbol visibility,
- export table,
- import table,
- exception tables,
- unwind tables,
- TLS model,
- note sections,
- debug sections.

Executable stack is banned unless explicitly required and documented.

Writable and executable memory is banned unless required by JIT policy and security-reviewed.

---

## 38.39 JIT policy

JIT compilers are HPC-0 when they generate executable code at runtime.

JIT compilation must have explicit budgets:

- compile latency,
- compile memory,
- code cache size,
- patch time,
- invalidation time,
- deoptimization time,
- relocation time,
- symbol resolution time.

JIT must enforce:

- W^X,
- code cache bounds,
- relocation correctness,
- patchpoint validity,
- instruction alignment,
- target hazard constraints,
- thread synchronization during patching,
- safe publication of generated code.

JIT must be deterministic for the same:

- input IR,
- runtime configuration,
- target state,
- profile data,
- patchpoint state.

If deterministic JIT is impossible due to runtime state, the nondeterminism must be documented and bounded.

JIT deoptimization must preserve program semantics.

JIT must not execute untrusted generated code without:

- validation,
- sandboxing,
- capability limits,
- security review.

---

## 38.40 Runtime patching policy

Runtime code patching is Severity 0 territory.

Patching must prove:

- target instruction sequence is safe to modify,
- no thread can observe a partially patched state,
- instruction boundaries are valid,
- relocations are valid,
- branch targets are valid,
- cache coherency is handled,
- pipeline hazards are handled,
- rollback is possible if required.

Patching must be logged or diagnosable in debug builds.

Patching must not leak secrets.

Patching failures must fail safely.

---

## 38.41 Compiler plugin policy

Compiler plugins are security-critical.

Plugins must be:

- versioned,
- reviewed,
- deterministic,
- sandboxed where possible,
- explicitly loaded,
- documented,
- tested,
- hash-pinned.

Plugins must not:

- silently change codegen,
- silently change diagnostics,
- silently change pass ordering,
- introduce nondeterminism,
- access network without approval,
- access environment without approval,
- leak source code,
- leak secrets.

A plugin that affects HPC-0 behavior is itself HPC-0-relevant.

---

## 38.42 Compiler supply chain

Compiler supply chain is part of HPC security.

Required:

- pinned compiler version,
- pinned assembler version,
- pinned linker version,
- pinned standard library version,
- pinned runtime library version,
- pinned target description version,
- pinned pass pipeline version,
- pinned cost model version,
- pinned profile schema version,
- artifact hashes,
- reproducible builds.

Banned:

- fetching arbitrary compiler plugins during release builds,
- fetching arbitrary target descriptions during release builds,
- telemetry in release compiler builds,
- nondeterministic package resolution,
- mutable compiler toolchain tags,
- unsigned compiler artifacts where signature policy exists.

Self-hosted compilers must have bootstrap validation.

Bootstrap validation should include:

- stage comparison,
- artifact hash comparison,
- behavioral test suite,
- benchmark comparison,
- diagnostics comparison.

---

## 38.43 Compiler testing requirements

HPC compilers require aggressive testing.

Required test classes:

1. language conformance tests,
2. unit tests,
3. IR golden tests,
4. disassembly golden tests,
5. diagnostic golden tests,
6. pass legality tests,
7. pass negative tests,
8. target-specific tests,
9. ABI tests,
10. layout tests,
11. exception tests,
12. floating-point tests,
13. atomic tests,
14. concurrency tests,
15. linker tests,
16. LTO tests,
17. PGO tests,
18. JIT tests,
19. deoptimization tests,
20. fuzz tests,
21. differential tests,
22. miscompilation regression tests,
23. compile-time benchmark tests,
24. code-quality benchmark tests,
25. determinism tests.

A compiler change that cannot be tested is not mergeable.

---

## 38.44 Fuzzing requirements

HPC compilers must fuzz:

- lexer,
- parser,
- preprocessor,
- module importer,
- IR parser,
- object parser,
- linker input parser,
- profile parser,
- debug info parser,
- target description parser,
- plugin interface where possible.

Fuzzing must detect:

- crashes,
- hangs,
- memory safety bugs,
- unbounded recursion,
- unbounded memory,
- unbounded compile time,
- invalid diagnostics,
- invalid IR generation,
- invalid codegen,
- assertion failures.

Fuzz failures must be reducible.

Every fuzz regression must have:

- minimal reproducer,
- test,
- severity classification,
- extermination report if merged previously.

---

## 38.45 Differential testing

Differential testing is required where feasible.

Differential testing compares compiler behavior against:

- reference interpreter,
- older stable compiler version,
- alternative optimization level,
- alternative backend,
- sanitized execution,
- formal model,
- target simulator,
- known-good disassembly.

Differential testing must not assume the newer compiler is correct.

When differential disagreement occurs, the compiler team must determine:

- which behavior is standard-correct,
- which behavior is target-correct,
- which behavior is option-correct,
- which compiler is defective.

Differential mismatches are Severity 0 if they indicate miscompilation.

---

## 38.46 Translation validation

Translation validation is strongly recommended.

Where possible, HPC compilers should use:

- SMT-based equivalence checking,
- alive-style transformation validation,
- IR invariant checking,
- symbolic execution,
- property-based testing,
- proof-producing optimizers.

Translation validation is not required for every pass, but passes with high miscompilation risk should prefer it.

High-risk passes:

- alias-based transformations,
- loop transformations,
- vectorization,
- memory reordering,
- dead code elimination,
- speculative devirtualization,
- profile-guided transformations,
- floating-point transformations,
- link-time optimizations.

---

## 38.47 Benchmarking HPC compilers

HPC compiler benchmarking must measure both compiler cost and output quality.

Required compiler-cost metrics:

- wall compile time,
- CPU time,
- peak memory,
- pass time,
- pass memory,
- template instantiation time,
- constexpr evaluation time,
- module import time,
- LTO time,
- link time,
- JIT compile time.

Required output-quality metrics:

- runtime performance,
- code size,
- static object size,
- instruction count,
- branch count,
- load/store count,
- vectorization rate,
- spill count,
- stack usage,
- relocation count,
- debug info size.

Benchmarks must be deterministic.

Benchmark artifacts must include:

- compiler version,
- flags,
- target,
- input,
- profile data hash,
- environment contract,
- artifact hashes,
- measured results.

---

## 38.48 HPC CI gates

CI must enforce HPC requirements.

Required gates:

1. C++26 or relevant language standard mode.
2. Warnings as errors.
3. Sanitizers clean.
4. Determinism check.
5. Golden IR check.
6. Golden disassembly check.
7. Diagnostic stability check.
8. Pass legality test.
9. Miscompilation regression suite.
10. Fuzz suite.
11. Compile-time benchmark gate.
12. Compile-memory benchmark gate.
13. Output-size gate.
14. Runtime benchmark gate.
15. Target matrix tests.
16. PGO profile validation.
17. LTO determinism check.
18. JIT safety tests where applicable.
19. Plugin policy check where applicable.
20. Supply-chain pinning check.

If any Severity 0 gate fails, merge is blocked.

---

## 38.49 HPC comment fields

The following comment fields are added for HPC compilers.

Required where relevant:

```cpp
// CEP:HPC-CLASS:
// CEP:HPC-PASS:
// CEP:HPC-PASS-KIND:
// CEP:HPC-PASS-INPUT:
// CEP:HPC-PASS-OUTPUT:
// CEP:HPC-PASS-ANALYSIS-REQUIRED:
// CEP:HPC-PASS-ANALYSIS-PRODUCED:
// CEP:HPC-PASS-ANALYSIS-INVALIDATED:
// CEP:HPC-PASS-LEGALITY:
// CEP:HPC-PASS-PRESERVES:
// CEP:HPC-PASS-COST:
// CEP:HPC-PASS-FAILURE:
// CEP:HPC-PASS-TARGET:
// CEP:HPC-PASS-EVIDENCE:
// CEP:HPC-IR:
// CEP:HPC-TRANSFORM:
// CEP:HPC-UB:
// CEP:HPC-UB-GATE:
// CEP:HPC-UB-PROOF:
// CEP:HPC-COMPILE-COST:
// CEP:HPC-COMPILE-MEM:
// CEP:HPC-COMPLEXITY:
// CEP:HPC-TARGET-MODEL:
// CEP:HPC-CODEGEN:
// CEP:HPC-CODEGEN-PROOF:
// CEP:HPC-PGO:
// CEP:HPC-JIT:
// CEP:HPC-DETERMINISM:
```

---

## 38.50 `CEP:HPC-CLASS`

Use this field to identify HPC class.

Allowed values:

```text
HPC-0
HPC-1
HPC-2
```

Example:

```cpp
// CEP:HPC-CLASS: HPC-0
```

---

## 38.51 `CEP:HPC-IR`

Use this field to describe IR role.

Examples:

```cpp
// CEP:HPC-IR: Builds target-independent SSA from lowered AST.
```

```cpp
// CEP:HPC-IR: Verifies dominance and use-def chains after optimization.
```

---

## 38.52 `CEP:HPC-TRANSFORM`

Use this field to describe transformation role.

Examples:

```cpp
// CEP:HPC-TRANSFORM: Hoists loop-invariant memory loads.
```

```cpp
// CEP:HPC-TRANSFORM: Vectorizes aligned fixed-trip-count loops.
```

---

## 38.53 `CEP:HPC-DETERMINISM`

Use this field to state deterministic behavior.

Examples:

```cpp
// CEP:HPC-DETERMINISM: deterministic; no hash-order dependence.
```

```cpp
// CEP:HPC-DETERMINISM: deterministic if parallelism disabled.
```

If nondeterminism exists:

```cpp
// CEP:HPC-DETERMINISM: nondeterministic due to optional parallel LTO; disabled by default.
```

---

## 38.54 HPC review checklist

A compiler change is HPC-compliant only if all relevant items are true.

### Correctness

- [ ] No miscompilation.
- [ ] No silent semantic change.
- [ ] No UB exploitation without gate.
- [ ] No floating-point semantic change without gate.
- [ ] No memory-order change.
- [ ] No exception behavior change.
- [ ] No initialization order change.
- [ ] No ABI break.

### Determinism

- [ ] Diagnostics deterministic.
- [ ] IR deterministic.
- [ ] Object output deterministic.
- [ ] Disassembly deterministic.
- [ ] Remarks deterministic.
- [ ] LTO deterministic.
- [ ] PGO pipeline deterministic.
- [ ] Parallel compilation deterministic or gated.

### Compile-time performance

- [ ] Compile-time budget documented.
- [ ] Compile-memory budget documented.
- [ ] Complexity documented.
- [ ] No unbounded recursion.
- [ ] No unbounded instantiation.
- [ ] No unbounded pass repetition.
- [ ] Benchmark evidence present.

### Pass certification

- [ ] Pass contract present.
- [ ] Legality conditions present.
- [ ] Analyses documented.
- [ ] Invalidations documented.
- [ ] Failure policy documented.
- [ ] Target dependence documented.
- [ ] Evidence present.

### Target

- [ ] No target checks in generic code.
- [ ] Target hooks explicit.
- [ ] Target cost model documented.
- [ ] Target assumptions enforced.
- [ ] Target changes measured.

### Codegen

- [ ] Disassembly reviewed.
- [ ] Instruction count reviewed.
- [ ] Spills reviewed.
- [ ] Stack usage reviewed.
- [ ] Relocations reviewed.
- [ ] Code size reviewed.
- [ ] Debug impact reviewed.

### Security

- [ ] Untrusted input validated.
- [ ] Resource limits enforced.
- [ ] No secret leakage.
- [ ] No unsafe plugin behavior.
- [ ] No executable writable memory outside policy.
- [ ] Profile data validated.
- [ ] Supply chain pinned.

---

## 38.55 HPC violation severity

### Severity 0 HPC violations

Examples:

- miscompilation,
- nondeterministic object output,
- invalid IR accepted silently,
- pass transforms without legality proof,
- UB-based optimization without gate,
- floating-point semantic change without gate,
- profile silently stale,
- JIT patch race,
- W^X violation,
- compiler crash on valid input,
- secret leakage in diagnostics,
- hard-coded target assumption in generic code,
- target hook missing layout proof,
- linker nondeterminism,
- LTO semantic change without evidence,
- untrusted input causing unbounded compile time,
- generated compiler table without golden test.

Response:

1. Block merge.
2. Revert or quarantine if merged.
3. Add regression test.
4. Add minimal reproducer.
5. Add extermination report.
6. Add lint or CI rule if possible.

### Severity 1 HPC violations

Examples:

- missing pass evidence,
- missing compile-time budget,
- missing IR verifier in non-critical path,
- missing deterministic remark ordering,
- missing target cost source,
- missing diagnostic ID stability,
- missing PGO schema documentation,
- missing JIT budget documentation.

Response:

1. Block merge unless emergency waiver.
2. Require repair.
3. Waiver must expire.

### Severity 2 HPC violations

Examples:

- poor pass naming,
- vague compiler comment,
- stale remark text,
- missing optional HPC comment field,
- unclear target documentation.

Response:

- reject or request repair.

---

## 38.56 HPC extermination examples

### Example 1: Silent vectorization with unknown dependence

Violation:

```cpp
// Vectorize loop.
for (...)
```

No dependence proof.

Response:

```text
EXTERMINATE
Reason: vectorization without dependence proof.
Rule: CEP&CC 38.26
Action: disable vectorization or add legality proof.
```

### Example 2: Nondeterministic pass order

Violation:

```cpp
for (auto& pass : pass_map) run(pass);
```

`pass_map` iteration order is unstable.

Response:

```text
EXTERMINATE
Reason: nondeterministic pass execution order.
Rule: CEP&CC 38.20
Action: use explicit ordered pipeline.
```

### Example 3: PGO uses stale profile silently

Violation:

Compiler ignores profile version mismatch.

Response:

```text
EXTERMINATE
Reason: stale profile used silently.
Rule: CEP&CC 38.29
Action: fail or fall back with diagnostic.
```

### Example 4: Generic backend contains target if

Violation:

```cpp
if (target == Target::arm64) {
  emit_arm64_sequence();
}
```

Response:

```text
FAIL
Reason: target-specific logic in generic backend.
Rule: CEP&CC 38.30
Action: move to target hook.
```

### Example 5: JIT patch without synchronization

Violation:

JIT patches live code without safe publication.

Response:

```text
EXTERMINATE
Reason: unsafe runtime patching.
Rule: CEP&CC 38.40
Action: revert and implement safe patch protocol.
```

---

## 38.57 HPC example: compliant optimization pass

```cpp
// CEP:WHAT: Hoists loop-invariant scalar loads from inner loops.
// CEP:WHY: Reduces redundant memory traffic in hot compiler IR transformations.
// CEP:STATUS: complete
// CEP:FAILURE: Returns PassError::unsupported if legality cannot be proven.
// CEP:ASSUMES: SSA form, loop info, alias analysis available.
// CEP:COST: O(N) expected, O(N log N) worst-case on IR nodes.
// CEP:EVIDENCE: golden IR licm_01, fuzz licm_fuzz_04, bench HPC-113.
// CEP:SECURITY: IR input may be untrusted; verifier runs before pass.
// CEP:HPC-CLASS: HPC-0
// CEP:HPC-PASS: licm
// CEP:HPC-PASS-KIND: loop transformation
// CEP:HPC-PASS-INPUT: SSA IR with loop and alias analysis
// CEP:HPC-PASS-OUTPUT: SSA IR with hoisted invariant loads
// CEP:HPC-PASS-ANALYSIS-REQUIRED: loop, dominance, alias, side-effect
// CEP:HPC-PASS-ANALYSIS-PRODUCED: updated invariant set
// CEP:HPC-PASS-ANALYSIS-INVALIDATED: dominance, scalar evolution
// CEP:HPC-PASS-LEGALITY: no side effects, no alias conflict, no control dependence change
// CEP:HPC-PASS-PRESERVES: semantics, memory order, exception behavior
// CEP:HPC-PASS-COST: 14 ms for 10k IR nodes on reference machine
// CEP:HPC-PASS-FAILURE: aborts transformation conservatively
// CEP:HPC-PASS-TARGET: target-independent
// CEP:HPC-PASS-EVIDENCE: bench HPC-113
// CEP:HPC-COMPILE-COST: 14 ms / 10k IR nodes
// CEP:HPC-COMPILE-MEM: 64 MB peak
// CEP:HPC-COMPLEXITY: O(N) expected
// CEP:HPC-DETERMINISM: deterministic; pass iterates stable IR order
```

---

## 38.58 HPC example: compliant JIT patchpoint

```cpp
// CEP:WHAT: Patches a direct call site to a validated runtime stub.
// CEP:WHY: Runtime specialization requires replacing a call target safely.
// CEP:STATUS: complete
// CEP:FAILURE: Returns PatchError::unsafe if instruction boundaries are invalid.
// CEP:ASSUMES: patchpoint is quiescent; no thread observes partial patch.
// CEP:COST: bounded patch latency; measured HPC-JIT-201.
// CEP:EVIDENCE: jit_patch_test_07, disassembly artifact jit-9921.
// CEP:SECURITY: target stub is validated; W^X enforced.
// CEP:HPC-CLASS: HPC-0
// CEP:HPC-JIT: runtime patching
// CEP:HPC-DETERMINISM: deterministic for same patchpoint state
// CEP:HPC-CODEGEN: direct call replacement with target-safe sequence
// CEP:HPC-CODEGEN-PROOF: golden disassembly jit_patch_07
```

---

## 38.59 HPC release qualification

A compiler release is HPC-qualified only if it provides:

1. language conformance report,
2. target matrix report,
3. implementation-defined behavior catalog,
4. pass pipeline manifest,
5. target cost model version,
6. profile schema version,
7. deterministic build evidence,
8. compile-time benchmark report,
9. code-quality benchmark report,
10. miscompilation regression suite,
11. fuzz report,
12. security threat model,
13. supply-chain manifest,
14. toolchain hashes,
15. known defect list,
16. waiver list,
17. extermination report summary.

If any required artifact is missing, the compiler release is not HPC-qualified.

---

## 38.60 Final HPC clause

An HPC compiler must prove itself before it is trusted to transform code.

If a compiler component cannot show:

- what it transforms,
- why the transformation is legal,
- what assumptions it uses,
- what target it assumes,
- what cost it imposes,
- what evidence supports it,
- how it fails,
- how it remains deterministic,
- how it remains secure,

then it is not HPC-compliant.

It must be repaired, quarantined, or exterminated.

---

# 39. Resource-Constrained Systems (RCS) Overview

This chapter extends CEP&CC for systems where resources are not merely limited, but are part of the correctness contract. A resource-constrained system is not compliant because it runs. It is compliant only if every resource is bounded, owned, measured, documented, monitored, and failure-handled.

This chapter applies whenever any of the following are true:
- RAM is limited,
- flash or ROM is limited,
- stack is limited,
- heap is absent or constrained,
- CPU time is budgeted,
- deadlines exist,
- WCET (Worst-Case Execution Time) matters,
- energy is budgeted,
- battery capacity is finite,
- thermal envelope is bounded,
- storage endurance is finite,
- I/O bandwidth is bounded,
- queue capacity is bounded,
- safe-state reachability is required,
- radiation tolerance is required,
- deterministic recovery is required.

Target domains include:
- spacecraft avionics,
- flight controllers,
- satellite subsystems,
- radiation-tolerant CPUs,
- industrial controllers,
- medical embedded controllers,
- automotive ECUs,
- bare-metal firmware,
- RTOS-based control systems,
- sensor nodes,
- motor controllers,
- power converters,
- battery-powered devices,
- safety-critical actuators,
- deterministic network endpoints,
- bootloaders,
- secure elements.

Where this chapter is stricter than the general CEP&CC rules, this chapter wins. Where this chapter is silent, the rest of CEP&CC applies.

---

## 39.1 RCS prime law

The RCS prime law is:

> No resource may be hidden, unbounded, unmeasured, or silently exhaustible.
> Every resource must have a budget, an owner, evidence, and a failure policy.
> Resource exhaustion is not a surprise condition. It must be predicted, prevented, detected, contained, and handled through a documented safe-state or degraded-mode transition.

This law has five binding clauses.

### 39.1.1 No hidden resource
Every resource consumer must be identifiable.
Banned:
- hidden allocation,
- hidden stack growth,
- hidden queue growth,
- hidden retry,
- hidden lock wait,
- hidden flash write,
- hidden log write,
- hidden peripheral access,
- hidden power-state transition,
- hidden thermal throttle,
- hidden cache maintenance,
- hidden DMA transfer.

If a resource consumer cannot be named, it is not allowed.

### 39.1.2 No unbounded resource
Every resource consumer must have a bound.
Banned:
- unbounded loops,
- unbounded recursion,
- unbounded retry,
- unbounded queue depth,
- unbounded log size,
- unbounded stack usage,
- unbounded heap usage,
- unbounded flash writes,
- unbounded blocking,
- unbounded ISR execution,
- unbounded interrupt disable time.

If a bound cannot be proven, the feature is not allowed in RCS-0.

### 39.1.3 No unmeasured resource
Every bounded resource must be measured or analyzed.
Required evidence:
- static analysis,
- high-water measurement,
- WCET analysis,
- utilization analysis,
- endurance estimate,
- energy measurement,
- thermal measurement,
- queue high-water measurement.

A budget without evidence is a wish, not a constraint.

### 39.1.4 No resource without an owner
Every resource region, pool, queue, task, interrupt, and fault must have an owner.
Owner means:
- a named component,
- a named module,
- a named team,
- a named review authority.

Unowned resources are defects.

### 39.1.5 No resource exhaustion without a failure policy
Every resource must define what happens when its budget is exhausted.
Allowed failure policies:
- return explicit error,
- drop non-critical item,
- enter degraded mode,
- enter safe state,
- reset subsystem,
- escalate fault,
- trigger watchdog.

Banned:
- silent continuation,
- undefined behavior,
- crash without diagnostics,
- partial artifact emission,
- hidden corruption.

Violations of the RCS prime law are Severity 0 in RCS-0 code.

---

## 39.2 RCS conformance classes

RCS defines three system classes.

### 39.2.1 RCS-0: Hard real-time or safety-critical constrained code
RCS-0 is the strictest class.
RCS-0 applies when any of the following are true:
- missing a deadline can cause hazard,
- resource exhaustion can cause unsafe behavior,
- power loss can cause unsafe behavior,
- storage corruption can cause unsafe behavior,
- watchdog failure can cause unsafe behavior,
- radiation upset can cause unsafe behavior,
- the system must enter a safe state on fault,
- the system is certifiable or safety-related,
- the system controls actuators,
- the system controls power delivery,
- the system controls propulsion,
- the system controls life-critical functions.

RCS-0 requirements:
- static allocation by default,
- no general-purpose heap after initialization,
- bounded stacks,
- bounded execution paths,
- WCET evidence,
- schedulability evidence,
- energy budget evidence,
- storage endurance evidence,
- explicit failure policy,
- explicit safe-state policy,
- watchdog policy,
- degraded-mode policy,
- recovery policy,
- deterministic I/O queue policy,
- fault table,
- fault injection evidence,
- memory protection where safety demands it.

RCS-0 code must not throw exceptions.
RCS-0 code must not panic.
RCS-0 code must not abort without a documented fault path.
RCS-0 code must not rely on operating-system convenience services unless those services are proven deterministic and bounded.

### 39.2.2 RCS-1: Soft real-time constrained code
RCS-1 applies to embedded or constrained systems where deadlines matter but are not safety-critical.
Examples:
- telemetry aggregators,
- user-interface controllers,
- data loggers,
- non-critical sensor hubs,
- diagnostics panels,
- non-safety gateways.

RCS-1 requirements:
- bounded memory,
- bounded CPU time,
- bounded queues,
- bounded retries,
- explicit timeout policy,
- explicit failure policy,
- measured or estimated WCET where practical,
- log quotas,
- storage budgets,
- watchdog where practical.

RCS-1 may use controlled dynamic allocation if the allocator is deterministic and documented.

### 39.2.3 RCS-2: Offline or support tooling for constrained systems
RCS-2 applies to:
- host tools,
- firmware generators,
- image builders,
- flash tools,
- telemetry analyzers,
- test harnesses,
- simulation tools,
- configuration generators,
- linker script generators,
- table generators.

RCS-2 is not runtime constrained code, but its outputs must not violate RCS rules.

---

## 39.3 Resource budget document

Every RCS project must maintain a resource budget.
The resource budget is a normative artifact.
It is not a comment. It is not a wiki page. It is a versioned, reviewed, enforced artifact.

### 39.3.1 Required budget categories
The resource budget must include:
- RAM regions,
- ROM/flash regions,
- static object sizes,
- stack budgets,
- heap pools,
- queue capacities,
- buffer sizes,
- CPU utilization,
- WCET budgets,
- ISR latency budgets,
- energy budgets,
- thermal thresholds,
- storage write budgets,
- log quotas,
- watchdog deadlines,
- timeout constants,
- safe-state requirements,
- recovery budgets,
- degraded-mode budgets.

### 39.3.2 Budget entry format
Each budget entry must include:
- name,
- unit,
- value,
- owner,
- source,
- evidence ID,
- margin,
- last verified date,
- verification method.

Example:
```text
name: control_pool
unit: bytes
value: 4096
owner: control-team
source: system configuration table v7
evidence: RCS-MEM-014
margin: 768 bytes
last_verified: 2026-09-10
method: static analysis + runtime high-water
```

---

# 40. RCS Memory and Allocation Policy

Memory is a first-class constrained resource.
RCS code must know:
- where every byte lives,
- who owns it,
- when it is initialized,
- when it is freed,
- how much margin remains,
- what happens on exhaustion,
- what happens on corruption,
- what happens on power loss.

---

## 40.1 RAM usage

All RAM usage must be classified.

### 40.1.1 Required RAM categories
- code resident in RAM,
- constants copied to RAM,
- static data,
- zero-initialized data,
- stacks,
- interrupt stacks,
- heap pools,
- DMA buffers,
- peripheral buffers,
- communication buffers,
- log buffers,
- diagnostic buffers,
- storage cache,
- filesystem buffers,
- scratch memory,
- secure memory,
- retention memory,
- ECC/parity overhead,
- MPU/MMU table memory,
- vector table memory.

### 40.1.2 RAM region contract
Every RAM region must have:
- name,
- size,
- owner,
- alignment,
- cacheability,
- initialization policy,
- access policy,
- high-water mark,
- margin,
- evidence,
- corruption policy,
- power-loss policy.

Unowned RAM is a defect.
Uninitialized RAM is a defect unless explicitly documented as scratch.

---

## 40.2 Static allocation

Static allocation is the default for RCS-0.

### 40.2.1 Allowed static allocation uses
- fixed control blocks,
- fixed task stacks,
- fixed message buffers,
- fixed I/O queues,
- fixed DMA descriptors,
- fixed lookup tables,
- fixed state machines,
- fixed log ring buffers,
- fixed configuration objects,
- fixed calibration tables,
- fixed fault records.

### 40.2.2 Static sizing rules
Static allocation must be sized by named constants.
Bad:
```cpp
ControlBlock blocks[64];
```
Good:
```cpp
ControlBlock blocks[cep::rcs::kMaxControlBlocks];
```
and:
```cpp
// CEP:WHAT: Maximum number of simultaneous control blocks.
// CEP:WHY: Derived from system configuration and actuator count.
// CEP:ASSUMES: kMaxControlBlocks matches hardware configuration table.
// CEP:EVIDENCE: config review RCS-CFG-007.
inline constexpr std::size_t kMaxControlBlocks = 12;
```

### 40.2.3 Static overflow rules
Static allocation must not silently exceed its region.
Required:
- static assertions on size,
- linker map analysis,
- region boundary checks,
- high-water instrumentation where practical.

Example:
```cpp
static_assert(
    sizeof(ControlBlock) * cep::rcs::kMaxControlBlocks
        <= cep::rcs::limit::control_pool_bytes,
    "control pool overflow");
```

---

## 40.3 Heap policy

General-purpose heap is banned in RCS-0 after initialization unless explicitly waived.

### 40.3.1 Allowed allocator types
If heap is used, it must be one of:
- fixed-size pool allocator,
- arena allocator,
- slab allocator,
- static buffer allocator,
- project-approved deterministic allocator.

### 40.3.2 Banned heap patterns in RCS-0
Banned:
- global `new` in control paths,
- global `delete` in control paths,
- `malloc` in control paths,
- `free` in control paths,
- `realloc`,
- unbounded container growth,
- exception-based allocation failure handling,
- hidden allocator callbacks,
- polymorphic allocators without review,
- `std::vector` growth in control paths,
- `std::string` growth in control paths,
- `std::function` capture allocation,
- `std::shared_ptr` control block allocation in hot paths,
- iostream allocation,
- formatting allocation.

---

## 40.4 Bounded stacks

Every thread, task, interrupt handler, and exception context must have a bounded stack.

### 40.4.1 Banned stack patterns in RCS-0
- no unbounded recursion,
- no direct recursion unless bounded and proven,
- no indirect recursion,
- no `alloca`,
- no variable-length arrays,
- no large automatic aggregates unless budgeted,
- no deep call chains without evidence,
- no exception unwind stacks,
- no coroutine heap frames,
- no hidden compiler-generated temporaries on the stack,
- no large by-value parameters,
- no large by-value returns,
- no formatted output on stack buffers without bound.

### 40.4.2 Stack overflow response
Stack overflow detection must not silently continue.
Allowed responses:
- safe-state transition,
- fatal fault,
- subsystem reset,
- watchdog escalation.

Banned:
- logging and continuing,
- ignoring overflow flag,
- resetting high-water mark without analysis.

---

# 41. RCS CPU, WCET, and Execution Paths

CPU time is a constrained resource.
RCS code must not merely be fast on average. It must be bounded in the worst case.
Average performance is irrelevant. Worst-case performance is the contract.

---

## 41.1 WCET requirement

Every RCS-0 task, control loop, interrupt handler, and time-critical function must have a WCET estimate.
WCET means worst-case execution time.

### 41.1.1 WCET evidence contents
WCET evidence must include:
- target CPU,
- target frequency,
- cache state,
- flash wait states,
- RAM/ROM placement,
- branch prediction state,
- interrupt exposure,
- preemption exposure,
- memory contention,
- peripheral latency,
- compiler version,
- compile flags,
- analysis method,
- measurement method,
- artifact ID,
- worst-case input,
- worst-case path.

### 41.1.2 WCET comment
WCET claims require:
```cpp
// CEP:RCS-WCET:
```
Example:
```cpp
// CEP:RCS-WCET: 210 us on leon3-gr712 at 200 MHz, worst-case I-cache miss,
// artifact RCS-WCET-014.
```

---

## 41.2 Bounded execution paths

All execution paths in RCS-0 must be bounded.

### 41.2.1 Banned unbounded patterns
- unbounded loops,
- unbounded recursion,
- unbounded retry loops,
- unbounded spin waits,
- unbounded search over dynamically growing data,
- unbounded queue traversal,
- unbounded linked-list traversal,
- unbounded tree traversal,
- unbounded dynamic dispatch chains,
- unbounded state machine cycles.

### 41.2.2 Retry policy
Every bounded retry policy must have:
- max attempts,
- delay policy,
- timeout policy,
- failure action,
- evidence.

Bad:
```cpp
while (!ready()) {
    retry();
}
```
Good:
```cpp
for (std::uint32_t attempt = 0; attempt < cep::rcs::limit::max_device_retries;
     ++attempt) {
    if (ready()) return std::expected<void, DeviceError>{};
    wait_one_tick();
}
return std::unexpected(DeviceError::timeout);
```

---

## 41.3 Interrupt latency

Interrupt latency must be bounded.

### 41.3.1 ISR rules
ISRs must be short and bounded.
ISRs must not:
- allocate,
- block,
- wait on locks,
- wait on queues without bounded timeout,
- perform filesystem operations,
- perform flash writes unless explicitly budgeted,
- perform formatting,
- perform logging beyond bounded trace buffers,
- perform long computation,
- perform recovery,
- perform network operations.

ISRs should:
- acknowledge hardware,
- capture minimal state,
- post to bounded queue,
- schedule deferred work,
- return.

### 41.3.2 Interrupt disable time
Interrupt disable time must be bounded.
Required:
- maximum disable time,
- named constant,
- evidence,
- review.

Banned:
- disabling interrupts around long operations,
- disabling interrupts around flash writes,
- disabling interrupts around formatting,
- disabling interrupts around allocation.

---

# 42. RCS Storage, Flash, and Persistence

Storage is not infinite, not infinitely fast, and not infinitely durable.
RCS storage must be bounded, predictable, corruption-aware, and power-loss-aware.

---

## 42.1 Bounded logs

Logs must be bounded.

### 42.1.1 Banned log patterns
- unbounded log files,
- unbounded fault histories,
- unbounded debug traces,
- unbounded telemetry buffers,
- logs that allocate without quota,
- logs that block control loops,
- logs that cause flash wear without budget,
- logs that contain secrets,
- logs that contain unbounded formatted strings.

### 42.1.2 Allowed log designs
- fixed ring buffer in RAM,
- selective persistence,
- severity-based throttling,
- fault-only persistent logs,
- circular fault history with fixed record count.

---

## 42.2 Flash wear management

Flash wear is a reliability constraint.
Every flash write must be justified.

### 42.2.1 Banned flash patterns
- writing logs every tick without budget,
- rewriting unchanged data,
- unbounded journal growth,
- unbalanced erase cycles,
- ignoring wear counters,
- ignoring bad-block detection,
- writing during hard real-time paths without budget.

### 42.2.2 Flash latency rules
Flash write operations in hard real-time paths must be budgeted.
If flash write latency can violate a deadline, the write must be deferred or partitioned.

---

## 42.3 Power-loss atomicity

Persistent writes must survive power loss.

### 42.3.1 Required properties
- writes are atomic or journaled,
- partially written records are detectable,
- old valid state remains reachable,
- commit points are explicit,
- rollback is possible,
- metadata consistency is validated at boot.

### 42.3.2 Banned power-loss patterns
- in-place multi-sector updates without journaling,
- assuming power will remain stable during write,
- writing configuration directly without commit marker,
- corrupting golden image during update.

---

# 43. RCS Power, Energy, and Thermal

Power is a correctness constraint.
A system that violates its energy budget may fail even if its code is functionally correct.

---

## 43.1 Sleep and wake behavior

Sleep states must be explicit.

### 43.1.1 Required sleep-state table
- state name,
- power draw,
- entry latency,
- exit latency,
- retained memory,
- lost state,
- wake sources,
- peripheral availability,
- clock behavior,
- interrupt behavior,
- brownout behavior,
- watchdog behavior,
- security behavior.

### 43.1.2 Banned sleep patterns
- hidden sleep state transitions,
- sleep entry with interrupts unsafely enabled,
- sleep entry with peripherals left in unsafe state,
- sleep entry with pending DMA,
- wake sources undocumented,
- wake latency omitted from deadline analysis.

---

## 43.2 Brownout and power rail behavior

The system must define behavior for:
- undervoltage,
- overvoltage,
- brownout,
- power rail droop,
- power-good loss,
- battery exhaustion,
- capacitor holdup exhaustion.

### 43.2.1 Power-fault safety
Power-fault handling must not rely on uninitialized memory.
Power-fault handling must not rely on heap.
Power-fault handling must be reachable from any state.

---

# 44. RCS I/O, DMA, and Peripherals

I/O is where resource constraints meet the physical world.
I/O must be bounded, timeout-aware, and failure-aware.

---

## 44.1 Bounded queues

Every queue must have a capacity.

### 44.1.1 Banned queue patterns
- unbounded queues,
- dynamically growing mailboxes,
- queues with no overflow policy,
- queues that block ISR without bounded timeout,
- queues that hide allocation,
- queues with no high-water tracking.

### 44.1.2 Queue overflow policy
Queue overflow policy must be one of:
- reject new item,
- drop newest,
- drop oldest,
- overwrite critical-safe item,
- escalate fault,
- apply backpressure.

The policy must be documented.

---

## 44.2 Timeout behavior

Every blocking I/O operation in RCS-1 and RCS-0 must have a timeout unless proven unnecessary.

### 44.2.1 Banned timeout patterns
- infinite waits in control paths,
- waits without timeout constants,
- timeouts hard-coded without rationale,
- timeouts that allow deadline violation,
- timeouts that hide hardware faults.

Good:
```cpp
// CEP:RCS-TIMEOUT: sensor read timeout 2 ms; retry 3 times; then sensor fault.
```
Bad:
```cpp
wait_forever();
```

---

## 44.3 DMA rules

DMA is powerful and dangerous.

### 44.3.1 DMA safety rules
DMA must not access memory outside its approved window.
DMA must not corrupt static data.
DMA must not introduce nondeterministic memory latency unless WCET includes it.
DMA must not be configured by untrusted input without validation.

---

# 45. RCS Concurrency and Interrupts

Concurrency must be bounded and analyzable.
RCS concurrency is not about throughput alone. It is about predictable, safe completion.

---

## 45.1 Deadlock analysis

Deadlocks must be prevented by design.

### 45.1.1 Banned deadlock patterns
- circular lock dependencies,
- unbounded lock nesting,
- lock acquisition in ISR,
- lock acquisition with interrupts disabled unless budgeted,
- recursive mutexes without proof,
- hidden lock acquisition through callbacks.

### 45.1.2 Lock-order table
If locks are used, the project must maintain a lock-order table.
Example:
```text
lock order:
1. system_state_lock
2. telemetry_lock
3. storage_lock
```
Any code acquiring locks out of order is a Severity 0 defect.

---

## 45.2 Priority inversion

Priority inversion must be bounded.

### 45.2.1 Banned priority inversion patterns
- unbounded priority inversion,
- priority donation cycles,
- priority inversion through long flash writes,
- priority inversion through I/O calls,
- priority inversion through logging.

---

# 46. RCS Failure, Watchdogs, and Safe States

RCS systems must assume failure.
Failure is not exceptional. It is part of the environment.

---

## 46.1 Watchdogs

Watchdogs are mandatory for RCS-0 unless explicitly waived with a safety argument.

### 46.1.1 Banned watchdog patterns
- blindly kicking the watchdog,
- kicking the watchdog inside a timer ISR without health validation,
- disabling the watchdog without review,
- extending watchdog timeout to hide deadline misses,
- allowing one failed component to keep the system alive falsely.

### 46.1.2 Good watchdog policy
```text
Kick watchdog only if:
- control loop completed within deadline,
- no fatal fault active,
- stack watermark valid,
- queue overflow counter below threshold,
- power state valid,
- storage health valid.
```

---

## 46.2 Safe-state transitions

Safe state is mandatory for RCS-0 systems that can cause hazard.

### 46.2.1 Safe-state reachability
Safe-state transitions must be reachable even if:
- control task missed deadline,
- watchdog expired,
- stack overflow detected,
- memory corruption detected,
- configuration invalid,
- sensor invalid,
- communication lost,
- power droop occurred,
- thermal limit exceeded.

Example:
```cpp
// CEP:RCS-SAFE-STATE: De-energize actuators within 5 ms of fatal fault.
// CEP:EVIDENCE: fault injection test RCS-FI-031.
```

---

# 47. RCS C++26 Language and Library Restrictions

This section defines how C++26 features apply to RCS environments.

---

## 47.1 `std::expected` in RCS
### Use
Use `std::expected` for recoverable errors in RCS-1.
In RCS-0, use `std::expected` only if:
- the error type is trivially destructible,
- the error type requires no allocation,
- the return value optimization (RVO) is guaranteed or measured,
- the unwrapping does not introduce hidden branches that violate WCET.
### When not to use
Do not use `std::expected` if the error payload contains `std::string` or `std::vector`.

---

## 47.2 `std::inplace_vector` in RCS
### Use
Use `std::inplace_vector` for bounded, stack-allocated dynamic sequences in RCS-0.
### Why
It provides vector-like semantics without heap allocation.
### Rules
- Capacity must be a named constant.
- Overflow behavior must be documented (e.g., `bad_alloc` equivalent or assert).
- Do not use it if the capacity exceeds the stack budget.

---

## 47.3 `std::mdspan` in RCS
### Use
Use `std::mdspan` for mapping hardware buffers, DMA regions, and memory-mapped I/O.
### Why
It provides bounds-checked, layout-aware access without allocation.
### When not to use
Do not use dynamic extents in RCS-0 if static extents can be proven.
Do not use complex layout policies that hide stride calculations in hot loops.

---

## 47.4 Coroutines in RCS
### Policy
Banned in RCS-0.
### Why
Coroutines inherently require heap allocation for the coroutine frame unless a custom, deterministic, bounded allocator is provided and proven. Even with custom allocators, the state machine resumption cost and hidden branches make WCET analysis extremely difficult.
### Allowed
Only in RCS-1 if the promise type, allocator, and resumption overhead are fully measured and bounded.

---

## 47.5 `std::print` and `std::format` in RCS
### Policy
Banned in RCS-0 and RCS-1 control paths.
### Why
Formatting allocates, locks, and performs I/O.
### Allowed
Only in RCS-2 tooling or cold diagnostic dumps where CPU and memory budgets are explicitly reserved.

---

# 48. RCS Comment Standard

RCS requires specific comment fields to document resource constraints.

---

## 48.1 Required RCS comment fields
```cpp
// CEP:RCS-CLASS:
// CEP:RCS-MEM:
// CEP:RCS-STACK:
// CEP:RCS-HEAP:
// CEP:RCS-WCET:
// CEP:RCS-SCHEDULE:
// CEP:RCS-FLASH:
// CEP:RCS-POWER:
// CEP:RCS-THERMAL:
// CEP:RCS-QUEUE:
// CEP:RCS-TIMEOUT:
// CEP:RCS-WATCHDOG:
// CEP:RCS-SAFE-STATE:
```

---

## 48.2 RCS comment example
```cpp
// CEP:FILE: hot/control/motor_control.cpp
// CEP:WHAT: Periodic motor control task for RCS-0 actuator loop.
// CEP:WHY: Maintains bounded, deterministic actuator response.
// CEP:CLASS: CEP-0, RCS-0
// CEP:STATUS: complete
// CEP:FAILURE: Returns ControlError on sensor timeout, queue overflow, or
//              safe-state request. No allocation. No throw.
// CEP:ASSUMES: sensor queue is bounded; actuator table is static.
// CEP:COST: WCET 210 us on leon3-gr712, artifact RCS-WCET-014.
// CEP:EVIDENCE: bench RCS-CTRL-011, fault injection RCS-FI-031.
// CEP:SECURITY: sensor input untrusted; range checked before use.
// CEP:RCS-CLASS: RCS-0
// CEP:RCS-MEM: static motor_pool only; no heap after boot.
// CEP:RCS-STACK: 1024 bytes budget; high-water 640 bytes; margin 384 bytes.
// CEP:RCS-WCET: 210 us worst-case, artifact RCS-WCET-014.
// CEP:RCS-SCHEDULE: 10 ms period; 8 ms deadline; max blocking 90 us.
// CEP:RCS-QUEUE: sensor queue depth 4; overflow rejects newest sample.
// CEP:RCS-TIMEOUT: sensor read timeout 2 ms; retry 3 times.
// CEP:RCS-WATCHDOG: contributes control heartbeat each successful period.
// CEP:RCS-SAFE-STATE: actuator de-energized within 5 ms on fatal fault.
```

---

# 49. RCS Review Checklist and Extermination

---

## 49.1 RCS Review Checklist

### Memory
- [ ] RAM regions documented.
- [ ] Static allocation used where required.
- [ ] Heap policy explicit.
- [ ] No hidden allocation.
- [ ] Stack budget documented.
- [ ] Stack high-water measured.
- [ ] Stack margin sufficient.
- [ ] Fragmentation analyzed if dynamic allocation exists.
- [ ] Memory protection configured where required.
- [ ] Linker map reviewed.

### CPU and scheduling
- [ ] WCET documented.
- [ ] Execution paths bounded.
- [ ] No unbounded loops.
- [ ] No unbounded retries.
- [ ] CPU budget documented.
- [ ] Schedulability evidence present.
- [ ] Interrupt latency bounded.
- [ ] Blocking time bounded.
- [ ] Priority inversion controlled.
- [ ] Task table updated.

### Storage
- [ ] Persistent data bounded.
- [ ] Logs bounded.
- [ ] Flash wear budget documented.
- [ ] Corruption detection present.
- [ ] Power-loss recovery tested.
- [ ] Rollback path documented.
- [ ] Update failure path tested.

### Failure
- [ ] Fault table updated.
- [ ] Watchdog policy valid.
- [ ] Degraded mode documented.
- [ ] Recovery path documented.
- [ ] Safe-state transition tested.
- [ ] Fault injection evidence present.

---

## 49.2 RCS Extermination Examples

### Example 1: Hidden allocation in control loop
Violation:
```cpp
void control_tick() {
    auto buffer = std::vector<std::uint8_t>(256);
    ...
}
```
Response:
```text
EXTERMINATE
Reason: heap allocation in RCS-0 control loop.
Rule: CEP&CC 40.3
Action: replace with static buffer or pool.
```

### Example 2: Unbounded retry
Violation:
```cpp
while (!sensor_ready()) {
    wait();
}
```
Response:
```text
EXTERMINATE
Reason: unbounded retry loop in RCS-0.
Rule: CEP&CC 41.2
Action: bound retries and add timeout fault path.
```

### Example 3: Blind watchdog kick
Violation:
```cpp
void timer_isr() {
    kick_watchdog();
}
```
Response:
```text
EXTERMINATE
Reason: watchdog kicked without health validation.
Rule: CEP&CC 46.1
Action: gate kick on health checks.
```

### Example 4: In-place config update
Violation:
```cpp
write_config_in_place(new_config);
```
Response:
```text
EXTERMINATE
Reason: persistent write without power-loss atomicity.
Rule: CEP&CC 42.3
Action: use A/B or journaled write.
```

### Example 5: Lock acquired in ISR
Violation:
```cpp
void isr() {
    std::lock_guard lock(state_mutex);
    ...
}
```
Response:
```text
EXTERMINATE
Reason: lock acquisition in ISR.
Rule: CEP&CC 41.3 / 45.1
Action: post to bounded queue; defer locking.
```

---

# 50. Mechanical enforcement: cep_lint

This chapter is normative.

CEP&CC requires mechanical enforcement (section 16) and reserves `.cep/` for lint configuration (section 32.1). This chapter defines the repository's enforcement tool, its rule catalog, and the contract that keeps this document synchronized with the lint configuration.

The tool is `tools/cep_lint`:

- written in C++26, compiled with the minimum warning set of section 6.3 with warnings as errors,
- classified CEP-2 (offline tooling, section 5.3),
- itself subject to CEP&CC: its own source must lint to zero severity-0 and severity-1 violations before every change (the self-lint gate),
- driven entirely by data: every pattern, threshold, severity, message, and option lives in `.cep/cep_lint.json`; the engine contains mechanism only.

The linter does not negotiate with non-compliant code (section 37). It exits non-zero when any severity-0 or severity-1 finding exists, or when the rule catalog below drifts out of sync with this document.

---

## 50.1 Invocation

```text
tools/cep_lint/build/cep_lint [options] <files or directories>
```

Options (defined in configuration, not code):

- `--config, -c <path>`: lint configuration JSON. Default: `.cep/cep_lint.json`. Environment override: `CEP_LINT_CONFIG`.
- `--self-test, -t`: run the self-test manifest (`tools/cep_lint/tests/manifest.json`) and exit.
- `--help, -h`: show usage.
- `--version, -v`: print tool and standard versions.

Exit codes (configuration data):

| Code | Meaning |
|---|---|
| 0 | No failing findings. |
| 1 | Findings at a severity listed in `fail_on` (default: severity 0 and 1), or a failed self-test scenario. |
| 2 | Bootstrap failure before or during configuration, scan, or document loading (coded `CEP-LINT-BOOT-<n>`, see 50.5). |
| 3 | Command-line usage error. |

Determinism: directory traversal is sorted, issues are sorted by file, line, rule, and message, and no output depends on locale, time, environment, or iteration order (sections 6.5 and 38.10).

---

## 50.2 Severity mapping

Lint severities are the violation classes of section 34.2:

| Lint severity | Class | Default response |
|---|---|---|
| 0 | Exterminate immediately | Exit 1; block merge |
| 1 | Exterminate unless emergency waiver | Exit 1; block merge |
| 2 | Reject and request repair | Reported; exit 0 unless `fail_on` is widened |
| 3 | Warn and educate | Reported only |

Waivers, when introduced, must follow section 34.7 (written, temporary, expiring) and live in `.cep/waivers/`.

---

## 50.3 Rule catalog

Every rule below is a key in `.cep/cep_lint.json` under `rules` and must have a `### Rule` heading in this chapter. The `CEP-LINT-DOC-SYNC` rule enforces this contract mechanically: a rule without a section here is a lint failure, and a documented rule without configuration is a lint failure (Law 8: no stale documentation).

### Rule CEP-LINT-FILE-HEADER

**Severity 1. Sections: 35, 10.2. Check: `comment_block_schema` (file header mode).**

Every first-party source file in the configured dialects must begin with a CEP file header block containing `CEP:FILE`, `CEP:WHAT`, `CEP:WHY`, `CEP:CLASS`, `CEP:STATUS`, `CEP:FAILURE`, `CEP:ASSUMES`, `CEP:COST`, and `CEP:EVIDENCE`. For C++ the first-party dialects are `.cpp` and `.hpp`; a consuming repository declares its first-party set through the configuration's `file_globs` (this repository's is the Rust tree, per the 0.3 applicability note). The declared class must be one of the defined conformance classes (`CEP-0`, `CEP-1`, `CEP-2`, `CC`, `FFI`, `HPC-0`, `HPC-1`, `HPC-2`, `RCS-0`, `RCS-1`, `RCS-2`).

Parameters: `max_start_line`, `required_fields`, `class_field`, `allowed_classes`.

Limits: the header is the first contiguous full-line comment block; content above it (license text, shebang) is a violation by design.

### Rule CEP-LINT-FUNC-BLOCK

**Severity 1. Sections: 10.2, 10.3 through 10.9. Check: `function_policy` (block mode).**

Every function definition whose body contains at least `min_body_statements` statements (default 2) must have a preceding CEP comment block containing `CEP:WHAT`, `CEP:WHY`, `CEP:STATUS`, `CEP:FAILURE`, `CEP:ASSUMES`, `CEP:COST`, and `CEP:EVIDENCE`. Between the block and the definition only punctuation-free lines (attributes, template headers, trailing declarations) are allowed.

Parameters: `required_fields`, `min_body_statements`, `gap_pattern`, `require_block_for_lambdas`.

Limits: "nontrivial" is approximated mechanically as two or more statements; trivial one-statement accessors rely on their enclosing block. File header blocks are never accepted as function blocks. Lambdas are exempt unless `require_block_for_lambdas` is set; document nontrivial lambdas in the enclosing function's block. Definitions with default arguments in the parameter list are not recognized by the extractor.

### Rule CEP-LINT-STATUS-VALUE

**Severity 2. Section: 10.5. Check: `comment_block_schema` (status value mode).**

Every `CEP:STATUS` value must be one of `complete`, `partial`, `stub`, `placeholder`.

Parameters: `status_field`, `allowed_values`.

### Rule CEP-LINT-TODO-OWNER

**Severity 1. Section: 10.10. Check: `comment_regex` (line scoped).**

The markers `TODO`, `FIXME`, `XXX`, and `HACK` (case-insensitive) are violations unless written in the sanctioned form `CEP:TODO(owner): CEP-<ticket>: text`. Anonymous work markers are banned.

Parameters: `pattern`, `icase`, `suppression_pattern`.

### Rule CEP-LINT-STUB-DECL

**Severity 1. Sections: 10.5, 10.10. Check: `comment_block_schema` (stub requirements mode).**

Any comment block declaring `CEP:STATUS: stub`, `partial`, or `placeholder` must contain `CEP:OWNER` and `CEP:TICKET` in the same block. Unowned stubs and placeholders are banned.

Parameters: `status_field`, `statuses`, `required_fields`.

### Rule CEP-LINT-PLACEHOLDER-COMMENT

**Severity 1. Sections: 3, 10.5. Check: `comment_regex` (line scoped).**

Marker text (`not implemented`, `unimplemented`, `placeholder`, `fixme`, `tbd`, `wip`, case-insensitive) in comments is a violation unless the line is a `CEP:` field line (declared status is the sanctioned form).

Parameters: `pattern`, `icase`, `suppression_pattern`.

### Rule CEP-LINT-PLACEHOLDER-TEXT

**Severity 1. Sections: 3, 10.5. Check: `string_literal_regex`.**

Marker text in string literals is a violation. Placeholders must fail loudly (section 19), not leak into runtime messages.

Parameters: `pattern`, `icase`.

### Rule CEP-LINT-MAGIC-NUMBER

**Severity 2. Sections: Law 7, 11.1 through 11.3, 33.15. Check: `numeric_literal_policy`.**

Numeric literals other than the allow-list (default: 0 and 1) are violations unless the enclosing statement is a sanctioned form: a `constexpr` or `const` declaration, an `enum`, a `static_assert`, or a preprocessor line. Sanctioned constants must still follow the constant handling rules of section 11.2.

Parameters: `allowed_values`, `exempt_contexts`.

Limits: the exemption context is the joined statement text, bounded to twelve lines, stopping at statement boundaries; literals split from their declaration across many lines rely on review. Value comparison is numeric, so `0x0` equals `0`.

### Rule CEP-LINT-MACRO-PREFIX

**Severity 2. Sections: 33.16, 8.4. Check: `macro_prefix_policy`.**

Object-like macro names must match the `CEP_` prefix pattern or the include-guard pattern. All other macro definitions are violations. In Rust sources, `macro_rules! NAME` definitions are the object-like macro analog of `#define NAME` and obey the same patterns (0.3 applicability note).

Parameters: `name_pattern`, `guard_pattern`.

Limits: function-like macro logic is banned by section 8.4 but is not yet detected mechanically; review remains required. The prefix check applies to the defined NAME of a function-like definition as well; only `#undef` and macro use sites are outside the check.

### Rule CEP-LINT-HOT-BANNED

**Severity 0. Sections: 5.1, 8.25 through 8.29, 9.2 through 9.41, 40.3. Check: `banned_token_policy`.**

In files whose declared `CEP:CLASS` is `CEP-0`, `HPC-0`, or `RCS-0`, the following tokens are exterminated on sight: `new`, `delete`, `throw`, `try`, `catch`, `dynamic_cast`, `typeid`, `virtual`, coroutine keywords, `std::function`, `std::any`, `std::shared_ptr`, `std::weak_ptr`, `std::bind`, `std::regex`, `std::format`, `std::print`, `std::println`, stream objects, `std::filesystem`, synchronization primitives, `std::thread`, `std::async`, `std::sort`, `std::stable_sort`, C I/O and allocation functions, and the allocating containers `std::vector`, `std::string`, `std::list`, `std::map`, `std::set`, and their unordered variants.

Parameters: `applies_to_classes`, `class_field`, `tokens`.

Limits: tokens are matched in code after comment and string removal, so banned names inside comments or messages are not violations. Legitimate hot-path use requires an emergency waiver (section 34.7).

### Rule CEP-LINT-STUB-BODY

**Severity 1. Sections: 10.5, 19, 20. Check: `function_policy` (stub body mode).**

A function definition with an empty body is a violation unless its associated comment block declares `CEP:STATUS: stub`, `partial`, or `placeholder` (which then requires `CEP:OWNER` and `CEP:TICKET` per `CEP-LINT-STUB-DECL`). Empty special member functions should use `= default` or `= delete`.

Parameters: `suppress_statuses`, `suppress_status_field`.

Limits: immediately-invoked lambdas inside expressions are not recognized by the extractor and rely on review.

### Rule CEP-LINT-EMPTY-CATCH

**Severity 1. Sections: Law 6, 12.2. Check: `flat_code_regex`.**

A `catch` handler with an empty body is a violation. Handle the failure or propagate it.

Parameters: `pattern`.

### Rule CEP-LINT-EMPTY-BRANCH

**Severity 2. Section: 14.5. Check: `flat_code_regex`.**

`if`, `else`, `for`, `while`, `do`, `switch`, and `try` guarding an empty block is a violation: the branch does nothing.

Parameters: `pattern`.

### Rule CEP-LINT-CONSTANT-RETURN

**Severity 2. Section: 14.5. Check: `function_policy` (constant return mode).**

A function whose body is a single `return true;`, `return false;`, or `return nullptr;` statement is a violation: the result is not computed from inputs.

Parameters: `pattern`.

Limits: guard clauses inside larger bodies are not violations by design; `return 0;` and `return 1;` are conventional exit codes and are not flagged.

### Rule CEP-LINT-NAMING-TYPE

**Severity 2. Section: 33.11. Check: `flat_code_regex` with name validation.**

Type names introduced by `struct`, `class`, `enum class`, `enum struct`, and `using` must be PascalCase without underscores.

Parameters: `pattern`, `line_group`, `name_pattern`.

Limits: template parameters and concept names are not checked; the standard already requires PascalCase (33.17) and review covers them.

### Rule CEP-LINT-NAMING-FUNC

**Severity 2. Section: 33.13. Check: `function_policy` (naming mode).**

Function names must be snake_case. Destructors, operators, and lambdas are exempt from this check.

Parameters: `name_pattern`.

Limits: same extractor limits as `CEP-LINT-FUNC-BLOCK`.

### Rule CEP-LINT-COMMENTED-CODE

**Severity 2. Section: 10.14. Check: `comment_regex` (line scoped).**

Comment lines that parse as code statements (keyword-led statements ending in a terminator, assignments, calls, or preprocessor directives) are violations. Use version control.

Parameters: `pattern`, `suppression_pattern`.

Limits: prose comments that merely mention code words are not flagged unless they end with a terminator character; keep comment lines terminated with prose punctuation.

### Rule CEP-LINT-DOC-SYNC

**Severity 1. Sections: Law 8, 16, 34.3. Check: `doc_rule_coverage`.**

This document and the lint configuration must agree: every configured rule must have a `### Rule` heading in this chapter, every documented rule must exist in the configuration, rule headings must be unique, and the document's `Version:` line must equal the configuration's `standard.version`. Any drift is a lint failure, which is the mechanical enforcement of Law 8 for this tool.

Parameters: `doc_path`, `heading_pattern`, `version_pattern`.

---

### Reserved rule CEP-LINT-ATOMIC-FILE

**Severity 1. Sections: 62.1, 62.4, 62.5. Check: `file_topology_policy`.**

First-party files must satisfy the atomic-file mandate: the line count does not exceed the limit for the file's declared `CEP:CLASS` (62.5.1: 400 lines for CEP-0/HPC-0/RCS-0, 800 for CEP-1/HPC-1/RCS-1/CC/FFI, 1200 for CEP-2/HPC-2/RCS-2), and the file name is not a junk drawer (62.4: names containing `util`, `helper`, `misc`, or `common` are rejected).

Parameters: `line_limits`, `default_limit`, `junk_names`.

Limits: the class limit uses the file header's `CEP:CLASS`; a missing class falls back to `default_limit`. Generated-code exemption (62.5.1) is not detected mechanically and relies on directory policy.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.### Reserved rule CEP-LINT-DOC-ID

**Severity 1. Sections: 68.2, 68.6.1. Check: `function_policy` (id mode).**

Every function whose body contains more than `max_id_statements` statements (default 10, the mechanical form of 68.6.1's ">10 LOC") must declare `CEP:ID: <DOMAIN>-<id>` in its comment block, with a domain from 68.2.1 and a lowercase alphanumeric identifier.

Parameters: `max_id_statements`, `id_pattern`.

Limits: same extractor limits as `CEP-LINT-FUNC-BLOCK`. Registry existence is checked by `CEP-LINT-DOC-FILE`.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.### Reserved rule CEP-LINT-DOC-FILE

**Severity 1. Sections: 68.3, 68.6.1. Check: `rosetta_policy`.**

Every identifier registered in `docs/registry.json` must have a Markdown file at `docs/functions/<DOMAIN>/<ID>.md`, and every such file must correspond to a registry entry. Registry and documentation tree must agree in both directions.

Parameters: `registry_path`, `docs_prefix`.

Limits: cross-file check performed after the per-file scan; a missing registry is a bootstrap failure when the rule is configured.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.### Reserved rule CEP-LINT-DOC-TIERS

**Severity 1. Sections: 68.3.1, 68.3.2, 68.6.1. Check: `rosetta_policy`.**

Every function documentation file must contain the two mandated tier headings: `## Tier 1: Beginner` and `## Tier 2: Silicon Reality`. Tier 2 content that relies on vague phrases ("fast", "optimized") is a review-level violation of 68.3.2.

Parameters: none.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.### Reserved rule CEP-LINT-DOC-INQUISITION

**Severity 1. Sections: 68.4, 68.6.1. Check: `rosetta_policy`.**

Every function documentation file must contain the `## Silent Failure Checklist` section addressing fallbacks, truncation, wrapping, and error codes for that function (66.10).

Parameters: none.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.### Reserved rule CEP-LINT-SECRET-SCAN

**Severity 0. Sections: 10.14, 22.13, 34.3. Check: `secret_probe_policy`.**

Comments and string literals must not contain secret-shaped content: assignment-style occurrences of `password`, `passwd`, `secret_key`, `api_key`, `apikey`, or `aws_secret_access_key`, PEM private-key headers, or AWS access-key id prefixes (`AKIA`). Prose that merely mentions the words without an assignment context is not a violation.

Parameters: `patterns`, `exempt_paths`, `suppression_pattern`.

Limits: lexical probing only; a determined obfuscated secret requires review and the 34.3 security stage.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.### Reserved rule CEP-LINT-UNSAFE-DOC

**Severity 1. Sections: 22.7, 25.7. Check: `unsafe_doc_policy`.**

Every code occurrence of `unsafe` (Rust analog of the C++ unsafe constructs) must be documented by a `CEP:UNSAFE` field in the enclosing comment block or the file header. Undocumented unsafe usage is a Severity 1 defect (25.7 requires the field on every unsafe block).

Parameters: `exempt_paths`.

Limits: word-bounded match on code lines after comment removal; string-literal occurrences of the word are not code usage unless the dialect treats them as such.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.---

## 50.4 Bootstrap error codes

Failures that occur before message templates are loaded print `CEP-LINT-BOOT-<n>` with a detail string:

| Code | Meaning |
|---|---|
| 1 | File I/O failure: unreadable configuration, include, manifest, target, or standard document. |
| 2 | JSON parse failure with file, line, and column. |
| 3 | Include cycle or excessive include depth in layered configurations. |
| 4 | Missing key: configuration schema violation or missing message template. |
| 5 | Wrong type for a key or element. |
| 6 | Unknown check primitive name. |
| 7 | Severity out of the 0 through 3 range. |
| 8 | Invalid regular expression in any pattern parameter. |

---

## 50.5 Known limits

Mechanical enforcement is lexical and structural, not semantic. The following require review, sanitizers, benchmarks, and the CI gates of sections 16 and 34.3:

- allocation and cost behavior beyond token bans (section 13 evidence),
- ignored return values and `[[nodiscard]]` discipline (8.20),
- constant naming style: section 6.2's feature-gate constants (`cep_has_modules`) conflict with section 33.15's `kPascalCase` rule; the linter deliberately does not check constant names until the standard resolves the conflict,
- macro-generated control flow (8.4),
- target-specific code outside target directories (32.5),
- optimality claims and evidence (23).

---

## 50.6 Self-verification gate

A change to the tool, the configuration, or this chapter is compliant only if all of the following pass:

1. `tools/cep_lint/build.sh` compiles with the section 6.3 warning set and `-Werror`.
2. `cep_lint tools/cep_lint/src` reports zero severity-0 and severity-1 findings (the self-lint gate required by section 16).
3. `cep_lint --self-test` passes every scenario in `tools/cep_lint/tests/manifest.json`, including exact expected violation counts per rule.
4. A sanitizer build (`MODE=asan`) passes the self-test clean (section 6.6).
5. `CEP-LINT-DOC-SYNC` passes, proving this chapter and `.cep/cep_lint.json` agree.

Adding or changing a rule requires updating the configuration and this chapter in the same change; the tool refuses the split.

For the Rust implementation of the tool in this repository, the equivalents are: `cargo build`/`cargo clippy -- -D warnings` over the workspace (the 6.3 warning set as errors), `cargo test -p cep_lint` (the unit and integration suites), `cep_lint --self-test` over `tools/cep_lint/tests/manifest.json` (item 3 unchanged), and the live DOC-SYNC gate over this chapter and `.cep/cep_lint.json` (item 5 unchanged). Sanitizer coverage is provided by the CI's determinism, budget, and reproducible-build gates.
---

# 51. Research, Generative Optimization, and Autotuning (RCO)

This chapter extends CEP&CC for research codebases, autotuners, superoptimizers, generative compilers, and exploratory algorithmic environments. 

In these domains, code is often generated by machines, explores vast search spaces, or implements novel, unproven mathematical concepts. The standard does not relax for research. Research code is not an excuse for chaos. An autotuner that cannot reproduce its own winner is merely a random number generator. A superoptimizer that relies on Undefined Behavior (UB) without proof is a bug generator.

For RCO, the following are first-class correctness requirements:
1. reproducible search spaces,
2. deterministic and hardware-pinned cost models,
3. formal or mechanically verified equivalence proofs,
4. explicit teardown or promotion plans for experimental code,
5. artifact evaluation and reproducible environments.

Where this chapter is stricter than the general CEP&CC rules, this chapter wins. Where this chapter is silent, the rest of CEP&CC (and Chapter 38: HPC) applies.

---

## 51.1 RCO Prime Law

The RCO prime law is:
> No optimality claim is valid without mechanical proof or reproducible evidence.
> No search space is valid without explicit boundaries and deterministic termination.
> No research code is allowed to rot; it must be promoted, refactored, or exterminated.
> No generated code is exempt from CEP&CC; the generator is responsible for the output's compliance.

Violations of the RCO prime law are Severity 0 unless proven otherwise by an explicit, reviewed, temporary waiver.

---

## 51.2 RCO Conformance Classes

RCO defines three component classes.

### 51.2.1 RCO-0: Generative and Optimization Engine Core
RCO-0 is the strictest class for the *engine* that performs the search, tuning, or superoptimization.
RCO-0 code includes:
- autotuner search loops,
- cost model evaluators,
- superoptimizer peephole engines,
- genetic algorithm fitness functions,
- equivalence checking harnesses,
- IR mutation operators.

RCO-0 components must satisfy all CEP-0 and HPC-0 requirements. The engine itself must be cycle-exact, deterministic, and allocation-free in its hot paths.

### 51.2.2 RCO-1: Experimental and Research Algorithms
RCO-1 applies to the novel algorithms, experimental IR dialects, and research prototypes being evaluated.
RCO-1 code includes:
- novel loop transformation algorithms,
- experimental memory layout strategies,
- academic prototype implementations,
- paper-reproduction code.

RCO-1 code is exempt from OPT-0 (target-optimal) requirements, but it **must** be deterministic, reproducible, memory-safe, and have an explicit teardown plan.

### 51.2.3 RCO-2: Research Tooling and Harnesses
RCO-2 applies to offline tools used to orchestrate research.
RCO-2 includes:
- search-space visualizers,
- benchmark orchestrators,
- proof-script runners,
- artifact packaging tools.

RCO-2 must follow CEP-2 rules, but its outputs (generated code, proof logs) are fully subject to RCO-0/RCO-1 rules.

---

## 51.3 Research Code Policy: The Teardown Mandate

Research code is inherently temporary. If it is good, it becomes mainline. If it is bad, it must be deleted. "Permanent experimental code" is a Severity 1 defect.

### 51.3.1 The Teardown Mandate
Every RCO-1 module, file, or major component must include a teardown plan in its file header.
Required comment field:
```cpp
// CEP:RCO-TEARDOWN:
```
Allowed values for teardown plans:
- `promote`: Will be merged into mainline HPC/CEP code by date X or ticket Y.
- `delete`: Will be removed after paper Z is published or date X.
- `archive`: Moved to a separate, versioned research repository; deleted from mainline.

Bad:
```cpp
// CEP:RCO-TEARDOWN: keep for future reference
```
Good:
```cpp
// CEP:RCO-TEARDOWN: promote to cep::hot::decoder by 2026-12-01 (Ticket CEP-882).
```

### 51.3.2 Artifact Evaluation and Reproducibility
Research code must be reproducible by a reviewer on a clean machine.
Required:
- locked dependency manifests (`Cargo.lock`, `vcpkg.json`, `requirements.txt` with hashes),
- deterministic build scripts,
- containerization (Dockerfile/Apptainer) if OS-level dependencies exist,
- fixed random seeds for all stochastic algorithms.

If a reviewer cannot build and run the research code using only the provided manifest, the code is **exterminated**.

### 51.3.3 Differential Testing Baseline
Novel research analyses or transformations must not be trusted on their own.
Required:
- a differential testing harness comparing the RCO-1 output against a known-good reference (e.g., an interpreter, a stable compiler version, or a formal model),
- a fuzzing corpus targeting the novel transformation.

If the research code cannot pass its own differential tests, it is not merged.

---

## 51.4 Autotuning and Search-Space Contracts

An autotuner does not "guess." It searches a mathematically defined space using a deterministic cost model. The search process must be as rigorous as the generated code.

### 51.4.1 Search Space Contracts
Every autotuner script or configuration must explicitly declare its search space, its invariants, and its termination conditions.
Required comment fields:
```cpp
// CEP:RCO-SPACE:
// CEP:RCO-INVARIANT:
// CEP:RCO-TERMINATION:
```
Example:
```cpp
// CEP:RCO-SPACE: tile_sizes=[16, 32, 64], vector_widths=[4, 8], unroll_factors=[1, 2, 4].
// CEP:RCO-INVARIANT: Preserves floating-point rounding order; no reassociation.
// CEP:RCO-TERMINATION: 10,000 iterations or 300 seconds wall-clock time.
```

### 51.4.2 Cost Models as Code
Cost models in autotuners are often magic numbers in Python scripts. CEP&CC bans this.
- Cost models must be deterministic, versioned, and executable.
- They must be tested against real hardware micro-benchmarks.
- Hardcoded latency numbers (e.g., `L1_CACHE_MISS = 4`) without a target-specific configuration file and a benchmark proving it are **exterminated**.

Required comment field:
```cpp
// CEP:RCO-MODEL:
```
Example:
```cpp
// CEP:RCO-MODEL: hardware_counters.py (measured via PAPI); target arm64-a78; artifact COST-014.
```

### 51.4.3 Reproducibility of the Search
Autotuners often use random seeds or rely on OS thread scheduling, making their "optimal" code unreproducible.
Required:
- The exact random seed, hardware topology, CPU pinning, and OS state must be recorded in the artifact.
- If the autotuner cannot reproduce its own winning variant on the same hardware within a 2% variance threshold, the variant is **rejected**.

---

## 51.5 Superoptimization and Equivalence Proofs

Superoptimizers exhaustively search for the shortest or fastest instruction sequence. Because they explore semantic equivalences, they are a massive miscompilation risk.

### 51.5.1 Mandatory SMT-Backed Equivalence Proofs
A superoptimizer cannot just claim "Sequence B is faster than Sequence A." It must *prove* they are observably equivalent.
Required:
- Every transformation generated by a superoptimizer must be accompanied by an SMT solver script (Z3, CVC5) or an Alive2 proof showing that for all valid inputs, A and B yield the same state.
- The CI pipeline must run the SMT solver on every new peephole pattern. If the solver times out or finds a counterexample, the pattern is **exterminated**.

Required comment field:
```cpp
// CEP:RCO-PROOF:
```
Example:
```cpp
// CEP:RCO-PROOF: smt_proof_004.z3 proves equivalence for all u32 inputs; Alive2 hash 8f3a2c.
```

### 51.5.2 Explicit UB Exploitation Contracts
Superoptimizers love to exploit Undefined Behavior (UB) to find shorter sequences. CEP&CC restricts UB. For superoptimizers, UB exploitation must be explicit and bounded.
- If a superoptimized sequence relies on UB, it must be gated by a formal proof that the input space *cannot* trigger the UB.
- Alternatively, it must be marked with a strict compiler flag and isolated.

Example:
```cpp
// CEP:RCO-UB-EXPLOIT: Assumes no signed overflow (WRAP=0).
// CEP:RCO-UB-PROOF: smt_proof_005.z3 proves caller bounds input to INT32_MAX-10.
```

### 51.5.3 The "No Silent Deoptimization" Rule
If a superoptimizer generates a sequence that is optimal for the *average* case but pessimal for the *worst* case (e.g., branchless code that causes severe cache thrashing or register spilling), it must document the worst-case cost. 
OPT-0 requires worst-case bounds. A superoptimized pattern that violates the worst-case budget of the surrounding CEP-0 code is **exterminated**.

---

## 51.6 Formal Methods and IR Semantics

Modern research compilers use multi-level IRs (like MLIR). When researching novel dialects or transformations, the semantics must be formal.

### 51.6.1 Formal IR Semantics
Every experimental IR opcode must have a formal mathematical definition.
- The definition must be written in a proof assistant (e.g., Lean, Coq, K Framework, or Alive2).
- You cannot write a backend lowering pass unless the source and target IR semantics are formally proven equivalent.

Required comment field:
```cpp
// CEP:RCO-IR-SEMANTICS:
// CEP:RCO-IR-PROOF:
```

### 51.6.2 Dialect Interoperability
When researching new dialects, IR nodes crossing dialect boundaries must have explicit, versioned, `repr(C)`-equivalent layouts. Silent semantic changes during dialect lowering are Severity 0 defects.

---

## 51.7 RCO Comment Standard

In addition to the standard CEP fields, RCO code must include the following fields where relevant.

### 51.7.1 Required RCO Fields
```cpp
// CEP:RCO-CLASS:
// CEP:RCO-TEARDOWN:
// CEP:RCO-SPACE:
// CEP:RCO-INVARIANT:
// CEP:RCO-TERMINATION:
// CEP:RCO-MODEL:
// CEP:RCO-PROOF:
// CEP:RCO-IR-SEMANTICS:
// CEP:RCO-UB-EXPLOIT:
```

### 51.7.2 RCO Comment Example: Autotuner Cost Model
```cpp
// CEP:FILE: tools/autotuner/cost_model.cpp
// CEP:WHAT: Hardware-aware cost model for ARM64 A78 vector operations.
// CEP:WHY: Guides the autotuner search without requiring exhaustive hardware runs.
// CEP:CLASS: RCO-0
// CEP:STATUS: complete
// CEP:FAILURE: Returns CostError::unsupported if instruction is not in the target manual.
// CEP:ASSUMES: Target frequency is fixed at 2.8GHz; thermal throttling is disabled.
// CEP:COST: 400 ns per evaluation; no allocation.
// CEP:EVIDENCE: bench COST-014, micro-benchmark suite v2.
// CEP:RCO-CLASS: RCO-0
// CEP:RCO-MODEL: hardware_counters.py (measured via PAPI); target arm64-a78; artifact COST-014.
```

### 51.7.3 RCO Comment Example: Superoptimized Peephole
```cpp
// CEP:WHAT: Replaces (x << 2) + x with (x * 5) using LEA.
// CEP:WHY: Reduces instruction count from 2 to 1 on x86_64.
// CEP:STATUS: complete
// CEP:FAILURE: none; pattern only matches valid SSA.
// CEP:ASSUMES: x is a 64-bit integer; no overflow flags are read by subsequent code.
// CEP:COST: saves 1 cycle, 1 uop.
// CEP:EVIDENCE: Alive2 proof hash 99a1b2, bench HPC-404.
// CEP:RCO-CLASS: RCO-0
// CEP:RCO-PROOF: smt_proof_lea_01.z3; Alive2 hash 99a1b2.
// CEP:RCO-UB-EXPLOIT: none; transformation is valid for all wrapping semantics.
```

---

## 51.8 RCO Review Checklist and Extermination

### 51.8.1 RCO Review Checklist

**Research Code**
- [ ] Teardown plan (`CEP:RCO-TEARDOWN`) is present and valid.
- [ ] Dependencies are locked and reproducible.
- [ ] Differential testing harness exists.
- [ ] Fuzzing corpus exists for novel transformations.
- [ ] No "permanent experimental" branches.

**Autotuning**
- [ ] Search space is explicitly declared (`CEP:RCO-SPACE`).
- [ ] Invariants are declared (`CEP:RCO-INVARIANT`).
- [ ] Cost model is code, not magic numbers (`CEP:RCO-MODEL`).
- [ ] Search is reproducible (fixed seeds, pinned hardware).
- [ ] Winning variant is reproducible within 2% variance.

**Superoptimization**
- [ ] Equivalence proof is present (`CEP:RCO-PROOF`).
- [ ] SMT/Alive2 solver passes in CI.
- [ ] UB exploitation is explicitly proven safe (`CEP:RCO-UB-EXPLOIT`).
- [ ] Worst-case cost does not violate surrounding CEP-0 budgets.

**Formal IR**
- [ ] IR semantics are formalized (`CEP:RCO-IR-SEMANTICS`).
- [ ] Cross-dialect lowering is proven equivalent.

### 51.8.2 RCO Extermination Examples

**Example 1: Magic Number Cost Model in Autotuner**
Violation:
```python
# tools/autotuner/model.py
L1_MISS_PENALTY = 14
```
Response:
```text
EXTERMINATE
Reason: Hardcoded cost model constant without hardware evidence.
Rule: CEP&CC 51.4.2
Action: Replace with target-specific configuration file backed by micro-benchmarks.
```

**Example 2: Superoptimizer Pattern Without Proof**
Violation:
```cpp
// Replaces a/b with a * (1/b) for faster execution.
```
No SMT proof attached.
Response:
```text
EXTERMINATE
Reason: Floating-point transformation without equivalence proof.
Rule: CEP&CC 51.5.1
Action: Provide Alive2/Z3 proof or remove pattern.
```

**Example 3: Research Code Without Teardown**
Violation:
```cpp
// CEP:FILE: experimental/new_allocator.cpp
// CEP:WHAT: Experimental slab allocator.
// (No CEP:RCO-TEARDOWN field)
```
Response:
```text
FAIL
Reason: Research code lacks teardown mandate.
Rule: CEP&CC 51.3.1
Action: Add CEP:RCO-TEARDOWN with promotion or deletion date.
```

**Example 4: Unreproducible Autotuner Search**
Violation:
Autotuner uses `std::random_device` to seed its genetic algorithm, and the winning generated code cannot be regenerated.
Response:
```text
EXTERMINATE
Reason: Search process is nondeterministic; winning artifact is unreproducible.
Rule: CEP&CC 51.4.3
Action: Pin random seed and record hardware topology in the artifact manifest.
```

**Example 5: Silent UB Exploitation in Peephole Optimizer**
Violation:
```cpp
// Assumes pointer is aligned to 16 bytes to use aligned SIMD load.
// (No proof that caller guarantees alignment)
```
Response:
```text
EXTERMINATE
Reason: Silent UB exploitation without input-domain proof.
Rule: CEP&CC 51.5.2
Action: Add SMT proof of caller alignment or insert runtime alignment check.
```

---

## 51.9 Final RCO Clause

Research and optimization are the engines of progress, but they are also the primary sources of silent miscompilation, unreproducible science, and performance regressions. 

If an autotuner cannot prove its search is bounded, it is exterminated.
If a superoptimizer cannot prove its transformations are equivalent, it is exterminated.
If a research prototype cannot be built on a clean machine, it is exterminated.
If experimental code refuses to state when it will be deleted or promoted, it is exterminated.
---

# 52. Extreme Codegen and Compiler Optimization (The Pall Protocol)

This chapter extends CEP&CC for the internal architecture of the compiler and the extreme optimization of the generated machine code. 

Modern compilers are bloated. They generate code that is "correct" but structurally pessimal. They rely on generic abstractions, pointer-heavy intermediate representations, and naive instruction selection. This is unacceptable.

A compiler does not merely translate source code; it **weaponizes the silicon**. The optimizer’s job is to destroy the lies of the source-level abstractions and leave only the bare metal, the math, and the execution ports.

Where this chapter is stricter than Chapter 38 (HPC), this chapter wins.

---

## 52.1 The Prime Directive: The Hardware Manual is a Lie

The ISA manual tells you what instructions exist. It does not tell you how the silicon executes them. 
> You do not optimize for the ISA. You optimize for the microarchitecture, the execution ports, the uop cache, and the memory hierarchy.

### 52.1.1 The Micro-Ops (Uop) Reality
An x86 instruction is not an instruction; it is a macro that decodes into one or more micro-ops (uops). An ARM instruction is not free; it occupies a slot in the dispatch queue.
- Every optimization pass must reason in terms of **uops**, **execution ports**, and **latency/throughput**, not just instruction count.
- Instruction count is a vanity metric. Uop count and dependency chain length are the truth.

### 52.1.2 The Measurement Mandate
If you did not measure it with Performance Monitoring Counters (PMCs), you did not optimize it. You guessed.
- Every peephole optimization, loop transformation, and register allocation heuristic must be validated by reading hardware PMCs (e.g., `perf stat`, `uops.info`, IACA).
- **Extermination:** Adding an optimization pass that claims to be "faster" without a microbenchmark proving a reduction in actual cycles or uops is **exterminated**.

---

## 52.2 IR Architecture: The Zero-Pointer-Chase Mandate

The compiler’s own Intermediate Representation (IR) is the bottleneck of compilation speed and the foundation of optimization quality. Pointer-heavy, object-oriented IRs (like trees of `std::unique_ptr<Node>`) are a fatal design flaw.

### 52.2.1 Flat, Arena-Allocated IR
The IR must be flat, contiguous, and cache-friendly.
- **Banned:** Tree-based IRs where traversing a basic block requires following pointers to scattered heap allocations.
- **Required:** Array-based or linked-list IRs allocated in contiguous arenas. Instructions in a basic block must be physically contiguous in memory.
- **Why:** The CPU prefetcher cannot predict pointer chases. A pointer-heavy IR guarantees L1/L2 cache misses during every optimization pass.

### 52.2.2 String Interning and Hashing
Identifiers, type names, and metadata must be interned.
- **Banned:** Allocating `std::string` or `std::vector<char>` for IR metadata.
- **Required:** A global, lock-free (or thread-local) string interning table. All names are reduced to `uint32_t` or `uint64_t` handles.
- **Extermination:** Using `std::unordered_map<std::string, Node*>` in the hot path of the compiler is **exterminated**. Use integer handles and flat hash maps (e.g., `ankerl::unordered_dense` or a custom open-addressing map).

---

## 52.3 Instruction Selection: Port-Level Mastery

Instruction selection is not about picking the shortest mnemonic. It is about feeding the CPU's execution ports without causing stalls.

### 52.3.1 Execution Port Awareness
Modern CPUs have multiple execution ports (e.g., x86 has ports for ALU, AGU, loads, stores, vector). 
- The instruction selector must know which port an instruction uses.
- If a loop generates three instructions that all compete for Port 5, the loop will stall, regardless of how "short" the code is.
- **Required:** The cost model must include a **port-pressure penalty**.

### 52.3.2 Latency vs. Throughput and ILP
- **Latency** is the time from input to output for a single instruction.
- **Throughput** is how many of that instruction the CPU can start per cycle.
- The optimizer must break dependency chains to maximize Instruction-Level Parallelism (ILP).
- **Example:** Instead of `a = b + c; d = a + e;` (latency bound), rewrite to `t1 = b + c; t2 = d + e; a = t1 + t2;` if semantics allow, to hide latency.

### 52.3.3 The "No False Sharing" of Registers
Do not reuse a register for unrelated values if it creates a false dependency.
- **Extermination:** Generating an instruction that writes to a register that is still being read by a subsequent independent instruction, creating a false dependency chain, is **exterminated** unless register pressure demands it.

---

## 52.4 Register Allocation: The Zero-Spill Mandate

Registers are the only memory that matters. Spilling to the stack is a failure of the allocator.

### 52.4.1 Advanced Allocation Algorithms
Linear-scan register allocation is for amateurs and JITs with sub-millisecond latency constraints. For a high-performance compiler, it is unacceptable.
- **Required:** Graph coloring, or advanced SSA-based register allocation (e.g., linear scan with split intervals, or optimal coloring for critical loops).
- **Coalescing:** Copy elimination is mandatory. If `a = b`, they must share the same physical register.

### 52.4.2 Rematerialization over Spilling
If a value is cheap to recompute (e.g., a constant, an address calculation, a simple cast), **do not spill it**. Recompute it.
- Memory is slow. ALU is fast.
- **Extermination:** Spilling a value to the stack that can be rematerialized in 1 or 2 ALU instructions is **exterminated**.

### 52.4.3 Hinting and Pinning
For hot loops, the register allocator must respect hardware hints (e.g., x86 `r13` as a base pointer, or ARM `x19-x28` as callee-saved).
- Callee-saved registers should be reserved for loop-carried dependencies to avoid saving/restoring overhead in the prologue/epilogue.

---

## 52.5 The War on Abstraction in Generated Code

The generated code must not contain the "bloat" of the source language. The optimizer must ruthlessly destroy abstractions.

### 52.5.1 Devirtualization and Speculative Inlining
Virtual dispatch and indirect calls in hot paths are a failure of the optimizer.
- **Required:** Class Hierarchy Analysis (CHA), devirtualization via profile-guided optimization (PGO), and speculative inlining with deoptimization fallbacks.
- **Extermination:** Emitting an indirect call (`call [rax]`) in CEP-0 generated code when the target can be statically proven or profile-guided is **exterminated**.

### 52.5.2 Escape Analysis and Scalar Replacement
Objects allocated on the heap that do not escape the function must be destroyed.
- **Required:** The optimizer must perform escape analysis and scalar replacement of aggregates (SROA). A `struct Point { int x, y; }` allocated locally must be reduced to two registers.
- **Extermination:** Emitting a heap allocation or a stack spill for an object whose fields can be kept in registers is **exterminated**.

### 52.5.3 Loop Invariant Code Motion (LICM) and Unrolling
- **LICM:** Must be aggressive. If it doesn't change semantics, it moves out of the loop.
- **Unrolling:** Must be driven by the cost model, not a magic number. Unroll only if it breaks dependency chains or allows vectorization.
- **Extermination:** Unrolling a loop by a factor of 4 without proving that the register pressure remains within the physical register file limits is **exterminated**.

---

## 52.6 Vectorization: The SIMD Mandate

Scalar code in a hot loop is a defect if the data is contiguous and the operations are uniform.

### 52.6.1 Auto-Vectorization Requirements
The vectorizer must prove:
1. No loop-carried dependencies.
2. Alignment (or generate masked prologue/epilogue).
3. Trip count is sufficient to amortize setup cost.

### 52.6.2 Intrinsics and SLP (Superword Level Parallelism)
If auto-vectorization fails, the compiler must fall back to SLP (packing independent scalar instructions into vectors) or expose intrinsics.
- **Extermination:** Generating a scalar loop for an array addition when the target supports SIMD and the data is aligned is **exterminated**.

---

## 52.7 The Compiler's Own Performance (Bootstrapping the Beast)

The compiler itself must be cycle-exact. A slow compiler is a tax on the developer.

### 52.7.1 Allocation-Free Hot Paths
The lexer, parser, and IR construction phases must not allocate memory per-token or per-node from the global heap.
- **Required:** Arena allocators. Bump pointers. 
- **Extermination:** Calling `malloc` or `new` inside the lexer or parser hot loop is **exterminated**.

### 52.7.2 Branchless Parsing and Lexing
The lexer should use table-driven, branchless techniques (e.g., perfect hashing for keywords, SIMD-accelerated string scanning) where possible.
- **Extermination:** Using a `switch` statement with 50 cases for ASCII character classification in the lexer is **exterminated**. Use a 256-byte lookup table.

---

## 52.8 Extreme Optimization Comment Standard

When documenting an extreme optimization, the standard CEP comments are not enough. You must document the silicon reality.

### 52.8.1 Required Codegen Fields
```cpp
// CEP:CODEGEN-UOPS: 
// CEP:CODEGEN-PORTS: 
// CEP:CODEGEN-LATENCY: 
// CEP:CODEGEN-THROUGHPUT: 
// CEP:CODEGEN-SPILLS: 
// CEP:CODEGEN-VECTOR: 
```

### 52.8.2 Codegen Comment Example
```cpp
// CEP:WHAT: Inner loop of matrix multiplication (A * B = C).
// CEP:WHY: Fused multiply-add (FMA) and register blocking to maximize ILP.
// CEP:STATUS: complete
// CEP:CODEGEN-UOPS: 4 loads, 2 FMAs, 1 store per iteration (unrolled 2x).
// CEP:CODEGEN-PORTS: Loads on Port 2/3, FMAs on Port 0/1. Perfect port balance.
// CEP:CODEGEN-LATENCY: Hidden by 2-way unrolling; FMA latency is 4 cycles, throughput is 2/cycle.
// CEP:CODEGEN-SPILLS: 0. All 6 accumulators fit in physical registers.
// CEP:CODEGEN-VECTOR: AVX2 256-bit; processes 8 floats per FMA.
// CEP:EVIDENCE: perf stat shows 98% FMA port utilization. Artifact bench-matmul-avx2.
```

---

## 52.9 Extermination Examples (The Pall Protocol)

### Example 1: Pointer-Chasing IR Traversal
**Violation:**
```cpp
for (auto* inst = bb->first; inst != nullptr; inst = inst->next) {
    // ...
}
```
Where `inst` is a heap-allocated object.
**Response:**
```text
EXTERMINATE
Reason: Pointer-chasing IR traversal guarantees L1 cache misses.
Rule: CEP&CC 52.2.1
Action: Refactor IR to use contiguous arena allocation and array indices.
```

### Example 2: Naive Register Spilling
**Violation:**
The register allocator spills a loop counter to the stack because it ran out of virtual registers, instead of rematerializing it.
**Response:**
```text
EXTERMINATE
Reason: Memory spill for a cheap-to-compute value. ALU is faster than L1 cache.
Rule: CEP&CC 52.4.2
Action: Implement rematerialization for loop induction variables.
```

### Example 3: Port Contention in Instruction Selection
**Violation:**
The instruction selector emits three `imul` instructions in a row. On x86, `imul` can only execute on Port 1.
**Response:**
```text
EXTERMINATE
Reason: Severe execution port contention. The CPU will stall waiting for Port 1.
Rule: CEP&CC 52.3.1
Action: Rewrite to use `lea` (Port 0/1/5) or shift/add sequences to distribute load across ports.
```

### Example 4: Unmeasured Peephole Optimization
**Violation:**
```cpp
// Replaces (x << 1) with (x + x) because it's "faster".
```
No benchmark attached.
**Response:**
```text
EXTERMINATE
Reason: Optimization based on assumption, not measurement. On modern x86, both are 1 uop on Port 0/1/5. This change is useless and bloats the pass.
Rule: CEP&CC 52.1.2
Action: Delete the pass or provide a microbenchmark proving a cycle reduction on the target microarchitecture.
```

---

## 52.10 Final Pall Clause

> The silicon does not care about your source code. 
> The silicon does not care about your clean abstractions. 
> The silicon only cares about the uops you feed it, the cache lines you touch, and the execution ports you saturate.

If your compiler generates code that leaves execution ports idle, you have failed.
If your compiler's IR requires pointer chasing, you have failed.
If your register allocator spills to memory when the ALU is free, you have failed.
If you claim an optimization is "fast" without reading the Performance Monitoring Counters, you are lying.

Optimize for the metal. Measure everything. Exterminate the bloat.
---

# 53. Toolchain Infrastructure, Memory, and Hardware Saturation (The Infrastructure Protocol)

This chapter extends CEP&CC for the internal execution engine of compilers, linkers, build systems, and static analysis tools. 

Modern toolchains are bloated. They rely on pointer-heavy abstract syntax trees, heap-allocated strings for every token, mutexes for thread coordination, and naive file I/O. They treat the host machine’s memory hierarchy as an afterthought. This is unacceptable.

A compiler is a data-processing engine. Its inputs are bytes; its outputs are bytes. The intermediate representations are just data in memory. If the toolchain spends its time chasing pointers, allocating memory, or waiting on locks, it is failing the developer.

Where this chapter is stricter than the general CEP&CC rules, this chapter wins.

---

## 53.1 The Prime Directive: The Toolchain is a Hot Path

Compilation time is developer time. Memory is physical silicon. 
> The toolchain’s internal data structures must be treated with the same ruthlessness as a game engine’s render loop.
> The compiler does not "manage" memory; it *commands* it.
> The compiler does not "wait" for threads; it *saturates* the execution units.

### 53.1.1 The Measurement Mandate for Toolchains
If you did not measure the compiler’s own IPC (Instructions Per Cycle), cache miss rate, and memory bandwidth utilization, you did not optimize it. You guessed.
- **Extermination:** Adding a compiler pass or build-system feature that claims to be "fast" without hardware performance counters proving it saturates the target host is **exterminated**.

---

## 53.2 Memory Architecture: The Zero-Fragmentation Mandate

Compilers are notorious memory hogs. `std::vector` growth, `std::string` allocations, and pointer-heavy trees guarantee memory fragmentation, TLB misses, and L1/L2 cache thrashing.

### 53.2.1 Monotonic Arenas and Bump Allocators
The compiler must not use the global heap for AST nodes, IR instructions, or symbol table entries.
- **Banned:** `new`, `delete`, `malloc`, `free`, `std::make_unique`, and `std::vector::push_back` (which triggers reallocation) in the lexer, parser, and IR construction hot paths.
- **Required:** Monotonic arena allocators. Memory is allocated in large, contiguous, page-aligned chunks. Individual nodes are bump-allocated. When a compilation phase finishes, the entire arena is freed in $O(1)$ time by resetting the bump pointer.
- **Why:** Bump allocation is a single pointer addition. It is literally one instruction. It guarantees zero fragmentation and perfect spatial locality.

### 53.2.2 String Interning and the "No std::string" Rule
Every identifier, type name, and file path must be interned.
- **Banned:** `std::string`, `std::string_view` (as owning types), and `char*` allocations for IR metadata.
- **Required:** A global, lock-free (or thread-local) string interning table. All strings are deduplicated. The compiler only ever passes around `uint32_t` or `uint64_t` string IDs.
- **Why:** Comparing two `uint32_t` IDs is one cycle. Comparing two strings is a cache miss and a branch. 

### 53.2.3 Flat, Contiguous IR and AST
Pointer-chasing is a disease. Trees of `std::unique_ptr<Node>` guarantee that traversing a basic block results in an L1 cache miss for every single node.
- **Required:** IR and AST nodes must be stored in contiguous `std::vector`-like flat arrays (allocated via the arena). Child nodes are referenced by integer indices, not pointers.
- **Why:** The CPU prefetcher can predict sequential array access. It cannot predict pointer chases. Flat arrays turn $O(N)$ cache misses into $O(1)$ cache misses.

---

## 53.3 Startup and Cold-Path Optimization

Cold start latency is the first thing a developer experiences. If the compiler takes 2 seconds just to initialize its internal tables before reading a single byte of source code, it is defective.

### 53.3.1 Zero-Copy Parsing and Memory-Mapped I/O
Reading a 500 MB source file into a `std::vector<char>` is a catastrophic waste of memory and time.
- **Banned:** `std::ifstream`, `fread`, `std::vector<char>` for file ingestion.
- **Required:** Memory-mapped files (`mmap` / `CreateFileMapping`). The compiler parses directly from the page cache. Zero copies. Zero allocations.
- **Why:** The OS already cached the file. By mapping it, you let the compiler parse directly from physical RAM without a single `memcpy`.

### 53.3.2 `constinit` and the Ban on Dynamic Initialization
- **Banned:** Global or static variables with non-trivial constructors (e.g., `std::map`, `std::vector`, or any class with a constructor that allocates).
- **Required:** All static lookup tables, opcode maps, and keyword dictionaries must be `constexpr` or `constinit`. They must be placed in the `.rodata` section by the compiler.
- **Why:** Dynamic initialization requires the C++ runtime to execute constructors before `main()`. This causes page faults, cache pollution, and startup latency. `constinit` guarantees the data is baked into the binary.

### 53.3.3 SIMD-Accelerated Lexing
The lexer is the bottleneck of parsing. A byte-by-byte `switch` statement is unacceptable.
- **Required:** The lexer must use SIMD instructions (e.g., AVX2, NEON) to scan for whitespace, identifiers, and string boundaries. 
- **Why:** Scanning 32 bytes per cycle with SIMD is 32x faster than scanning 1 byte per cycle with scalar code.

---

## 53.4 Incremental Compilation and Caching (The CAS Protocol)

Caching is not "save the object file to disk and check the timestamp." Timestamps are a lie. Caching must be mathematically proven via Content-Addressable Storage (CAS).

### 53.4.1 Content-Addressable Storage (CAS)
Every artifact in the build system must be identified by a cryptographic hash of its *content*, not its file path or timestamp.
- **Required:** The build system must hash the source code, the compiler flags, the environment variables, and the toolchain version. The resulting hash is the cache key.
- **Why:** If you change a single byte in a header, the hash changes. If you change a compiler flag, the hash changes. Timestamps fail when files are copied or checked out from version control. Content hashes never lie.

### 53.4.2 Fine-Grained Dependency Tracking
File-level dependency tracking is too coarse. If a header has 50 classes, and you change one, you should not recompile the 49 translation units that only use the other 49 classes.
- **Required:** The compiler must emit a fine-grained dependency graph at the symbol or AST-node level. The build system must track exactly which symbols are read and which are written.
- **Why:** Recompiling untouched code is a tax on the developer. The build system must do the absolute minimum amount of work required to reach the correct state.

### 53.4.3 Persistent, Cross-Build IR Caches
If the compiler parses a 10,000-line header, it should never parse it again unless the header changes.
- **Required:** The compiler must serialize the parsed AST/IR into a persistent, memory-mapped cache file. On subsequent builds, the compiler maps this file and instantly materializes the AST in memory, bypassing the lexer and parser entirely.
- **Extermination:** A compiler that re-parses unchanged headers is **exterminated**.

---

## 53.5 Hardware Saturation and Multi-Threading (The Lock-Free Mandate)

Compilers historically fail at multi-threading because they rely on mutexes. Mutexes cause context switches, cache-line bouncing, and priority inversion. 

### 53.5.1 The Ban on Mutexes in Hot Paths
- **Banned:** `std::mutex`, `std::shared_mutex`, `std::lock_guard`, and critical sections in the lexer, parser, IR construction, and optimization passes.
- **Required:** Thread-local arenas, lock-free queues, and work-stealing schedulers. 
- **Why:** A mutex is a confession of failure. It means you could not design a data structure that allows concurrent access without serialization.

### 53.5.2 Thread-Local Arenas and Zero-Contention Allocation
If Thread A and Thread B both need to allocate an IR node, they must not fight over a global allocator.
- **Required:** Every worker thread must have its own monotonic arena. Allocation is a local pointer bump. When the thread finishes its work, its arena is merged or discarded.
- **Why:** Cross-thread allocation requires atomic operations and cache-line synchronization. Thread-local allocation is literally one instruction and zero synchronization.

### 53.5.3 Work-Stealing Schedulers
A static partitioning of work (e.g., "Thread 1 takes files 1-10, Thread 2 takes files 11-20") guarantees that one thread will finish early and sit idle.
- **Required:** The build system and compiler passes must use a work-stealing scheduler. Idle threads steal tasks from the queues of busy threads.
- **Why:** It guarantees that all CPU cores remain saturated until the very last microsecond of the build.

### 53.5.4 Cache-Line Padding and False Sharing
If Thread A writes to `counter_A` and Thread B writes to `counter_B`, and both variables sit on the same 64-byte cache line, the CPU cores will violently invalidate each other's caches (false sharing).
- **Required:** Any mutable state accessed by multiple threads must be padded to the target cache-line size (`alignas(64)` or `alignas(128)`).
- **Extermination:** Profiling a multi-threaded compiler pass and finding cache-line bouncing (measured via `perf c2c`) without padding is a **Severity 0 defect**.

### 53.5.5 NUMA-Aware Memory Allocation
On multi-socket systems, accessing memory attached to the other CPU socket is twice as slow.
- **Required:** The toolchain must allocate memory on the NUMA node local to the thread that will process it. First-touch allocation policies must be enforced.
- **Why:** Cross-NUMA memory access destroys memory bandwidth and latency.

---

## 53.6 The "Saturate the Silicon" Measurement Mandate

You cannot optimize what you do not measure. The toolchain must be measured using hardware performance counters.

### 53.6.1 Required Toolchain Metrics
Every major compiler pass and build-system phase must document:
- **Wall-clock time:** Total elapsed time.
- **CPU utilization:** Must be >95% on the target host. If a 64-core machine is at 40% CPU, the toolchain is defective.
- **Peak RSS (Resident Set Size):** Maximum physical memory used.
- **Memory Bandwidth:** GB/s consumed.
- **L1/L2 Cache Miss Rate:** Must be minimized.
- **IPC (Instructions Per Cycle):** Must be measured to ensure the CPU is not stalled.

### 53.6.2 The "No Idle Cores" Rule
If the build system leaves CPU cores idle while there is work in the dependency graph, it is a bug.
- **Required:** The scheduler must continuously monitor core utilization and aggressively spawn or steal work to maintain 100% saturation.
- **Extermination:** A build system that takes 10 minutes on a 64-core machine when a perfect scheduler could do it in 2 minutes is **exterminated**.

---

## 53.7 Toolchain Comment Standard

When documenting a toolchain component, you must document its resource consumption and threading model.

### 53.7.1 Required Infrastructure Fields
```cpp
// CEP:INFRA-MEM: 
// CEP:INFRA-ALLOC: 
// CEP:INFRA-THREAD: 
// CEP:INFRA-CACHE: 
// CEP:INFRA-SATURATION: 
```

### 53.7.2 Infrastructure Comment Example
```cpp
// CEP:WHAT: Parallel AST parser for C++26 translation units.
// CEP:WHY: Parses source files into IR using all available hardware threads.
// CEP:STATUS: complete
// CEP:FAILURE: Returns ParseError on syntax failure. No allocation. No throw.
// CEP:ASSUMES: Input is memory-mapped; thread pool is initialized.
// CEP:COST: 1.2 GB/s memory bandwidth, 98% CPU saturation on 32-core host.
// CEP:EVIDENCE: perf stat artifact infra-bench-04.
// CEP:INFRA-MEM: Peak RSS 4.2 GB. Zero fragmentation.
// CEP:INFRA-ALLOC: Thread-local monotonic arenas. Bump allocation. No global heap.
// CEP:INFRA-THREAD: Work-stealing scheduler. Lock-free task queue. No mutexes.
// CEP:INFRA-CACHE: AST nodes are flat arrays. String IDs are interned. Zero pointer chasing.
// CEP:INFRA-SATURATION: 98% CPU utilization. False sharing eliminated via 64-byte padding on task queues.
```

---

## 53.8 Extermination Examples (The Infrastructure Protocol)

### Example 1: `std::string` Allocation in the Lexer
**Violation:**
```cpp
struct Token {
    std::string text;
    // ...
};
```
**Response:**
```text
EXTERMINATE
Reason: Heap allocation for every token guarantees memory fragmentation and cache misses.
Rule: CEP&CC 53.2.2
Action: Intern the string. Store a uint32_t string ID in the Token struct.
```

### Example 2: Mutex in the IR Builder
**Violation:**
```cpp
class IRBuilder {
    std::mutex m_mutex;
    void add_instruction(Instruction* inst) {
        std::lock_guard lock(m_mutex);
        m_instructions.push_back(inst);
    }
};
```
**Response:**
```text
EXTERMINATE
Reason: Mutex in a hot compiler path causes context switching and cache-line bouncing.
Rule: CEP&CC 53.5.1
Action: Use thread-local IR builders. Merge the thread-local instruction arrays after parsing.
```

### Example 3: Timestamp-Based Caching
**Violation:**
```python
if os.path.getmtime(source_file) > os.path.getmtime(object_file):
    recompile()
```
**Response:**
```text
EXTERMINATE
Reason: Timestamps are non-deterministic and fail on network drives, git checkouts, and copied files.
Rule: CEP&CC 53.4.1
Action: Implement Content-Addressable Storage (CAS) using SHA-256 hashes of file contents and compiler flags.
```

### Example 4: Pointer-Chasing AST
**Violation:**
```cpp
struct ASTNode {
    std::unique_ptr<ASTNode> left;
    std::unique_ptr<ASTNode> right;
};
```
**Response:**
```text
EXTERMINATE
Reason: Pointer-chasing AST guarantees an L1 cache miss for every node traversal.
Rule: CEP&CC 53.2.3
Action: Store AST nodes in a flat std::vector<ASTNode> arena. Use uint32_t indices for children.
```

### Example 5: False Sharing in Thread Counters
**Violation:**
```cpp
struct ThreadStats {
    uint64_t nodes_processed;
    uint64_t errors_found;
};
ThreadStats stats[MAX_THREADS];
```
**Response:**
```text
EXTERMINATE
Reason: False sharing. Adjacent counters share a cache line, causing violent cache invalidation across cores.
Rule: CEP&CC 53.5.4
Action: Pad the struct to 64 bytes: `alignas(64) struct ThreadStats { ... };`.
```

---

## 53.9 Final Infrastructure Clause

> The toolchain is the multiplier of human productivity. 
> A slow toolchain is a tax on every developer, every day, every hour.
> A memory-bloated toolchain forces the OS to page, thrash, and swap.
> A poorly-threaded toolchain leaves millions of dollars of silicon idle.

If your compiler allocates a string for every token, you have failed.
If your build system relies on file timestamps, you have failed.
If your multi-threaded passes use mutexes, you have failed.
If your 64-core build server is only using 40% of its CPU, you have failed.
---

# 54. Formal Verification and Theorem Proving (FV)
This chapter extends CEP&CC for codebases that use interactive theorem provers (Lean 4, Isabelle/HOL, Coq, HOL4, HOL Light) or automated SMT solvers (Z3, CVC5) to verify code, models, or compiler transformations.

Formal verification is not a decoration. It is not a "mathematical comment." It is a machine-checked proof that a system satisfies its specification. If a proof script contains `sorry`, `Admitted`, or unproven axioms, it is not a proof; it is a placeholder. If a formal model simplifies away the hard parts of the code (memory aliasing, integer overflow, concurrency) without a refinement proof, it is not a model of the code; it is a model of a toy problem.

For FV, the following are first-class correctness requirements:
1. machine-checked, complete proofs (zero `sorry`/`Admitted`),
2. exact model fidelity (no unproven simplifications),
3. verified extraction or verified refinement (the model and the code must match),
4. reproducible proof scripts,
5. explicit handling of solver timeouts and axioms.

---

## 54.1 FV Prime Law
The FV prime law is:
> A proof with `sorry`, `Admitted`, or unproven axioms is not a proof. It is a lie.
> A model that simplifies away operational reality without a refinement proof is not a model. It is a fiction.
> The formal model and the executable code must be mathematically linked. You cannot verify a Lean model and then hand-write a C++ implementation and claim it is verified.
> Automated solver scripts must be deterministic, bounded, and reproducible.

Violations of the FV prime law are Severity 0.

---

## 54.2 FV Conformance Classes
FV defines three component classes.

### 54.2.1 FV-0: Machine-Checked Critical Proofs
FV-0 applies to properties that are mathematically proven and machine-checked.
FV-0 includes:
- security-critical cryptographic implementations,
- safety-critical control algorithms,
- compiler transformation equivalence proofs,
- memory-safety proofs for unsafe FFI boundaries,
- verified extraction from Lean/Coq to C++/Rust.

FV-0 requirements:
- Zero `sorry` (Lean), `Admitted` (Coq/Isabelle), or `assume` (HOL).
- Zero unproven axioms unless explicitly declared as target-hardware axioms (e.g., `axiom hardware_memory_model : ...`) and justified.
- The proof script must compile and pass in CI on every commit.
- The model must exactly match the operational semantics of the code.

### 54.2.2 FV-1: Verified Models and Partial Proofs
FV-1 applies to models that are verified but may rely on unverified glue code, or proofs that cover only a subset of the state space.
FV-1 includes:
- abstract state machine models,
- protocol verification (e.g., distributed consensus),
- bounded model checking results.

FV-1 requirements:
- The core model must be `sorry`-free.
- Any gaps between the model and the code must be explicitly documented as `CEP:FV-REFINEMENT` gaps and bridged by runtime checks or manual review.

### 54.2.3 FV-2: Proof Tooling and Tactics
FV-2 applies to custom tactics, decision procedures, and proof orchestration scripts.
FV-2 must be deterministic and must not introduce unsoundness into the prover kernel.

---

## 54.3 The "No Sorry" and "No Admitted" Mandate
Interactive theorem provers allow you to skip proof steps. CEP&CC bans this in FV-0.

### 54.3.1 Lean 4 Policy
- **Banned:** `sorry`, `panic!`, `unsafe` (unless isolated and proven), `axiom` (unless representing a hardware/OS axiom).
- **Required:** Every theorem must be proven. If a proof is too hard, the theorem must be weakened, or the component must be downgraded to FV-1.
- **Extermination:** A Lean file containing `sorry` in an FV-0 module is **exterminated**.

### 54.3.2 Isabelle/HOL and Coq Policy
- **Banned:** `Admitted` (Coq), `sorry` (Isabelle), `skip` (HOL4).
- **Required:** All proofs must be completed with `Qed`, `done`, or equivalent.
- **Extermination:** An Isabelle theory containing `Admitted` in an FV-0 module is **exterminated**.

### 54.3.3 The Axiom Exception
Axioms are only allowed if they represent physical or hardware reality that cannot be proven in software.
Example of allowed axiom:
```lean
-- Axiom: The hardware memory model is sequentially consistent for this region.
axiom hw_seq_cst (addr : UInt64) : ...
```
Example of banned axiom:
```lean
-- BANNED: Axiom: The array bounds check passes. (This is a software property, not a hardware axiom).
axiom bounds_check_passes : ...
```

---

## 54.4 Model Fidelity and the "No Simplification" Rule
The most common failure in formal verification is verifying a simplified model while deploying a complex implementation.

### 54.4.1 The Fidelity Mandate
The formal model must include all operational details that affect the verified property.
- If you verify memory safety, the model **must** include memory allocation, pointers, and aliasing. You cannot model memory as a mathematical set and claim the C++ code is memory-safe.
- If you verify integer arithmetic, the model **must** include overflow, underflow, and wrapping semantics. You cannot model integers as $\mathbb{Z}$ (unbounded mathematical integers) and claim the `uint32_t` code is correct.
- If you verify concurrency, the model **must** include the memory consistency model (e.g., C++26 memory model, TSO, ARMv8).

### 54.4.2 The Refinement Proof Requirement
If the model *must* simplify a detail for tractability, you must provide a **refinement proof** or a **runtime bridge**.
- **Refinement Proof:** A machine-checked proof that the concrete C++/Rust implementation refines the abstract Lean/Isabelle model.
- **Runtime Bridge:** A verified wrapper in the implementation language that checks the abstract preconditions before calling the concrete code.

Bad:
```lean
-- Model: Unbounded integers.
def add (a b : Int) : Int := a + b
-- C++ Code:
uint32_t add(uint32_t a, uint32_t b) { return a + b; } // OVERFLOW NOT MODELED!
```

Good:
```lean
-- Model: Bounded 32-bit integers with explicit overflow.
def add (a b : UInt32) : Option UInt32 := ...
-- C++ Code:
std::expected<uint32_t, Error> add(uint32_t a, uint32_t b) {
  if (b > UINT32_MAX - a) return std::unexpected(Error::overflow);
  return a + b;
}
```

---

## 54.5 Tool-Specific Policies

### 54.5.1 Lean 4
- **Extraction:** If using `Lean.Compiler.Export` or similar to extract Lean code to C++, the extraction process must be proven correct, or the extracted code must be wrapped in a verified FFI boundary.
- **Dependencies:** All Lean dependencies must be version-pinned. A proof that relies on a mutable `git` dependency is not reproducible.
- **CI Gate:** `lake build` and `lake test` must pass in CI. Proof scripts must not rely on local environment variables.

### 54.5.2 Z3 and SMT Solvers
- **Bounded Verification:** SMT solvers are not theorem provers; they are semi-decision procedures. A timeout is not a proof of falsehood.
- **Required:** Every Z3 script must document its timeout limit. If the solver times out, the property is **unproven**, not false.
- **Quantifiers:** Universal quantifiers (`forall`) in SMT can cause infinite loops in the solver. Use quantifier instantiation patterns (`:pattern`) explicitly.
- **Extermination:** A Z3 script that relies on `:timeout 0` (infinite) or hides a timeout failure is **exterminated**.

### 54.5.3 Isabelle/HOL and HOL4
- **Code Generation:** If using Isabelle's `code_gen` to generate SML, OCaml, or Haskell, the generated code must be reviewed for performance and memory safety. The generator is not magic.
- **L4v/seL4 Style:** If verifying an OS or kernel, the C code must be annotated with `cspec` and `dspec` contracts, and the refinement chain must be unbroken.

---

## 54.6 Code-to-Model Refinement (Bridging the Gap)
You cannot verify a Lean model and then hand-write a C++ implementation. The link must be formal.

### 54.6.1 Verified Extraction
If the code is extracted from the prover (e.g., Lean to C++, Coq to OCaml):
- The extraction mechanism must be trusted or proven.
- The target language's runtime (e.g., C++ `std::vector`, garbage collection in OCaml) must be modeled or bounded.

### 54.6.2 Verified Implementation (Refinement)
If the code is written in C++/Rust and the model is written in Lean/Isabelle:
- The C++/Rust code must be annotated with contracts (e.g., using Frama-C, Verus, or Prusti).
- A refinement proof must show that the C++ state transitions simulate the Lean state transitions.
- **Extermination:** Claiming a C++ function is "verified by Lean" when the Lean file only verifies a mathematical algorithm and the C++ code contains manual memory management is **exterminated**.

---

## 54.7 FV Comment Standard
Formal verification artifacts must include specific comment fields.

### 54.7.1 Required FV Fields
```text
// CEP:FV-CLASS:
// CEP:FV-PROVER:
// CEP:FV-SCRIPT:
// CEP:FV-SORRY-COUNT:
// CEP:FV-REFINEMENT:
// CEP:FV-AXIOMS:
```

### 54.7.2 FV Comment Example: Lean Theorem
```lean
/-
CEP:FILE: src/crypto/aes_verify.lean
CEP:WHAT: Proves that the AES implementation has no secret-dependent branches.
CEP:WHY: Constant-time execution is required for security.
CEP:CLASS: FV-0
CEP:STATUS: complete
CEP:FAILURE: Proof fails if the implementation introduces data-dependent control flow.
CEP:ASSUMES: The hardware executes instructions in constant time (no cache timing modeled).
CEP:FV-CLASS: FV-0
CEP:FV-PROVER: Lean 4
CEP:FV-SCRIPT: src/crypto/aes_verify.lean
CEP:FV-SORRY-COUNT: 0
CEP:FV-REFINEMENT: C++ implementation uses verified lookup tables; refinement proven in aes_refinement.lean.
CEP:FV-AXIOMS: hardware_constant_time (justified by target manual).
-/
```

### 54.7.3 FV Comment Example: Z3 Script
```python
# CEP:FILE: tools/verify_bounds.py
# CEP:WHAT: Bounded verification of array index calculation.
# CEP:WHY: Proves no overflow occurs for inputs < 1024.
# CEP:CLASS: FV-1
# CEP:FV-PROVER: Z3
# CEP:FV-SCRIPT: tools/verify_bounds.py
# CEP:FV-SORRY-COUNT: N/A (SMT)
# CEP:FV-REFINEMENT: Bounded to 1024; unbounded proof requires induction in Lean.
```

---

## 54.8 FV Review Checklist
A formal verification change is compliant only if:
- [ ] Zero `sorry` / `Admitted` in FV-0.
- [ ] Proof scripts compile and pass in CI.
- [ ] No unproven axioms (unless hardware/OS axioms).
- [ ] Model fidelity matches operational reality (no unproven simplifications).
- [ ] Refinement proof or runtime bridge exists between model and code.
- [ ] SMT timeouts are documented and bounded.
- [ ] Dependencies are version-pinned and reproducible.
- [ ] Extraction mechanisms are trusted or verified.

---

## 54.9 FV Extermination Examples

### Example 1: The `sorry` in Lean
**Violation:**
```lean
theorem aes_constant_time : ... := by
  sorry -- TODO: finish proof later
```
**Response:**
```text
EXTERMINATE
Reason: FV-0 module contains `sorry`. The proof is incomplete.
Rule: CEP&CC 54.3.1
Action: Complete the proof or downgrade the component to FV-1 and document the gap.
```

### Example 2: The Simplified Model (Unbounded Integers)
**Violation:**
```lean
-- Lean Model
def checksum (data : List Int) : Int := data.foldl (· + ·) 0

-- C++ Code
uint32_t checksum(uint32_t* data, size_t len) {
  uint32_t sum = 0;
  for (size_t i = 0; i < len; i++) sum += data[i]; // OVERFLOW!
  return sum;
}
```
**Response:**
```text
EXTERMINATE
Reason: Model uses unbounded integers (Int); code uses bounded uint32_t. The model simplifies away overflow. No refinement proof exists.
Rule: CEP&CC 54.4.1
Action: Rewrite the Lean model using UInt32 and explicit wrapping semantics, or provide a refinement proof.
```

### Example 3: Z3 Timeout Hidden
**Violation:**
```python
s = z3.Solver()
s.set("timeout", 0) # Infinite timeout
s.add(...)
if s.check() == z3.sat:
    print("Verified")
```
**Response:**
```text
EXTERMINATE
Reason: SMT solver timeout is set to infinite. If the solver hangs, the CI hangs. If it times out in a constrained environment, the verification is silently skipped.
Rule: CEP&CC 54.5.2
Action: Set a strict timeout (e.g., 10 seconds). If it times out, the build must fail.
```

### Example 4: Isabelle `Admitted`
**Violation:**
```isabelle
lemma security_property:
  shows "valid_state s --> secure s"
  oops -- Admitted
```
**Response:**
```text
EXTERMINATE
Reason: FV-0 theory contains `oops` (Admitted). The property is unproven.
Rule: CEP&CC 54.3.2
Action: Complete the proof.
```

### Example 5: Unverified Hand-Written C++ After Lean Extraction
**Violation:**
The team writes a beautiful, verified Lean model of a scheduler. They then manually rewrite it in C++ for performance, claiming "it's the same algorithm, so it's verified."
**Response:**
```text
EXTERMINATE
Reason: The C++ code is not the extracted code, and no refinement proof links the C++ memory model to the Lean model. The verification is broken.
Rule: CEP&CC 54.6
Action: Use verified extraction, or write a refinement proof linking the C++ code to the Lean model.
```

---

## 54.10 Final FV Clause
> Mathematics does not care about your intentions.
> The prover does not care about your comments.
> If there is a `sorry`, you have not proven it.
> If the model ignores memory, you have not verified the code.
> If the C++ code is not linked to the model, you have not verified the system.

Formal verification is the highest standard of correctness. It is not a place for hand-waving.
Prove it completely. Prove it faithfully. Or do not claim it is verified.
---

# 55. Heterogeneous & Accelerated Computing (The Accelerator Protocol)
This chapter extends CEP&CC for code executing on GPUs (CUDA, HIP, SYCL), TPUs, FPGAs, and other hardware accelerators. 
The CPU-centric assumptions of earlier chapters do not apply to accelerators. On a GPU, "cycle-exact" translates to "warp-exact." The silicon is massively parallel, but the memory hierarchy is a treacherous cliff. A single hidden global memory access, a single warp divergence, or a single shared memory bank conflict can destroy throughput by orders of magnitude.

## 55.1 Accelerator Conformance Classes
### 55.1.1 CEP-A-0: Accelerator-Critical Hot Code
CEP-A-0 applies to device kernels, wavefront/warp execution paths, and DMA engines.
CEP-A-0 requirements:
- Zero hidden global memory accesses in hot loops.
- Zero warp/wavefront divergence unless mathematically proven and budgeted.
- Zero shared memory bank conflicts.
- Explicit register pressure documentation and occupancy calculations.
- No dynamic parallelism (device-side kernel launches).
- No framework-level abstractions (e.g., no implicit PyTorch tensor operations inside the kernel).
- No uncoalesced memory accesses.

### 55.1.2 CEP-A-1: Device Support and Host-Launch Code
Host-side launch configuration, stream management, event synchronization, and device memory allocation. Must be deterministic, bounded, and explicitly measured for latency.

### 55.1.3 CEP-A-2: Offline Accelerator Tooling
Kernel profilers, trace analyzers, code generators, and autotuners.

## 55.2 The Memory Hierarchy Mandate
Accelerator memory is not a flat array. It is a strict, unforgiving hierarchy. Every pointer access must be classified and proven.

### 55.2.1 Memory Classification and Access Rules
Every kernel must document its memory access pattern using the `CEP:MEM-HIERARCHY` field.
- **Registers:** Private, fastest. Must not spill to local memory. Spilling is a Severity 1 defect unless proven unavoidable by the occupancy calculator.
- **Shared/LDS:** Fast, on-chip. Must be explicitly staged. Bank conflicts are Severity 1. Padding must be used to avoid conflicts.
- **Constant:** Read-only, cached. Must not exceed hardware limits (e.g., 64KB on NVIDIA).
- **Global/VRAM:** Slow, off-chip. Must be 128-byte aligned and coalesced.

### 55.2.2 The "No Hidden Global" Rule
If a kernel reads from global memory inside a hot loop without explicit staging through shared memory or registers, it is a **Severity 0 defect**.
```cpp
// CEP:MEM-HIERARCHY: Global read coalesced; 128-byte aligned. Staged to shared mem.
// CEP:ASSUMES: input_ptr is 128-byte aligned; enforced by host-side cudaMalloc.
```

### 55.2.3 Coalescing and Alignment
- **Banned:** Strided global memory accesses where stride != 1 (unless explicitly using texture memory or scatter/gather intrinsics with proven hardware support).
- **Required:** All global memory pointers passed to kernels must be aligned to the maximum vector width of the target (e.g., 16 bytes for FP32x4).
- **Extermination:** Passing an unaligned pointer to a vectorized kernel without a scalar prologue/epilogue to handle the misalignment is **exterminated**.

## 55.3 Warp/Wavefront-Exact Performance
### 55.3.1 Divergence Policy
Warp divergence is a performance tax. It serializes parallel execution.
- **Banned in CEP-A-0:** Data-dependent branching inside inner loops unless proven that all threads in a warp take the same path.
- **Required:** If divergence is unavoidable, the exact divergence cost (in stalled cycles and serialized execution phases) must be measured via hardware profilers (e.g., `nsight compute`, `rocprof`) and documented.
```cpp
// CEP:WARP: Divergence on branch `if (mask & 1)`. 
// CEP:WARP-COST: Worst-case 15% thread stall; 2 serialized execution phases.
// CEP:EVIDENCE: nsight-compute-artifact-04.
```

### 55.3.2 Occupancy and Launch Bounds
Magic launch configurations are banned. The compiler cannot guess your register pressure.
- **Required:** All kernels must use `__launch_bounds__` (CUDA/HIP) or equivalent workgroup size attributes.
- **Required:** The launch bounds must be justified by an occupancy calculator proving the target register usage, shared memory footprint, and resulting theoretical occupancy.
```cpp
// CEP:OCCUPANCY: 4 warps/SM. 64 registers/thread. 16KB shared. 
// CEP:OCCUPANCY-TARGET: 100% theoretical occupancy on SM80 (A100).
// CEP:EVIDENCE: cuda-occupancy-calculator-v4.
__launch_bounds__(128, 8) __global__ void kernel(...)
```

### 55.3.3 Warp-Level Primitives
- **Required:** Use warp-level primitives (`__shfl_sync`, `__ballot_sync`, `__reduce_sync`) for intra-warp communication. 
- **Banned:** Using shared memory to communicate between threads in the *same* warp. This introduces false dependencies and bank conflicts.

## 55.4 Framework Agnosticism and Intrinsics
### 55.4.1 CUDA / HIP / SYCL / Triton
The standard applies equally to all accelerator frameworks. 
- **Banned in CEP-A-0:** Dynamic parallelism, implicit synchronization primitives (e.g., `cudaDeviceSynchronize()` inside a hot path), framework-level error checking inside kernels.
- **Required:** Use of `__restrict__` on all pointer arguments to prove no aliasing to the compiler.
- **Required:** Triton kernels must explicitly declare `tl.static_assert` for shape and alignment invariants. Triton's Python-level abstractions must not hide memory allocation.

### 55.4.2 Error Handling on the Device
- **Banned:** `assert()` or `printf()` inside CEP-A-0 kernels unless compiled out in release builds.
- **Required:** Device-side error codes must be written to a pinned, pre-allocated global memory buffer, and checked by the host after kernel completion.

## 55.5 PCIe / NVLink / Infinity Fabric Bandwidth Budgets
Data movement is often the true bottleneck. The network and the PCIe bus are not infinite.

### 55.5.1 Transfer Contracts
Every host-to-device (H2D) and device-to-host (D2H) transfer must have an explicit byte-count budget and latency expectation.
```cpp
// CEP:TRANSFER: H2D 4096 bytes. D2H 256 bytes. 
// CEP:TRANSFER-BUS: PCIe Gen4 x16. 
// CEP:TRANSFER-BUDGET: 1.2 us worst-case latency.
```

### 55.5.2 Overlap and Pinning
- **Required:** Host buffers must be page-locked (pinned) via `cudaMallocHost` or `hipHostMalloc`. Unpinned DMA transfers in CEP-A-0 are **exterminated** because they trigger implicit OS page faults and synchronous copies.
- **Required:** Compute and transfer must overlap via explicit stream ordering and double-buffering.

## 55.6 Accelerator Extermination Examples

**Example 1: Uncoalesced Global Memory Access**
```cpp
// Thread i reads data[i * stride] where stride != 1.
```
**Response:**
```text
EXTERMINATE
Reason: Uncoalesced global memory access destroys memory bandwidth. Generates 32x memory transactions instead of 1.
Rule: CEP&CC 55.2.3
Action: Transpose data or restructure access pattern for 128-byte coalescing.
```

**Example 2: Missing Launch Bounds**
```cpp
__global__ void my_kernel(float* a) { ... }
```
**Response:**
```text
EXTERMINATE
Reason: Missing __launch_bounds__. Register pressure is uncontrolled; occupancy is unknown; compiler may spill to local memory.
Rule: CEP&CC 55.3.2
Action: Add __launch_bounds__ and attach occupancy calculator evidence.
```

**Example 3: Shared Memory Bank Conflict**
```cpp
__shared__ float smem[32][32]; // 32 words per row = 128 bytes = 32 banks.
float val = smem[col][row];    // Column-major access on square padding.
```
**Response:**
```text
EXTERMINATE
Reason: 32-way bank conflict. Every thread in the warp accesses the same bank. Throughput drops by 32x.
Rule: CEP&CC 55.2.1
Action: Pad shared memory: `__shared__ float smem[32][33];`.
```

## 55.7 Accelerator Review Checklist
- [ ] All global memory accesses are 128-byte aligned and coalesced.
- [ ] Shared memory accesses are padded to avoid bank conflicts.
- [ ] Warp divergence is measured and documented.
- [ ] `__launch_bounds__` or equivalent is present and justified.
- [ ] No register spilling to local memory in CEP-A-0.
- [ ] Host buffers for DMA are page-locked (pinned).
- [ ] H2D/D2H byte counts and latencies are budgeted.
- [ ] No dynamic parallelism in CEP-A-0.
- [ ] No implicit framework synchronization in hot paths.

---

# 56. Distributed HPC & Network Topology (The Fabric Protocol)
HPC rarely lives on a single node. When code crosses the network, the network becomes part of the execution environment. Network latency, packet reordering, NIC queue depths, and topology are correctness and performance constraints.

## 56.1 Network-Exact Performance
### 56.1.1 The Fabric Budget
Just as CPU cycles are budgeted, network hops and NIC resources must be budgeted.
Required documentation via `CEP:FABRIC`:
- Hop count / topology distance (e.g., NVLink intra-node, InfiniBand inter-node).
- NIC queue depth limits.
- RDMA Completion Queue (CQ) polling frequency.
- Maximum in-flight messages.

### 56.1.2 Polling vs. Interrupts
- **Banned in CEP-0:** Blocking on network interrupts without a bounded timeout.
- **Required:** Explicit polling budgets. If polling exceeds the budget, the thread must yield or escalate.
```cpp
// CEP:FABRIC: RDMA CQ polling. Max 1024 completions per poll. 
// CEP:FABRIC-BUDGET: 4 us worst-case poll latency.
```

## 56.2 Collective Operation Contracts
MPI, NCCL, and RCCL calls are not simple function calls; they are massive, synchronized, topology-dependent barriers.

### 56.2.1 The Collective Ban in Hot Paths
Collective operations (e.g., `MPI_Allreduce`, `ncclAllReduce`) are **banned in CEP-0 hot loops** unless explicitly waived. They introduce global synchronization and nondeterministic latency.

### 56.2.2 Algorithm and Topology Documentation
If a collective is used, the underlying algorithm and topology awareness must be documented.
```cpp
// CEP:COLLECTIVE: NCCL AllReduce. 
// CEP:COLLECTIVE-ALGO: Ring. 
// CEP:COLLECTIVE-TOPO: NVLink fully connected (intra-node).
// CEP:COLLECTIVE-COST: 14 us for 64MB on 8-GPU node.
```

### 56.2.3 Banned Collective Patterns
- **Banned:** Using `MPI_Allreduce` for single-scalar synchronization. Use point-to-point or atomic flags.
- **Banned:** Nested collectives.
- **Banned:** Collectives with mismatched datatypes or counts across ranks.

## 56.3 Deterministic Distributed Execution
Network packet reordering and non-deterministic collective algorithms destroy reproducibility.

### 56.3.1 The Determinism Mandate
Distributed simulations and training runs must produce bitwise-identical results across runs, regardless of network jitter.
- **Required:** Use deterministic collective algorithms (e.g., NCCL's deterministic tree/ring modes, MPI deterministic reductions).
- **Required:** Explicit seed synchronization across all ranks before any stochastic operation.
```cpp
// CEP:DETERMINISM: Rank-local RNG seeded with base_seed + rank_id. 
// CEP:COLLECTIVE: Deterministic AllReduce enforced via NCCL_ALGO=Tree,NCCL_PROTO=Simple.
```

### 56.3.2 Floating-Point Non-Associativity in Reductions
Floating-point addition is not associative. A tree-based reduction yields different results than a ring-based reduction.
- **Required:** The reduction algorithm must be fixed and documented.
- **Required:** If bitwise reproducibility is required, the compiler must ban FMA contraction and reassociation (`-ffp-contract=off`, `-fno-unsafe-math-optimizations`) inside the reduction kernel.

## 56.4 Distributed Extermination Examples

**Example 1: Nondeterministic AllReduce**
```cpp
ncclAllReduce(..., stream); // Default algorithm used
```
**Response:**
```text
EXTERMINATE
Reason: Default NCCL algorithm may use non-deterministic reduction ordering, breaking bitwise reproducibility.
Rule: CEP&CC 56.3.1
Action: Force deterministic algorithm via environment or API flag; document in CEP:COLLECTIVE.
```

**Example 2: Unbounded NIC Queue Depth**
```cpp
for (int i=0; i<100000; i++) { ibv_post_send(...); }
```
**Response:**
```text
EXTERMINATE
Reason: Unbounded posting to NIC send queue. Will exhaust NIC memory and cause silent drops or crashes.
Rule: CEP&CC 56.1.1
Action: Bound the queue depth to the hardware limit; implement backpressure or polling.
```

## 56.5 Distributed Review Checklist
- [ ] Network hops and topology are documented.
- [ ] NIC queue depths and CQ polling are bounded.
- [ ] Collectives are banned from CEP-0 hot loops (or explicitly waived).
- [ ] Collective algorithms and topology awareness are documented.
- [ ] Distributed RNG seeds are explicitly synchronized.
- [ ] Floating-point reductions use fixed algorithms and ban reassociation.

---

# 57. Energy and Thermodynamics (The Joule Protocol)
In exascale and edge HPC, FLOPS/Watt is a primary correctness metric. Thermal throttling destroys cycle-exact guarantees. A system that violates its energy budget is a defective system.

## 57.1 Joule-Exact Budgeting
### 57.1.1 Energy as a First-Class Constraint
Hot paths must be profiled for energy consumption, not just time.
- **Required:** Use hardware energy counters (Intel RAPL `pkg`/`dram`/`core` domains, NVIDIA NVML, ARM SCMI).
- **Required:** Document the energy cost per operation.
```cpp
// CEP:ENERGY: 4.2 nJ per element processed. 
// CEP:ENERGY-MEASURED-VIA: Intel RAPL PKG domain, 10ms sampling.
```

### 57.1.2 Energy Bounds
Every CEP-0 function must declare its worst-case energy consumption.
```cpp
// CEP:ENERGY-MAX: 150 mJ per invocation. Exceeding this triggers DVFS throttle.
```

## 57.2 Thermal Throttling Awareness
### 57.2.1 The "No Sustained Boost" Rule
Code must **never** assume sustained boost clocks. 
- **Banned:** Hard-coding cycle counts based on maximum turbo frequency.
- **Required:** WCET must be calculated at the *sustained base frequency* or the *thermal throttling floor*.
```cpp
// CEP:ASSUMES: Execution timed at 2.1 GHz (sustained base), NOT 3.5 GHz (turbo).
```

### 57.2.2 DVFS Contracts
If the system uses Dynamic Voltage and Frequency Scaling (DVFS), the code must explicitly declare its frequency requirements.
- **Required:** Request minimum frequency via OS/hypervisor APIs before entering hot paths.
- **Required:** Release frequency constraint immediately after.
- **Banned:** Relying on the OS governor to "figure it out." The OS governor reacts too slowly for microsecond-level hot paths.

## 57.3 Energy Extermination Examples

**Example 1: Assuming Turbo Clocks**
```cpp
// CEP:COST: 1024 cycles. (Assumes 3.8 GHz turbo).
```
**Response:**
```text
EXTERMINATE
Reason: Cycle count assumes transient turbo state. Thermal throttling will violate this WCET.
Rule: CEP&CC 57.2.1
Action: Recalculate and document cost at sustained base frequency (e.g., 2.4 GHz).
```

**Example 2: Unmeasured Energy in Hot Loop**
```cpp
// CEP:COST: 10 cycles/iter.
// (No CEP:ENERGY field)
```
**Response:**
```text
FAIL
Reason: Energy cost not measured. In exascale/edge contexts, power draw may trip breakers or throttle the node.
Rule: CEP&CC 57.1.1
Action: Profile via RAPL/NVML and add CEP:ENERGY field.
```

## 57.4 Energy Review Checklist
- [ ] Energy cost measured via hardware counters (RAPL/NVML).
- [ ] WCET calculated at sustained base frequency, not turbo.
- [ ] DVFS frequency requests are explicit and bounded.
- [ ] Thermal throttling floor is documented.

---

# 58. Controlled Nondeterminism & Adaptive Systems (The Chaos Protocol)
The standard bans nondeterminism, but advanced HPC domains (Adaptive Mesh Refinement, dynamic load balancing, speculative execution) require controlled chaos. If you must be nondeterministic, you must prove it is safe.

## 58.1 Bounded Adaptive Execution
### 58.1.1 The "Bounded Nondeterminism" Contract
If a system uses work-stealing, speculative execution, or adaptive refinement, it must mathematically prove two things:
1. The final observable state is strictly deterministic.
2. The variance in execution time is strictly bounded.
```cpp
// CEP:ADAPTIVE: Work-stealing scheduler. 
// CEP:DETERMINISM: Final state proven deterministic via commutative reduction.
// CEP:VARIANCE: Execution time variance < 4.2% across 10,000 runs.
```

### 58.1.2 Banned Adaptive Patterns
- **Banned:** Unbounded work-stealing queues.
- **Banned:** Adaptive refinement without a maximum depth limit.
- **Banned:** Dynamic load balancing that migrates tasks without bounding the migration latency.

## 58.2 Rollback Contracts
Speculative execution (e.g., optimistic concurrency, speculative decoding) requires rollback on misprediction.

### 58.2.1 The Rollback Budget
The cost of a misprediction/rollback must be explicitly measured and included in the worst-case cost model.
```cpp
// CEP:SPECULATION: Speculative loop unrolling.
// CEP:ROLLBACK-COST: 450 cycles worst-case to restore architectural state.
// CEP:COST: Expected 12 cycles/iter. Worst-case (with rollback) 462 cycles.
```

### 58.2.2 Banned Speculative Patterns
- **Banned:** Speculative execution without a verified, bounded rollback mechanism.
- **Banned:** Speculation that leaks side-channel information during the speculative window.

## 58.3 Adaptive Extermination Examples

**Example 1: Unbounded Work-Stealing**
```cpp
while (!global_queue.empty()) { steal(); }
```
**Response:**
```text
EXTERMINATE
Reason: Unbounded work-stealing loop. If global queue is starved, threads spin indefinitely, violating WCET.
Rule: CEP&CC 58.1.2
Action: Bound the steal attempts; implement a deterministic fallback or timeout.
```

## 58.4 Adaptive Review Checklist
- [ ] Final observable state is proven deterministic.
- [ ] Execution time variance is bounded and measured.
- [ ] Rollback costs are measured and included in WCET.
- [ ] Maximum depth/limits for adaptive structures are enforced.

---

# 59. AI/ML Systems & Data-Centric Frameworks (The Tensor Protocol)
Modern HPC is driven by AI frameworks (PyTorch, JAX, TensorFlow). These frameworks are bloated, dynamic, and hide massive overhead. CEP&CC does not exempt ML code. A custom CUDA kernel or Triton script is still code, and it must comply.

## 59.1 Graph-Level CEP
### 59.1.1 The Framework Boundary
The ML framework (Python/Graph layer) is treated as **Cold/CEP-2**. The actual compute (C++ extensions, Triton kernels, CUDA graphs) is **CEP-A-0**.

### 59.1.2 Custom Kernels are CEP-0
Any custom C++ extension, JAX Pallas kernel, or Triton script must include full CEP comment blocks, prove occupancy, and eliminate hidden allocations.

## 59.2 Framework Overhead Elimination
### 59.2.1 The "No Hidden Overhead" Mandate
Framework abstractions hide cost. In hot paths, these abstractions must be destroyed.
- **Banned in Hot Paths:** Python GIL contention, implicit tensor copies, implicit dtype promotions, unmeasured autograd graph construction.
- **Required:** Explicit memory views (e.g., `torch::from_blob` with explicit ownership).
- **Required:** Disable autograd (`torch::NoGradGuard` or `torch::inference_mode()`) in inference hot paths.
- **Required:** Release the GIL (`pybind11::call_guard<pybind11::gil_scoped_release>()`) for all C++ extensions that do not touch Python objects.

### 59.2.2 Tensor Layout Contracts
Tensors are just memory views. Their layout must be explicit.
```cpp
// CEP:TENSOR: Contiguous, NCHW layout, FP16. Strides: [1024, 1, 32, 1].
// CEP:ASSUMES: No implicit padding; aligned to 16 bytes.
```

### 59.2.3 Operator Fusion and Kernel Launch Overhead
- **Banned:** Launching a separate CUDA kernel for every element-wise operation in a hot path.
- **Required:** Use framework fusion engines (e.g., `torch.compile`, XLA, TensorRT) or write custom fused kernels. The cost of a kernel launch (5-10 us) must be amortized.

## 59.3 ML Extermination Examples

**Example 1: Implicit Tensor Copy in Forward Pass**
```cpp
auto out = model(input); // Framework implicitly casts FP32 to FP16, allocating a new tensor.
```
**Response:**
```text
EXTERMINATE
Reason: Hidden allocation and implicit dtype promotion in hot path.
Rule: CEP&CC 59.2.1
Action: Pre-cast input to FP16 before entering the hot loop; use in-place operations.
```

**Example 2: Autograd in Inference**
```cpp
torch::Tensor forward(torch::Tensor x) { return x * weight; } // Autograd enabled by default.
```
**Response:**
```text
EXTERMINATE
Reason: Autograd graph construction adds hidden overhead and memory tracking to inference.
Rule: CEP&CC 59.2.1
Action: Wrap in torch::NoGradGuard or use torch::inference_mode().
```

**Example 3: Holding the GIL in C++ Extension**
```cpp
m.def("fast_kernel", &fast_kernel_impl); // GIL is held by default in pybind11.
```
**Response:**
```text
EXTERMINATE
Reason: C++ extension holds the Python GIL, blocking all other Python threads and preventing true parallelism.
Rule: CEP&CC 59.2.1
Action: Add pybind11::call_guard<pybind11::gil_scoped_release>().
```

## 59.4 ML Review Checklist
- [ ] Autograd is explicitly disabled in inference hot paths.
- [ ] Python GIL is released in all C++ extensions.
- [ ] Tensor layouts, dtypes, and strides are explicitly documented.
- [ ] No implicit tensor copies or dtype promotions.
- [ ] Kernel launch overhead is amortized via fusion.

---
# 60. The Uncompromising Reality
The addition of accelerators, distributed networks, energy constraints, adaptive systems, and AI frameworks does not weaken CEP&CC. It strengthens it. 

The silicon has changed. The scale has changed. But the law remains:
> **The hardware does not care about your abstractions.**
> **The network does not care about your assumptions.**
> **The thermodynamics do not care about your intentions.**

If your GPU kernel diverges, you have failed.
If your distributed training is nondeterministic, you have failed.
If your ML framework hides a tensor copy, you have failed.
If your legacy code refuses to die, you have failed.
---

# 61. Industrial-Level Testing and Fuzzing (The Crucible Protocol)
This chapter extends CEP&CC for the testing, fuzzing, and quality assurance infrastructure of the codebase. 
Modern software is not defeated by simple logic errors; it is defeated by resource exhaustion, malformed state, edge-case entropy, and adversarial inputs. A test suite that only verifies the happy path is decorative. It proves the code works when it works. It does not prove the code survives reality.

For industrial-grade systems, the following are first-class correctness requirements:
1. Grammar-aware fuzzing at the billion-execution scale.
2. Targeted component fuzzing at the million-execution scale.
3. Exhaustive regression matrices (50 tests per bug).
4. Adversarial test distribution (worst-case dominance).

Where this chapter is stricter than the general CEP&CC rules, this chapter wins.

---

## 61.1 The Prime Directive: The Happy Path is a Lie
> Unit tests that only verify the happy path are a liability. They create a false sense of security.
> If your fuzzer has not run for billions of iterations, you are not testing; you are guessing.
> Industrial scale is the minimum baseline. 

Violations of the testing quotas and distribution mandates are Severity 0 defects. A release cannot be qualified if the Crucible Protocol quotas are not met.

---

## 61.2 The Testing Quotas (The Baseline)
Testing quotas are not recommendations. They are CI gates. The quotas scale based on the repository/project size (measured in lines of code, IR nodes, or attack surface area).

### 61.2.1 Grammar-Aware Fuzzing (The 5 Billion Mandate)
Grammar-aware fuzzers (e.g., custom mutators for libFuzzer, AFL++, or domain-specific AST/IR generators) must be used to test parsers, lexers, IR readers, deserializers, and binary formats.
- **Baseline Quota**: **5,000,000,000 (5 billion)** valid/invalid grammar executions per release cycle for a standard-sized project.
- **Scaling Rule**: For every 100,000 lines of parsing, deserialization, or IR construction code, the quota increases by 1 billion executions.
- **Why**: Dumb fuzzing (byte flipping) cannot bypass checksums, magic numbers, or structural invariants. Grammar-aware fuzzing mutates the AST/IR/parse tree directly, reaching deep optimization passes and semantic analyzers.
- **Extermination**: Running a dumb byte-mutator on a complex binary format and claiming "fuzzed" is **exterminated**.

### 61.2.2 Targeted Fuzzing (The 1 Million Mandate)
Targeted fuzzing focuses on specific, high-risk components: register allocators, loop vectorizers, alias analysis, state machines, lock-free data structures, and complex math routines.
- **Baseline Quota**: **1,000,000** targeted harness executions per complex component, per release cycle.
- **Scaling Rule**: For every complex state machine, optimization pass, or lock-free structure, add 500,000 targeted executions.
- **Harness Requirements**: The harness must bypass the parser and inject directly into the IR or internal API, using seeded corpora derived from real-world codebases and worst-case synthetic generators.
- **Extermination**: Fuzzing a top-level API without a targeted harness for the underlying complex algorithm is **exterminated**.

---

## 61.3 Regression Testing: The 50-Test Rule
When a bug is discovered (via fuzzing, production, or review), it is not enough to add a single unit test that reproduces the crash. A single test proves you fixed *that specific input*. It does not prove you fixed the *class of bug*.

- **The Quota**: Exactly **50 regression tests** must be added per confirmed bug.
- **Why 50?**:
  1. The exact trigger (1 test).
  2. Boundary variations (e.g., N-1, N, N+1, 0, MAX) (5 tests).
  3. Type/size variations (e.g., different integer widths, different string lengths, different alignments) (10 tests).
  4. Contextual variations (e.g., different surrounding IR, different memory states, different thread interleavings) (14 tests).
  5. Mutated payloads that *almost* trigger the bug but shouldn't (negative testing) (20 tests).
- **Extermination**: Adding a single `test_bug_123.cpp` and closing the ticket is **exterminated**. The bug is not understood until 50 variations are proven safe.

---

## 61.4 The Reality Curve: Test Distribution
Test suites must not be dominated by happy-path scenarios. The distribution of test inputs (fuzzing seeds, unit test parameters, property-based generators) must follow the "Reality Curve". 

If 80% of your test suite is happy-path, your coverage metrics are lying to you.

### 61.4.1 The Distribution Mandate
All test corpora and generated inputs must follow this distribution:
1. **Worst-Case (40% - 50%)**: Maximum depth, maximum allocation, maximum entropy, resource exhaustion, malformed trailing data, nested recursion limits, zero-sized allocations, maximum integer bounds.
2. **Middle / Adversarial Average (30% - 40%)**: Realistic but hostile workloads. Large but valid files, high-frequency interrupt simulations, fragmented memory layouts, partially truncated streams.
3. **Happy Path (< 5%)**: Simple, valid, expected inputs. 

### 61.4.2 Rationale
The happy path is already covered by basic smoke tests. The fuzzer's and the test suite's job is to find the cliffs. The system must be proven to fail *gracefully* and *deterministically* when pushed to the absolute limits of the hardware and the specification.
- **Extermination**: A test suite or fuzzing corpus where >20% of the data is simple happy-path input is **exterminated**.

---

## 61.5 Fuzzing Infrastructure and Determinism
- **Crash Reproducibility**: Every crash found by the fuzzer must be reducible to a minimal reproducer using tools like `creduce`, `topformflat`, or custom AST reducers. A 500 MB crash file is a defect in the fuzzing pipeline.
- **Deterministic Replay**: The fuzzing harness must be 100% deterministic. Given the same seed, it must produce the exact same execution trace, memory layout, and crash. Nondeterministic harnesses are **exterminated**.
- **Continuous Fuzzing**: Fuzzing is not a pre-release gate; it is a continuous CI process. The 5 billion / 1 million quotas are cumulative over the release cycle, running 24/7 on dedicated cluster nodes.

---

## 61.6 Comment and Artifact Standards for Testing
Fuzzing campaigns, regression suites, and test harnesses must be documented using the CEP schema.

### 61.6.1 Required Testing Fields
```cpp
// CEP:TEST-CLASS:
// CEP:TEST-TARGET:
// CEP:TEST-QUOTA:
// CEP:TEST-DISTRIBUTION:
// CEP:TEST-SCALING:
// CEP:TEST-EVIDENCE:
```

### 61.6.2 Testing Comment Example: Grammar-Aware Fuzzer
```cpp
// CEP:FILE: tests/fuzz/ir_parser_fuzz.cpp
// CEP:WHAT: Grammar-aware fuzzer for the CEP IR binary format.
// CEP:WHY: Proves the parser survives adversarial, malformed, and deeply nested IR streams.
// CEP:CLASS: CEP-2 (Test Harness)
// CEP:STATUS: complete
// CEP:TEST-CLASS: Grammar-Aware Fuzz
// CEP:TEST-TARGET: IR Parser / Deserializer
// CEP:TEST-QUOTA: 5,000,000,000 executions per release.
// CEP:TEST-DISTRIBUTION: 45% worst-case (max depth/exhaustion), 45% middle, 10% happy-path.
// CEP:TEST-SCALING: Base 5B + 1B per 100k LOC of parser code.
// CEP:TEST-EVIDENCE: cluster-run-2026-11-05, 0 crashes, 99.9% block coverage.
```

### 61.6.3 Testing Comment Example: Regression Matrix
```cpp
// CEP:FILE: tests/regression/bug_CEP_901_matrix.cpp
// CEP:WHAT: 50-test regression matrix for null-pointer dereference in alias analysis.
// CEP:WHY: Proves the fix covers the entire class of boundary and alignment failures.
// CEP:TEST-CLASS: Regression Matrix
// CEP:TEST-TARGET: Alias Analysis Pass
// CEP:TEST-QUOTA: 50 tests (1 trigger, 5 boundary, 10 type/size, 14 context, 20 negative).
// CEP:TEST-DISTRIBUTION: 60% worst-case (null/garbage pointers), 40% middle.
// CEP:TEST-EVIDENCE: All 50 tests pass on ASan/UBSan.
```

---

## 61.7 Extermination Examples (The Crucible Protocol)

### Example 1: The "Happy Path" Unit Test Suite
**Violation:**
A parser has 500 unit tests. 490 of them are valid, simple JSON/IR strings.
**Response:**
```text
EXTERMINATE
Reason: Test suite is 98% happy-path. Fails the Reality Curve mandate (61.4).
Rule: CEP&CC 61.4.2
Action: Delete 400 happy-path tests. Replace with grammar-aware worst-case generators.
```

### Example 2: The Single Regression Test
**Violation:**
A null-pointer dereference is fixed. The developer adds `test_null_ptr.cpp` containing one test case.
**Response:**
```text
EXTERMINATE
Reason: Only 1 regression test provided. The 50-test rule is violated (61.3).
Rule: CEP&CC 61.3
Action: Generate 49 additional variations (different types, different nesting depths, different memory alignments, negative tests) before merging the fix.
```

### Example 3: Dumb Fuzzing on a Complex Format
**Violation:**
Running AFL++ (dumb byte-mutation) on a custom binary IR format with a 16-byte magic header and a CRC32 checksum.
**Response:**
```text
EXTERMINATE
Reason: Dumb fuzzing cannot bypass the CRC32. 0% of the CPU time is spent testing the actual IR logic. Fails the Grammar-Aware mandate (61.2.1).
Rule: CEP&CC 61.2.1
Action: Implement a grammar-aware custom mutator that preserves the magic and recalculates the CRC32 on the fly, mutating the AST structure directly.
```

### Example 4: Missing Targeted Harness for Complex Pass
**Violation:**
Fuzzing the top-level `compile()` API to test a novel loop vectorization pass.
**Response:**
```text
EXTERMINATE
Reason: Top-level fuzzing dilutes the corpus. The vectorizer requires targeted IR injection to reach deep edge cases (61.2.2).
Rule: CEP&CC 61.2.2
Action: Write a targeted harness that injects 1,000,000 mutated SSA IR graphs directly into the vectorizer, bypassing the parser.
```
---

# 62. Atomic File Topology and Extreme Separation of Concerns
This chapter extends CEP&CC for the physical organization of source code, translation units, and repository topology. 

Modern codebases rot from the inside out because developers treat files as "containers" for related text. They create 10,000-line "god files" that mash together unrelated optimization passes, entangle multiple target backends, and hide instruction selection logic inside a labyrinth of `switch` statements. This is unacceptable. 

A file is not a container. A file is an **atomic unit of compilation, review, ownership, and mechanical enforcement**. If a file contains multiple unrelated concepts, it is a lie. It claims to be a translation unit, but it is actually a landfill.

Where this chapter is stricter than Chapter 32 (File Structure), this chapter wins.

---

## 62.1 The Prime Directive: The Atomic File Mandate
> **Every file must do exactly one thing.**
> **Every file must have exactly one reason to change.**
> **Every file must be reviewable in a single sitting without context-switching.**
> **Giant files where everything is mashed together are a Severity 0 defect.**

The "Single Responsibility Principle" does not just apply to functions or classes; it applies to the **file itself**. 
If a reviewer must scroll past 4,000 lines of unrelated code to understand the memory aliasing logic in an optimization pass, the file structure has failed.

### 62.1.1 The "One Thing" Rule
A translation unit (`.cpp`, `.cc`, `.rs`, `.zig`) and its corresponding interface/header (`.cppm`, `.hpp`, `.h`) must encapsulate **exactly one** of the following:
- One optimization pass.
- One instruction selection pattern or class.
- One target architecture backend (or a strictly partitioned sub-component of it).
- One IR node definition and its immediate operations.
- One data structure and its direct invariants.
- One hardware abstraction or peripheral driver.

### 62.1.2 Banned File Patterns
- **The "God File":** A file exceeding 800 lines of code (LOC) that contains multiple distinct logical components.
- **The "Pass Landfill":** A file like `loop_passes.cpp` that contains LICM, loop unrolling, and loop fusion.
- **The "Target Monolith":** A file like `x86_backend.cpp` that contains register allocation, instruction selection, and scheduling.
- **The "Junk Drawer":** Files named `utils.cpp`, `helpers.h`, `common.rs`, or `misc.cpp`.

---

## 62.2 Repository Topology by Project Scale
Repository structure must scale with the complexity of the system. A small library does not need a 40-directory monorepo, but a multi-target compiler requires strict domain isolation.

### 62.2.1 Scale 1: Small (Libraries, Utilities, Single-Purpose Tools)
**Structure:** Flat but logically separated.
```text
src/
├── hot/
│   ├── decoder.cpp / decoder.hpp
│   └── checksum.cpp / checksum.hpp
├── cold/
│   └── config.cpp / config.hpp
└── target/
    └── generic.cpp / generic.hpp
```
**Rule:** Even in small projects, hot and cold code must not share a file. One concept per file.

### 62.2.2 Scale 2: Medium (Single Compiler, Game Engine, RTOS)
**Structure:** Layered by concern, then by component.
```text
src/
├── ir/
│   ├── node_def.cpp        # IR node definitions
│   └── verifier.cpp        # IR verification pass
├── passes/
│   ├── licm/
│   │   ├── licm.cpp        # ONLY Loop Invariant Code Motion
│   │   └── licm.hpp
│   └── sroa/
│       ├── sroa.cpp        # ONLY Scalar Replacement of Aggregates
│       └── sroa.hpp
├── targets/
│   ├── arm64/
│   │   ├── isa.cpp         # Arm64 instruction definitions
│   │   ├── isel.cpp        # Arm64 instruction selection
│   │   └── regalloc.cpp    # Arm64 register allocation
│   └── x86_64/
│       ├── isa.cpp
│       ├── isel.cpp
│       └── regalloc.cpp
```

### 62.2.3 Scale 3: Large (Multi-Target, Multi-Frontend Compiler Monorepo)
**Structure:** Strict domain boundaries, isolated translation units, feature-partitioned targets.
```text
src/
├── frontend/
│   ├── c/
│   └── rust/
├── middle_end/
│   ├── ir/
│   ├── analysis/
│   │   ├── alias_analysis.cpp
│   │   └── dependence_analysis.cpp
│   └── transforms/
│       ├── vectorization/
│       │   ├── slp.cpp
│       │   └── loop_vec.cpp
│       └── scalar/
│           ├── dce.cpp
│           └── sccp.cpp
├── backends/
│   ├── arm64/
│   │   ├── isel/
│   │   │   ├── arithmetic.cpp   # ONLY arithmetic ISEL
│   │   │   ├── memory.cpp       # ONLY load/store ISEL
│   │   │   └── simd.cpp         # ONLY SIMD ISEL
│   │   ├── schedule/
│   │   └── emit/
```

---

## 62.3 Compiler and Toolchain Topology Rules
For compilers, linkers, and IR transformers (HPC/CEP-0), the separation of concerns is a correctness requirement. Mashed-together files hide illegal transformations and break determinism.

### 62.3.1 One Optimization Pass Per File
An optimization pass is a distinct transformation with its own legality conditions, analyses, and invalidations. 
- **Banned:** Grouping passes by "phase" (e.g., `early_opt.cpp`, `late_opt.cpp`).
- **Required:** One pass per file. The file name must match the pass name.
- **Example:** `src/passes/licm.cpp` contains *only* LICM. If you need to add loop fusion, it goes in `src/passes/loop_fusion.cpp`.

### 62.3.2 One Target Per Directory, Subdivided by Concern
A target backend is not a single file. It is a collection of distinct hardware-mapping concerns.
- **Banned:** `target_arm64.cpp` (5,000 lines).
- **Required:** The target directory must be subdivided by concern:
  - `isel/` (Instruction Selection)
  - `regalloc/` (Register Allocation)
  - `schedule/` (Instruction Scheduling)
  - `emit/` (Object Emission / Relocations)

### 62.3.3 Instruction Selection Partitioning
Instruction selection (ISEL) is the most complex part of a backend. If a target has more than 300 instructions, the ISEL **must** be partitioned by instruction class.
- **Example:** 
  - `isel/arithmetic.cpp` (ADD, SUB, MUL, DIV)
  - `isel/memory.cpp` (LOAD, STORE, FENCE)
  - `isel/control_flow.cpp` (BR, CALL, RET)
  - `isel/simd.cpp` (VADD, VLOAD, etc.)
- **Extermination:** A single `isel.cpp` file containing a 2,000-line `switch` statement over opcode enums is **exterminated**.

---

## 62.4 The Ban on "Junk Drawers" and "Utils"
Files named `utils`, `helpers`, `common`, `misc`, or `tools` are a Severity 1 defect. They are where dead code, hidden allocations, and unmaintained assumptions go to hide.

### 62.4.1 The Rule of Explicit Naming
Every function must live in a file named after the **domain** it serves, not the **mechanism** it uses.
- **Bad:** `string_utils.cpp` (Contains string hashing, string splitting, and string formatting).
- **Good:** `string_hash.cpp`, `string_split.cpp`, `string_format.cpp`.
- **Bad:** `math_helpers.h`
- **Good:** `simd_math.h`, `scalar_fallback.h`

### 62.4.2 The "Three Strike" Eviction
If a "utility" file contains more than three unrelated functions, it must be shattered. The functions must be moved to the domain-specific files that actually use them. If no domain uses them, they are dead code and must be **exterminated**.

---

## 62.5 Mechanical File Limits and Enforcement
Clean code cannot be enforced by vibes. It must be enforced by `cep_lint` and CI gates.

### 62.5.1 Hard File Size Limits
Files that are too large are, by definition, mashed together.
- **CEP-0 (Hot Code):** Maximum **400 lines** per translation unit.
- **CEP-1 (Cold Code):** Maximum **800 lines** per translation unit.
- **CEP-2 (Tooling):** Maximum **1,200 lines** per translation unit.
*Exception:* Generated code (e.g., opcode tables) is exempt from line limits but must be generated by a deterministic tool.

### 62.5.2 Symbol Density Limits
- **Maximum 1 primary public class/struct** per header/module interface.
- **Maximum 1 optimization pass registration** per `.cpp` file.
- **Maximum 1 target backend entry point** per `.cpp` file.

### 62.5.3 `cep_lint` Rule: CEP-LINT-ATOMIC-FILE
**Severity 1. Check: `file_topology_policy`.**
The linter must enforce:
1. File line counts do not exceed the class limits.
2. Files named `*util*`, `*helper*`, `*misc*`, `*common*` are rejected.
3. A single `.cpp` file in `src/passes/` does not register more than one pass.
4. A single `.cpp` file in `src/targets/*/isel/` does not contain more than one instruction class category (detected via comment tags or namespace structure).

---

## 62.6 Extermination Examples (The Atomic File Protocol)

### Example 1: The "Pass Landfill"
**Violation:**
```cpp
// src/passes/loop_optimizations.cpp
void run_licm(IR& ir) { ... } // 400 lines
void run_loop_unroll(IR& ir) { ... } // 300 lines
void run_loop_fusion(IR& ir) { ... } // 500 lines
```
**Response:**
```text
EXTERMINATE
Reason: File contains three distinct optimization passes. Violates the "One Pass Per File" mandate. Hides pass-specific legality conditions and analysis invalidations.
Rule: CEP&CC 62.3.1
Action: Shatter into src/passes/licm.cpp, src/passes/loop_unroll.cpp, and src/passes/loop_fusion.cpp.
```

### Example 2: The "Target Monolith"
**Violation:**
```cpp
// src/targets/arm64.cpp
// 8,000 lines of Arm64 backend code.
// Contains ISEL, Register Allocation, Scheduling, and Emit.
```
**Response:**
```text
EXTERMINATE
Reason: Giant file mashing together unrelated target concerns. A reviewer cannot audit the register allocator when it is buried inside instruction selection.
Rule: CEP&CC 62.3.2
Action: Create src/targets/arm64/isel/, src/targets/arm64/regalloc/, etc.
```

### Example 3: The "Junk Drawer"
**Violation:**
```cpp
// src/utils/common_helpers.cpp
uint32_t hash_string(string_view s) { ... }
void log_error(error_code e) { ... }
bool is_prime(int n) { ... }
```
**Response:**
```text
EXTERMINATE
Reason: "Utils" file violates the ban on junk drawers. Hashing, logging, and math have no business sharing a translation unit.
Rule: CEP&CC 62.4
Action: Move hash_string to src/cold/hash.cpp. Move log_error to src/cold/diagnostics.cpp. Delete is_prime if unused, or move to src/cold/math.cpp.
```

### Example 4: The "Mega ISEL"
**Violation:**
```cpp
// src/targets/x86_64/isel.cpp
Instruction select(Node* n) {
    switch(n->opcode) {
        case OP_ADD: ...
        case OP_VADD: ...
        case OP_LOAD: ...
        // 3,000 more cases...
    }
}
```
**Response:**
```text
EXTERMINATE
Reason: Monolithic instruction selection. Guarantees merge conflicts, hides port-contention logic, and prevents independent measurement of scalar vs. SIMD selection.
Rule: CEP&CC 62.3.3
Action: Partition into isel/scalar_arithmetic.cpp, isel/simd.cpp, isel/memory.cpp.
```

---

## 62.7 Atomic File Review Checklist
A repository topology is compliant only if:
- [ ] No file exceeds the line-count limit for its CEP class.
- [ ] No file contains more than one optimization pass.
- [ ] No file contains more than one primary target concern (ISEL, RegAlloc, Schedule).
- [ ] No files named `utils`, `helpers`, `misc`, or `common` exist.
- [ ] Instruction selection is partitioned by instruction class for complex targets.
- [ ] Every file has exactly one `CEP:WHAT` that describes a single, atomic concept.
- [ ] Include graphs are minimal; files do not include headers they don't strictly need.
- [ ] Merge conflicts are localized to the single atomic component being changed.

---

# 63. The Craft of Optimal Performance Code (The Silicon Mandate)
This chapter defines the mechanical, mathematical, and hardware-level disciplines required to write OPT-0 (target-optimal) code. Writing optimal code is not about writing "clean" C++26 and hoping the compiler figures it out. It is about manually orchestrating the CPU's execution ports, cache hierarchy, and branch predictor. 

Where this chapter is stricter than Chapter 23 (Optimal Code), this chapter wins.

## 63.1 The Prime Directive: You Are Writing for the Microarchitecture
The ISA manual tells you what instructions exist. It does not tell you how the silicon executes them. The compiler's cost model is a heuristic. The only truth is the silicon's execution ports, the cache hierarchy, and the branch predictor.

> **You do not write code for the C++ abstract machine. You write code for the execution ports, the uop cache, and the L1 data cache.**
> **If you cannot explain the generated assembly in terms of uops, latency, and throughput, your code is not optimal. It is a guess.**

### 63.1.1 The Measurement Mandate
If you did not measure it with Performance Monitoring Counters (PMCs), you did not optimize it. 
- **Banned:** Claiming a loop is "fast" based on instruction count alone.
- **Required:** Every OPT-0 claim must be backed by hardware counters (e.g., `perf stat`, `uops.info`, IACA, `nsight compute`).
- **Extermination:** Adding a "performance optimization" without a microbenchmark proving a reduction in actual cycles, cache misses, or uops on the target microarchitecture is **exterminated**.

## 63.2 Memory Hierarchy Mastery
Memory is not a flat array. It is a strict, unforgiving hierarchy of caches, TLBs, and main memory. Every pointer access must be classified and proven.

### 63.2.1 Cache-Line Alignment and Padding
The cache line (typically 64 bytes) is the fundamental unit of memory transfer. 
- **Banned:** Placing frequently accessed, independent mutable variables on the same cache line (False Sharing).
- **Required:** Use `alignas(cep::target::cache_line_bytes)` for thread-local counters, spinlocks, and producer-consumer ring buffers.
- **Extermination:** Profiling a multi-threaded hot path and finding cache-line bouncing (measured via `perf c2c`) without explicit padding is a **Severity 0 defect**.

### 63.2.2 Spatial and Temporal Locality
The CPU prefetcher relies on predictable access patterns. 
- **Banned:** Pointer-chasing data structures (e.g., linked lists, trees of `std::unique_ptr`) in CEP-0 hot paths.
- **Required:** Use contiguous arrays, flat structs, and Structure-of-Arrays (SoA) layouts when vectorization or sequential access is required.
- **Extermination:** Traversing a linked list in an inner loop is **exterminated**. Use a flat arena-allocated array with integer indices.

### 63.2.3 The Prefetcher Contract
If the access pattern is non-sequential (e.g., graph traversal, indirect lookups), the hardware prefetcher will fail.
- **Required:** Use explicit software prefetching (`__builtin_prefetch`, `_mm_prefetch`) if the latency of the cache miss is on the critical path and the next address can be predicted.
- **Banned:** Prefetching without proving that the prefetch distance matches the memory latency pipeline depth.

## 63.3 Branchless Execution and Predictability
A branch misprediction flushes the pipeline, costing 15–20 cycles on modern superscalar CPUs. Branches are a performance tax.

### 63.3.1 The Branch Penalty Reality
- **Banned in CEP-0:** Data-dependent branching inside inner loops unless the branch is 100% predictable (proven by profile) or mathematically bounded.
- **Required:** Replace conditional assignments with arithmetic, bitwise operations, or conditional moves (`cmov`).

### 63.3.2 Arithmetic and Logic Substitution
Instead of branching to select a value, use math.
**Bad:**
```cpp
if (x > limit) x = limit;
```
**Good (Branchless Clamp):**
```cpp
// CEP:ASSUMES: No signed overflow.
x = x - ((x - limit) & ((x - limit) >> (sizeof(int) * 8 - 1)));
```
Or use compiler intrinsics (`std::min`, `std::max`) *only* if the generated assembly is verified to be branchless on the target.

### 63.3.3 Table-Driven Dispatch
Switch statements over dense enums often compile to branch trees. 
- **Required:** For hot dispatch, use jump tables or, preferably, arrays of function pointers or direct data lookups.
- **Extermination:** A 50-case `switch` statement inside a CEP-0 inner loop that generates a branch tree instead of a jump table or computed goto is **exterminated**.

## 63.4 Dependency Chains and ILP (Instruction-Level Parallelism)
Modern CPUs can execute dozens of instructions per cycle, but only if they are independent. Latency is the enemy of throughput.

### 63.4.1 Breaking False Dependencies
Do not reuse a register for unrelated values if it creates a false dependency chain.
- **Extermination:** Generating an instruction that writes to a register that is still being read by a subsequent independent instruction, creating a false dependency chain, is **exterminated** unless register pressure demands it. Use XOR to zero a register (`xorps xmm0, xmm0`) instead of moving zero.

### 63.4.2 Latency Hiding via Unrolling and Interleaving
If a loop is bound by the latency of a single dependency chain (e.g., `sum += data[i]`), the CPU will stall waiting for the addition to complete.
- **Required:** Use multiple accumulators to break the dependency chain.
**Bad:**
```cpp
uint64_t sum = 0;
for (auto v : data) sum += v; // Bound by ADD latency (e.g., 4 cycles).
```
**Good:**
```cpp
// CEP:CODEGEN-ILP: 4-way unrolled to hide ADD latency.
uint64_t sum0 = 0, sum1 = 0, sum2 = 0, sum3 = 0;
for (size_t i = 0; i < n; i += 4) {
    sum0 += data[i];
    sum1 += data[i+1];
    sum2 += data[i+2];
    sum3 += data[i+3];
}
uint64_t sum = (sum0 + sum1) + (sum2 + sum3);
```

## 63.5 The Ban on Implicit Work
The compiler will silently insert work if you allow it. You must audit the assembly for hidden costs.

### 63.5.1 No Implicit Conversions
- **Banned:** Mixing signed and unsigned integers, or different widths (e.g., `uint32_t` to `uint64_t`), inside hot loops.
- **Why:** The compiler will insert `movzx` or `cdqe` instructions, wasting execution ports.
- **Required:** Explicit, matching types for all loop counters and arithmetic.

### 63.5.2 No Hidden Temporaries
- **Banned:** Returning large structs by value if the compiler fails to elide the copy or if the ABI forces a memory copy via a hidden pointer.
- **Required:** Pass output parameters by reference, or ensure the return type is trivially copyable and fits in registers (e.g., `std::pair<uint64_t, uint64_t>`).

## 63.6 Extermination Examples (The Silicon Mandate)

### Example 1: The "Fast" Linked List
**Violation:**
```cpp
for (auto* node = head; node; node = node->next) {
    process(node->data);
}
```
**Response:**
```text
EXTERMINATE
Reason: Pointer-chasing guarantees an L1 cache miss for every node. The prefetcher cannot predict the next address.
Rule: CEP&CC 63.2.2
Action: Refactor to a contiguous arena-allocated array.
```

### Example 2: Branching on Data
**Violation:**
```cpp
for (auto v : input) {
    if (v > threshold) output[i++] = v;
}
```
**Response:**
```text
EXTERMINATE
Reason: Data-dependent branch inside a hot loop. Branch predictor will fail on random input, flushing the pipeline.
Rule: CEP&CC 63.3.1
Action: Use branchless compaction (e.g., SIMD mask and compress, or branchless prefix-sum indexing).
```

### Example 3: Single Accumulator Bottleneck
**Violation:**
```cpp
float dot = 0.0f;
for (int i=0; i<N; ++i) dot += a[i] * b[i]; // FMA latency bound.
```
**Response:**
```text
EXTERMINATE
Reason: Loop is bound by FMA latency (e.g., 4 cycles). CPU execution ports are starved.
Rule: CEP&CC 63.4.2
Action: Unroll with 4 independent accumulators to saturate FMA throughput.
```

---

# 64. Fast Path Engineering (The Zero-Latency Protocol)
This chapter defines how to architect, isolate, and protect fast paths. A fast path is not just a function; it is a quarantined execution environment where cold-path pollution is a Severity 0 defect. 

## 64.1 The Prime Directive: The Fast Path is a Quarantine Zone
> **The fast path does not know what an error is. The fast path does not know what a string is. The fast path does not allocate, it does not lock, and it does not branch on the unexpected.**
> **If cold-path logic bleeds into the fast path, the system is defective.**

### 64.1.1 The Separation Mandate
Fast paths (CEP-0) must be physically and logically separated from cold paths (CEP-1/CEP-2).
- **Banned:** Mixing error formatting, logging, or configuration parsing in the same translation unit or function as the hot loop.
- **Required:** The fast path must be a pure, deterministic transformation of validated input to output.

## 64.2 The Validation Airlock
You cannot run untrusted input through a CEP-0 fast path. The fast path assumes invariants; the cold path must prove them.

### 64.2.1 The Validation Boundary
Before entering the fast path, all invariants must be checked.
- **Required:** A dedicated "Validation Airlock" function that checks bounds, alignment, encodings, and state.
- **Banned:** Checking bounds *inside* the inner loop of the fast path "just to be safe."
- **Extermination:** A fast path that performs bounds checking on untrusted input in the hot loop is **exterminated**. Validate once at the airlock, then use `[[assume]]` or `CEP_ASSERT` in the fast path.

### 64.2.2 The State Handoff
The airlock must translate untrusted, messy external state into a pristine, validated, strongly-typed internal state.
```cpp
// CEP:WHAT: Validation airlock for network packets.
// CEP:WHY: Proves invariants before entering the CEP-0 decoder.
// CEP:STATUS: complete
// CEP:FAILURE: Returns PacketError on malformed bounds.
auto validate_packet(std::span<const uint8_t> raw) -> std::expected<ValidatedPacket, PacketError>;

// CEP:WHAT: CEP-0 hot decoder.
// CEP:ASSUMES: ValidatedPacket invariants are proven by the airlock.
// CEP:COST: 1 cycle/byte.
void decode_fast_path(const ValidatedPacket& pkt, DecoderState& state);
```

## 64.3 The Cold-Path Evacuation Protocol
When the fast path encounters an anomaly (e.g., a rare edge case, a cache miss that requires a syscall, a complex error), it must evacuate to the cold path immediately.

### 64.3.1 Status Codes over Exceptions
- **Banned:** Exceptions in CEP-0.
- **Required:** Use `std::expected`, status codes, or explicit error enums. The error path must be a simple conditional branch that jumps to a cold, `[[cold]]` annotated function.
- **Extermination:** Throwing an exception, or using a library function that might throw, inside a CEP-0 fast path is **exterminated**.

### 64.3.2 The `[[cold]]` Annotation
Rare error handlers, fallback logic, and complex edge-case processing must be marked `[[cold]]` or placed in separate translation units.
- **Why:** This instructs the compiler to optimize the fast path for size and locality, pushing the error handling code to the end of the binary, preventing I-cache pollution.

## 64.4 State Machines and Bounded Iteration
Fast paths often implement state machines (e.g., parsers, protocol handlers). These must be ruthlessly bounded.

### 64.4.1 Explicit State Transitions
- **Banned:** Hidden state, implicit conversions, or virtual dispatch in state machines.
- **Required:** Explicit `enum class` states, `switch` statements (or jump tables), and explicit context structs.
- **Extermination:** Using `std::function` or virtual functions to dispatch state transitions in a CEP-0 parser is **exterminated**.

### 64.4.2 Bounded Iteration
- **Banned:** `while(true)` loops without an explicit, proven termination condition.
- **Required:** All loops must have a maximum iteration count derived from the validated input size.

## 64.5 The "Last Resort" Protocol: Intrinsics and Inline Assembly
The compiler is a translator, but it is not omniscient. Sometimes, you must speak directly to the silicon.

### 64.5.1 When the Compiler Fails
Inline assembly and target intrinsics are allowed **only** when:
1. The compiler fails to generate the optimal instruction sequence (proven by assembly inspection).
2. A specific hardware feature (e.g., CRC32c, AES-NI, memory barriers) is required.
3. The operation is on the absolute critical path.

### 64.5.2 The Isolation Mandate
- **Banned:** Scattering `#ifdef __AVX2__` or inline assembly throughout the generic codebase.
- **Required:** All intrinsics and assembly must be isolated in `target/` directories, wrapped in safe, strongly-typed C++26 functions, and gated by feature-test macros.
- **Extermination:** Writing inline assembly in a generic header file is **exterminated**.

## 64.6 Fast Path Review Checklist
A fast path is compliant only if:
- [ ] The Validation Airlock exists and proves all invariants.
- [ ] No bounds checks, locks, or allocations exist in the inner loop.
- [ ] Memory accesses are contiguous, aligned, and prefetch-friendly.
- [ ] Branches are eliminated or proven highly predictable.
- [ ] Dependency chains are broken to maximize ILP.
- [ ] Error handling evacuates to a `[[cold]]` cold path.
- [ ] Assembly/intrinsics are isolated in target-specific modules.
- [ ] PMCs prove the cycle cost matches the `CEP:COST` claim.

## 64.7 Extermination Examples (The Zero-Latency Protocol)

### Example 1: The "Safe" Inner Loop
**Violation:**
```cpp
for (size_t i = 0; i < len; ++i) {
    if (i >= buffer_capacity) throw std::out_of_range("Oops"); // Or even a branch to an error handler
    buffer[i] = data[i];
}
```
**Response:**
```text
EXTERMINATE
Reason: Bounds check and branch inside the CEP-0 hot loop. The airlock failed to prove `len <= buffer_capacity`.
Rule: CEP&CC 64.2.1
Action: Validate `len` at the airlock. Use `[[assume(i < buffer_capacity)]]` or debug-asserts in the fast path.
```

### Example 2: Virtual Dispatch in a Parser
**Violation:**
```cpp
class TokenHandler { virtual void handle(Token t) = 0; };
// ... inside hot loop ...
handler->handle(token);
```
**Response:**
```text
EXTERMINATE
Reason: Virtual dispatch introduces an indirect branch, destroying the branch predictor and preventing inlining.
Rule: CEP&CC 64.4.1
Action: Use a `switch` statement on an `enum class TokenType`, or a template-based static dispatch.
```

### Example 3: Inline Assembly in a Header
**Violation:**
```cpp
// include/math_utils.h
inline uint32_t crc32(uint32_t crc, uint32_t data) {
    __asm__ ("crc32 %0, %1, %2" : "=r"(crc) : "r"(crc), "r"(data));
    return crc;
}
```
**Response:**
```text
EXTERMINATE
Reason: Inline assembly in a generic header violates target isolation. Will fail to compile on ARM or cause silent miscompilation if flags change.
Rule: CEP&CC 64.5.2
Action: Move to `target/x86_64/crc32.cppm`, gate with `#if defined(__SSE4_2__)`, and provide a fallback.
```

---

# 65. Continuous Bug Hunting (The Bloodhound Protocol)

This chapter extends CEP&CC for the per-commit continuous integration pipeline. 
Modern CI pipelines treat testing as a passive afterthought. "Run the unit tests, if they pass, merge." This is a dereliction of duty. Unit tests only prove the code works for the inputs the developer *imagined*. They do not prove the code survives the inputs the silicon and the adversary will throw at it.

For CEP&CC, every commit that touches critical code must trigger an active, aggressive, diff-targeted bug hunt. You do not just "test" the code; you hunt it. 
Where this chapter is stricter than Chapter 61 (The Crucible Protocol), this chapter wins. (Chapter 61 governs release-cycle quotas; Chapter 65 governs the per-commit gate).

## 65.1 The Prime Directive: The Per-Commit Bloodhound
> **You do not merge code you have not actively hunted.**
> **A commit without a diff-targeted bug hunt is a liability.**
> **The linter does not just check syntax; it checks for the scars of the hunt.**
> **If you modified it, you must have hunted it. If you did not hunt it, the linter will yell at you and block the merge.**

Violations of the Bloodhound Protocol are **Severity 0**. 

## 65.2 The Ban on SMT for Per-Commit Gates
Formal Verification (Chapter 54) uses SMT solvers and theorem provers. This is mandatory for release qualification. 
However, SMT solvers are **strictly banned** as the primary per-commit bug hunt mechanism.

**Why SMT is banned for per-commit gates:**
1. **Too Slow:** A per-commit gate must complete in minutes. SMT solvers suffer from state-space explosion and can hang for hours.
2. **CI Starvation:** Blocking a CI queue for 45 minutes waiting for a Z3 timeout wastes massive compute resources.
3. **Axiom Faking:** To make SMT pass quickly, developers will silently introduce `axiom` or `sorry` equivalents, creating a false sense of security.

**What we use instead:**
Per-commit bug hunting relies on **fast, aggressive, heuristic-driven, and fuzz-driven** techniques that complete in under 3 minutes.

## 65.3 Detailed Mechanics of the Per-Commit Hunt
When a commit modifies a CEP-0, HPC-0, or RCS-0 component, the CI pipeline automatically spawns the `cep_hunt` daemon. The hunt consists of three mechanical phases.

### 65.3.1 Phase 1: Diff-Targeted Grammar-Aware Fuzzing
The fuzzer does not perform dumb byte-mutation. It uses a custom mutator that understands the structural invariants of the IR, AST, or binary format.
1. **Target Extraction:** The CI parses the `git diff` and identifies the exact functions modified.
2. **Harness Generation:** A targeted harness is dynamically linked that bypasses the parser and injects data directly into the modified function.
3. **Grammar Mutation:** The fuzzer mutates the inputs using grammar rules (e.g., preserving opcode boundaries, maintaining valid IR use-def chains).
4. **Quota:** The modified functions must be fuzzed for a minimum of **100,000 executions** (or 60 seconds of wall-clock time, whichever is higher).

### 65.3.2 Phase 2: Differential Execution
The fuzzer's corpus is saved. The CI then builds the `HEAD` (new) binary and the `HEAD~1` (baseline) binary.
1. **Corpus Replay:** Both binaries are fed the exact same 10,000 complex inputs (40% worst-case, 40% adversarial, 20% happy-path).
2. **Bitwise/Semantic Diff:** The outputs are compared. If the new binary produces a different output, crashes, or triggers a sanitizer failure that the baseline did not, it is a **divergence**.
3. **Quota:** 10,000 differential executions. Divergences must be exactly 0 (unless explicitly waived as an intentional semantic change).

### 65.3.3 Phase 3: Cold-Path Mutation Testing
To prove the fast path correctly handles the fallout of cold-path validation failures, the CI injects faults.
1. **Mutation:** The build system injects **50 targeted mutations** (e.g., flipped bounds, off-by-one, null pointers) into the surrounding cold-path validation code.
2. **Observation:** The fast path is executed against these mutated cold paths.
3. **Quota:** The fast path must gracefully evacuate to the error handler or return a status code in 100% of the mutations. If it triggers Undefined Behavior, the hunt fails.

## 65.4 The Hunt Receipt and Cryptographic Provenance
The CI runner generates a **Hunt Receipt**. This receipt is not a simple text file; it is a cryptographically signed JSON manifest proving the hunt occurred.

### 65.4.1 Receipt Structure
```json
{
  "receipt_id": "uuid-v4",
  "commit_hash": "abc123def",
  "baseline_hash": "987654321",
  "ci_runner_id": "runner-04",
  "signature": "ed25519_signature_from_ci_private_key",
  "targets": [
    {
      "file": "hot/decoder/opcode_decoder.cpp",
      "function": "decode_opcode",
      "fuzz_executions": 154000,
      "diff_inputs": 10000,
      "divergences": 0,
      "mutations_survived": 50,
      "duration_ms": 42000
    }
  ],
  "timestamp": "2026-11-12T14:32:00Z"
}
```

### 65.4.2 Provenance
The receipt is signed by the CI runner's private key. The repository contains the corresponding public key in `.cep/keys/ci_runner.pub`. This prevents developers from manually editing the JSON to fake the execution counts.

## 65.5 Mechanical Enforcement: `cep_lint`
The linter (`cep_lint`) is the enforcer. It does not trust the developer's word. It demands the Hunt Receipt.

### Reserved rule CEP-LINT-HUNT-RECEIPT
**Severity 0. Check: `commit_hunt_manifest`.**
When invoked with `--verify-hunt`, the linter performs the following mechanical steps:
1. Parses the `git diff` to identify all modified functions in CEP-0/HPC-0/RCS-0 files.
2. Locates the Hunt Receipt JSON in the commit artifacts.
3. **Verifies the cryptographic signature** using the trusted public key.
4. Cross-references the modified functions against the `targets` array in the receipt.
5. Checks that `fuzz_executions >= 100,000` and `diff_inputs >= 10,000`.
6. Checks that `divergences == 0`.

If *any* of these checks fail, `cep_lint` exits with code 1 and emits the Yell Protocol.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.## 65.6 The "Yell at You" Protocol
When `cep_lint` detects a missing, insufficient, or tampered hunt receipt, it does not silently fail. It yells. The CI output must be unambiguous and aggressive.

**Example CI Output:**
```text
[CEP-LINT] SEVERITY 0: BLOODHOUND PROTOCOL VIOLATION
[CEP-LINT] You modified `hot/decoder/opcode_decoder.cpp`.
[CEP-LINT] You did NOT provide a cryptographically signed Hunt Receipt.
[CEP-LINT] You did NOT fuzz the diff.
[CEP-LINT] You are attempting to merge un-hunted, un-proven code into the mainline.
[CEP-LINT] This is a Severity 0 defect. The merge is BLOCKED.
[CEP-LINT] Run `tools/cep_hunt --diff HEAD~1` and attach the signed receipt.
[CEP-LINT] EXTERMINATE THE COMMIT.
```

## 65.7 The Integrity Mandate: NEVER FAKE EVIDENCE OR WAIVERS
This is the most critical rule in this chapter. 

> **NEVER FAKE WAIVERS, RECEIPTS, OR EVIDENCE.**
> **Falsifying a hunt receipt, forging a waiver signature, or manipulating benchmark evidence is not a coding defect. It is a catastrophic integrity breach.**

If you attempt to fake a waiver, bypass the linter, or forge a hunt receipt:
1. **You are immediately banned from the project.**
2. **You are blacklisted from all affiliated repositories, organizations, and partner projects.**
3. **Maintainers of external projects are formally notified of your integrity failure.**

There are no appeals. There are no emergency waivers for integrity breaches. A developer who lies about evidence is a security liability that cannot be mitigated by code review.

### 65.7.1 Linter Detection of Tampering
Because the Hunt Receipt is cryptographically signed by the CI runner, any manual edit to the JSON (e.g., changing `"fuzz_executions": 100` to `"fuzz_executions": 100000"`) will break the signature. 
If `cep_lint` detects a broken signature, it does not just fail the build; it triggers an **Integrity Breach Extermination**.

## 65.8 Extermination Examples (The Bloodhound Protocol)

### Example 1: The "I Ran the Unit Tests" Defense
**Violation:** Developer modifies a hot loop. CI runs 50 unit tests. They pass. Developer merges.
**Response:**
```text
EXTERMINATE
Reason: Unit tests are not a bug hunt. No cryptographically signed Hunt Receipt provided.
Rule: CEP&CC 65.5
Action: Revert commit. Force developer to run `cep_hunt` and attach receipt.
```

### Example 2: The SMT Timeout Trap
**Violation:** Developer adds a Z3 script to the per-commit CI to "prove" the loop is safe. The CI hangs for 45 minutes and times out.
**Response:**
```text
EXTERMINATE
Reason: SMT solvers are banned for per-commit gates (65.2). They cause CI starvation.
Rule: CEP&CC 65.2
Action: Remove Z3 script from per-commit gate. Replace with 60-second diff-fuzz.
```

### Example 3: Faking the Hunt Receipt (Integrity Breach)
**Violation:** Developer manually edits `.cep/hunt_receipts/abc123.json` to claim 1,000,000 fuzz executions, but the CI hash-check proves the fuzzer only ran for 2 seconds. The signature is invalid.
**Response:**
```text
EXTERMINATE (INTEGRITY BREACH)
Reason: Falsification of hunt evidence. The cryptographic signature is invalid.
Rule: CEP&CC 65.7 (The Integrity Mandate)
Action: Revert commit. IMMEDIATELY BAN THE DEVELOPER. BLACKLIST FROM ALL PROJECTS. 
        NOTIFY EXTERNAL MAINTAINERS. Falsified evidence is a career-ending integrity failure.
```

### Example 4: Faking a Waiver (Integrity Breach)
**Violation:** Developer needs to merge a hot-path allocation. They forge a signature on a `.cep/waivers/` YAML file to make it look like the security and performance leads approved it.
**Response:**
```text
EXTERMINATE (INTEGRITY BREACH)
Reason: Forged waiver signature. 
Rule: CEP&CC 65.7 (The Integrity Mandate) / 34.7
Action: Revert commit. IMMEDIATELY BAN THE DEVELOPER. BLACKLIST FROM ALL PROJECTS.
        Never fake a waiver. It will get you banned and notified on other projects.
```

## 65.9 Summary of the Bloodhound Protocol
The Bloodhound Protocol ensures that no un-hunted code ever reaches the mainline. Its core tenets are:

1. **Mandatory Diff-Targeted Hunting:** Every commit modifying critical code must be fuzzed (100k+ executions), differentially executed (10k+ inputs), and mutation-tested (50 faults).
2. **No SMT in Per-Commit Gates:** SMT solvers are too slow for CI. We use fast, grammar-aware fuzzing and differential execution instead.
3. **Cryptographic Provenance:** The CI runner generates a cryptographically signed Hunt Receipt. The linter verifies this signature and the quotas mechanically.
4. **Aggressive Enforcement:** If the receipt is missing or insufficient, `cep_lint` blocks the merge and yells at the developer.
5. **The Integrity Mandate:** **NEVER FAKE WAIVERS OR RECEIPTS.** Falsifying evidence or forging signatures is a catastrophic integrity breach resulting in immediate banning, blacklisting, and notification to external projects. There are zero exceptions.

---

# 66. Common Mistakes and The War on Silent Failure (The Inquisition Protocol)

This chapter catalogs the most frequent, insidious, and destructive mistakes made by developers. These are not mere style violations; they are the exact mechanisms by which systems silently corrupt data, hide performance regressions, and introduce catastrophic security vulnerabilities. 

CEP&CC does not forgive these mistakes. It hunts them. The compiler will silently truncate. The compiler will silently wrap. The compiler will silently fall back to slow paths. You must explicitly forbid the compiler from lying to you.

Where this chapter conflicts with general programming habits, general programming habits lose.

---

## 66.1 The Prime Directive: Silence is a Defect

> **If a mistake is silent, it is a Severity 0 defect.**
> **Silent truncation is data corruption.**
> **Silent fallback is a performance lie.**
> **Forgotten wrapping is a security breach.**
> **Ignored error codes are a trust boundary violation.**
> **You do not get to hide the failure of your code behind the compiler's default behavior.**

---

## 66.2 Silent Truncation and Narrowing

### 66.2.1 The Mandate
All narrowing conversions must be explicit, checked, or mathematically proven safe. The compiler's default behavior is to silently drop the high-order bits. This is not a "feature"; it is data corruption.

### 66.2.2 Banned Patterns
- Assigning a wider integer to a narrower integer without an explicit cast and a bounds check.
- Assigning a `double` to a `float` without an explicit cast and range check.
- Converting a `size_t` to an `int` or `uint32_t` without verifying it fits.
- Using C-style casts `(uint32_t)x` or `static_cast` merely to silence a compiler warning without proving the value actually fits in the target type.

### 66.2.3 Extermination Examples

**Violation:**
```cpp
uint64_t file_size = get_file_size();
uint32_t buffer_size = file_size; // Silent truncation!
```
**Response:**
```text
EXTERMINATE
Reason: Silent truncation of 64-bit file size to 32-bit buffer size. If file > 4GB, buffer_size wraps, causing a heap buffer overflow in the subsequent allocation.
Rule: CEP&CC 66.2.1 / 22.6
Action: Use std::cmp_greater to check bounds, or explicit static_cast with a documented invariant and a debug assert.
```

---

## 66.3 Silent Fallbacks and Hidden Degradation

### 66.3.1 The Mandate
If a fast path, an optimized algorithm, or a hardware-specific instruction fails, the fallback must be explicit, documented, and measured. A silent fallback hides a performance regression and often hides a correctness bug.

### 66.3.2 Banned Patterns
- Silently falling back from a SIMD vectorized loop to a scalar loop without incrementing a fallback counter.
- Silently falling back from a lock-free data structure to a mutex-protected one without logging the contention.
- Catching an exception or error code and silently returning a default "zero" or "empty" value without propagating the error or logging the degradation.
- Using a generic, slow implementation because the specialized one failed to compile or run, without updating the `CEP:COST` or `CEP:STATUS`.

### 66.3.3 Extermination Examples

**Violation:**
```cpp
if (!try_avx2_path(data)) {
    // Silently falls back to scalar. No counter, no log, no cost update.
    return scalar_path(data); 
}
```
**Response:**
```text
EXTERMINATE
Reason: Silent fallback. The CEP:COST claim is now a lie because the scalar path is 10x slower. The system is hiding a performance regression from the monitoring telemetry.
Rule: CEP&CC 66.3.1 / 23.2
Action: Increment a fallback metric. Document the fallback cost in CEP:FALLBACK-COST. If the fallback is triggered in production, it must be visible in telemetry.
```

---

## 66.4 Forgotten Wrapping (Overflow, Bounds, and Error Codes)

### 66.4.1 The Mandate
Every arithmetic operation on bounded types must be wrapped in checked arithmetic or proven safe. Every fallible function must have its result checked. Ignoring an error code is a security vulnerability.

### 66.4.2 Banned Patterns
- `a + b`, `a * b`, `index + offset` without overflow checks or explicit wrapping semantics.
- Calling a function that returns `std::expected`, `Result`, or an error code, and ignoring the return value (the "Happy Path Delusion").
- Forgetting to wrap an array index calculation, leading to out-of-bounds access.
- Assuming a loop counter will not overflow (e.g., `for (uint8_t i = 0; i < 300; ++i)`).

### 66.4.3 Extermination Examples

**Violation:**
```cpp
size_t total = header_size + payload_size; // Forgotten wrapping!
memcpy(buffer, payload, payload_size);
```
**Response:**
```text
EXTERMINATE
Reason: Forgotten integer overflow wrapping. If header_size + payload_size > SIZE_MAX, total wraps to a small number, causing a heap buffer overflow in memcpy.
Rule: CEP&CC 66.4.1 / 22.6
Action: Use std::add_overflow or a checked addition helper. Abort or return error on overflow.
```

**Violation:**
```cpp
auto result = validate_packet(data);
// Forgot to check result!
process_packet(data);
```
**Response:**
```text
EXTERMINATE
Reason: Ignored error code. The validation might have failed, but the code proceeds anyway. This is a trust boundary violation.
Rule: CEP&CC 66.4.1 / 22.5
Action: Check the result. If error, evacuate to cold path.
```

---

## 66.5 Implicit Conversions and Type Coercion

### 66.5.1 The Mandate
The compiler's implicit type promotions are a source of silent bugs. Signed/unsigned mixing, boolean-to-integer coercion, and floating-point promotions must be banned in hot paths.

### 66.5.2 Banned Patterns
- Comparing a signed integer with an unsigned integer (e.g., `int i < vec.size()`).
- Passing a `bool` to a function expecting an `int` or `uint32_t`.
- Implicit conversion from `float` to `double` in hot loops (causes hidden register pressure and conversion instructions).

### 66.5.3 Extermination Examples

**Violation:**
```cpp
for (int i = 0; i < container.size(); ++i) // Signed/unsigned mismatch!
```
**Response:**
```text
EXTERMINATE
Reason: Implicit conversion from unsigned size_t to signed int. If size() > INT_MAX, i becomes negative, causing an infinite loop or OOB access.
Rule: CEP&CC 66.5.1 / 14.4
Action: Use std::size_t for i, or explicitly cast with a bounds check.
```

---

## 66.6 Forgotten Validation at Trust Boundaries

### 66.6.1 The Mandate
Data crossing a trust boundary (FFI, network, file, user input) must be validated. Assuming "the caller already checked it" is a fatal flaw. The Validation Airlock (Chapter 64) is not optional.

### 66.6.2 Banned Patterns
- Accepting a raw pointer and a length from an FFI caller without checking for null and bounds.
- Parsing a string from a config file without checking for valid encoding or length limits.
- Passing an unvalidated enum value from a network packet into a `switch` statement without a `default` case that handles the invalid state.

### 66.6.3 Extermination Examples

**Violation:**
```cpp
extern "C" void process_data(uint8_t* data, size_t len) {
    // Forgot to check if data is null or len is 0!
    hot_path(data, len);
}
```
**Response:**
```text
EXTERMINATE
Reason: FFI boundary without validation. A malicious or buggy caller can pass null or a massive len, causing a crash or OOB read.
Rule: CEP&CC 66.6.1 / 22.8
Action: Add null check, length bound check, and alignment check at the FFI airlock.
```

---

## 66.7 Forgotten Resource Cleanup and Leaks

### 66.7.1 The Mandate
Every acquired resource must have a deterministic release path. Early returns, error paths, and exception unwinding must not leak memory, locks, or file descriptors.

### 66.7.2 Banned Patterns
- Manual `malloc`/`free` or `new`/`delete` without RAII wrappers.
- Acquiring a mutex and returning early on error without releasing it.
- Opening a file descriptor and forgetting to close it in the error path.

### 66.7.3 Extermination Examples

**Violation:**
```cpp
void process() {
    lock.acquire();
    if (error_condition) return; // Forgot to release lock!
    lock.release();
}
```
**Response:**
```text
EXTERMINATE
Reason: Forgotten resource cleanup. Early return leaks the lock, causing a deadlock.
Rule: CEP&CC 66.7.1 / 40.3
Action: Use RAII (std::lock_guard or custom scope guard).
```

---

## 66.8 Forgotten Target and Environment Assumptions

### 66.8.1 The Mandate
You cannot assume the hardware. Endianness, alignment, pointer size, and cache line size must be queried from the target configuration, not hard-coded.

### 66.8.2 Banned Patterns
- Hard-coding `64` for cache line size.
- Assuming `sizeof(void*) == 8`.
- Assuming little-endian byte order without a `static_assert` or target check.
- Assuming a pointer is aligned without checking.

### 66.8.3 Extermination Examples

**Violation:**
```cpp
uint32_t val = *reinterpret_cast<uint32_t*>(ptr); // Assumes alignment!
```
**Response:**
```text
EXTERMINATE
Reason: Forgotten alignment assumption. If ptr is not 4-byte aligned, this is Undefined Behavior on ARM/RISC-V and causes a hardware fault.
Rule: CEP&CC 66.8.1 / 8.40
Action: Use std::memcpy for unaligned access, or prove alignment via the Validation Airlock.
```

---

## 66.9 The Copy-Paste Disease (Stale Claims and Uninitialized State)

### 66.9.1 The Mandate
A `CEP:COST` or `CEP:EVIDENCE` comment that no longer matches the code is a lie. Copy-pasting comments from other functions is a Severity 1 defect. Furthermore, relying on zero-initialization when the zero-state is invalid is a logic bomb.

### 66.9.2 Banned Patterns
- Copy-pasting a `CEP:COST: 3 cycles` comment into a new function that actually takes 15 cycles.
- Forgetting to update the `CEP:EVIDENCE` artifact ID when the benchmark changes.
- Leaving a struct partially uninitialized and assuming the "rest is zero".
- Using `= {}` to zero-initialize a state machine where `0` is not a valid state.

### 66.9.3 Extermination Examples

**Violation:**
```cpp
// CEP:COST: 1 cycle/element. (Copied from another function, actual cost is 4 cycles).
```
**Response:**
```text
FAIL
Reason: Stale/False performance claim. The evidence does not match the code.
Rule: CEP&CC 66.9.1 / Law 8
Action: Measure the actual cost, update the comment, and attach the correct artifact.
```

---

## 66.10 The Inquisition Checklist

A code review is not complete until the Inquisition Checklist is satisfied. The reviewer must actively hunt for these specific mistakes. If any of these are found, the code is **exterminated**.

- [ ] **No silent truncation:** All narrowing is explicit, checked, and proven safe.
- [ ] **No silent fallbacks:** All fallbacks are measured, logged, and documented.
- [ ] **No forgotten wrapping:** All arithmetic is checked or proven safe; no overflow bugs.
- [ ] **No ignored error codes:** All fallible functions are checked; no "Happy Path" delusions.
- [ ] **No implicit type conversions:** All types are explicit; no signed/unsigned mixing.
- [ ] **No forgotten validation:** Trust boundaries are sealed with a Validation Airlock.
- [ ] **No forgotten resource cleanup:** RAII is used everywhere; no leaked locks or memory.
- [ ] **No hard-coded target assumptions:** Endianness, alignment, and sizes are queried.
- [ ] **No stale or copy-pasted claims:** CEP comments match the actual code and evidence.
- [ ] **No uninitialized state:** All state is explicitly initialized to a valid state.

---

## 66.11 Final Inquisition Clause

> **The compiler is not your friend.**
> **The compiler will silently truncate your integers.**
> **The compiler will silently wrap your pointers.**
> **The compiler will silently fall back to slow, unoptimized code.**
> **The compiler will silently ignore your errors.**

If you do not explicitly forbid the compiler from lying to you, it will lie. 
If you do not check the bounds, it will crash. 
If you do not measure the fallback, it will hide the regression.

Hunt the silence. Exterminate the hidden failure. Or do not claim your code is compliant.

---

# 67. HUNTER: Deep Semantic Static Analysis

HUNTER is the mandatory, deep semantic static analysis engine for CEP&CC. It is not a linter. It is not a generic static analyzer. It is a contract-discharging, reachability-proving, bounded-symbolic hunting engine designed to mechanically exterminate the silent failures, hidden costs, and assumption violations defined in Chapter 66.

Generic tools (Coverity, Clang Static Analyzer, SonarQube) are insufficient. They produce false positives, ignore hardware reality, and are blind to domain-specific CEP contracts. HUNTER is built specifically to enforce CEP&CC.

## 67.1 HUNTER Architecture
HUNTER operates on a unified, flat, arena-allocated Intermediate Representation (IR) mandated by Chapter 52. It does not analyze pointer-chasing ASTs. It analyzes the exact same cache-friendly, string-interned IR that the compiler uses.

HUNTER consists of three specialized engines:

### 67.1.1 Engine A: Abstract Interpretation (Whole-Program Sweep)
- **Purpose:** Fast, whole-program analysis to find range violations, aliasing bugs, and uninitialized states.
- **Mechanic:** Tracks abstract values (e.g., `x ∈ [0, 100]`, `ptr is 16-byte aligned`) and propagates them through the flat Control Flow Graph (CFG).
- **Hunt:** Specifically targets **Silent Truncation** and **Integer Overflow** (Chapter 66.2, 66.4) by mathematically proving that a narrowed value cannot exceed the target type’s bounds.

### 67.1.2 Engine B: Bounded Symbolic Execution (Deep Logic Hunt)
- **Purpose:** Finds complex, path-dependent logic bugs (e.g., state-machine deadlocks, FFI misuse) that abstract interpretation misses.
- **Mechanic:** Unrolls loops up to $K$ times and limits path depth. Uses a lightweight, highly optimized SAT solver with a strict **5-second timeout per path**.
- **Hunt:** Targets **Validation Airlock Bypasses** (Chapter 64.2). It symbolically executes the cold-path airlock, extracts the exact post-conditions of the "success" return, and mathematically proves whether those post-conditions strictly satisfy the `CEP:ASSUMES` of the fast path. If there is a gap, it flags an **Airlock Gap Defect**.

### 67.1.3 Engine C: Call-Graph Reachability (Hidden Cost Prover)
- **Purpose:** Proves the *absence* of forbidden behaviors in CEP-0/HPC-0/RCS-0 code.
- **Mechanic:** Builds a precise, interprocedural call graph. Identifies all "tainted" sinks (e.g., `malloc`, `new`, `std::mutex::lock`, `syscall`, `std::vector::push_back`). Performs reverse reachability analysis from these sinks.
- **Hunt:** If a CEP-0 function is in the reachable set of any tainted sink, it is a **Severity 0 defect**. This mechanically proves **No Hidden Cost** (Law 1).

## 67.2 HUNTER-Specific Hunts
HUNTER is explicitly tuned to enforce CEP&CC rules that generic tools ignore:

1. **The Airlock Discharge Proof:** Verifies $Post_{airlock} \implies Pre_{fast\_path}$. If the cold path allows an 8192-byte input but the hot path assumes $\le 4096$, HUNTER flags an Airlock Gap.
2. **The Silent Fallback Detector:** Tracks control flow. If a function claims `CEP:OPTIMAL: target-optimal` but contains a branch to a secondary implementation lacking a corresponding metric increment or `CEP:FALLBACK-COST` annotation, it flags a Silent Fallback Defect.
3. **The Determinism Enforcer:** Maintains a list of nondeterministic APIs (e.g., `std::unordered_map` iteration, pointer-address hashing). If reachable from HPC-0/CEP-0, it flags a Determinism Violation.
4. **The FFI Boundary Airlock:** Identifies all FFI entry points. Verifies that *every* pointer and length parameter is validated against null, bounds, and alignment *before* any internal API is called.

## 67.3 CI Mechanics and the HUNTER Receipt
To comply with the Bloodhound Protocol (Chapter 65), HUNTER must run in under 3 minutes per commit and produce cryptographic proof of its execution.

1. **Incremental & Content-Addressable Caching:** Uses the CAS protocol (Chapter 53.4). Hashes the source file, included headers, and compiler flags. Reuses abstract state and call-graph reachability data if unchanged.
2. **Diff-Targeted Execution:** Parses the `git diff`. Identifies modified functions. Re-runs Engine B (Bounded Symbolic) only on modified functions and their immediate callees. Engines A and C are updated incrementally.
3. **The HUNTER Receipt:** Upon completion, HUNTER generates a JSON receipt, cryptographically signed by the CI runner:
   ```json
   {
     "engine": "HUNTER",
     "functions_analyzed": ["cep::hot::decode_opcode"],
     "airlock_discharges_passed": 14,
     "hidden_cost_proofs": 1,
     "symbolic_paths_explored": 412,
     "unproven_paths": 0,
     "signature": "ed25519_ci_signature"
   }
   ```
   `cep_lint` verifies this receipt. If the receipt is missing, or if `unproven_paths > 0` without a waiver, the merge is blocked.

## 67.4 Handling "Unproven" Code
In generic static analysis, if the tool cannot prove a bug, it stays silent. In CEP&CC, **silence is a defect**.

If HUNTER's Bounded Symbolic Execution engine hits a complex loop and times out (> 5 seconds), it marks the path as **UNPROVEN**. 
- An unproven path in a CEP-0, HPC-0, or RCS-0 function is a **Severity 1 defect**.
- The developer must either:
  1. Add a stronger `CEP:ASSUMES` or loop invariant to help HUNTER.
  2. Refactor the code to be mathematically simpler.
  3. Request an emergency waiver (requiring manual review and formal proof outside the per-commit gate).

## 67.5 HUNTER Integration with `cep_lint`
HUNTER is invoked automatically by `cep_lint` during the CI gate. 

### Reserved rule CEP-LINT-HUNTER-RECEIPT
**Severity 0. Check: `hunter_manifest`.**
When invoked, `cep_lint` performs the following mechanical steps:
1. Parses the `git diff` to identify all modified functions in CEP-0/HPC-0/RCS-0 files.
2. Locates the HUNTER Receipt JSON in the commit artifacts.
3. Verifies the cryptographic signature using the trusted public key.
4. Cross-references the modified functions against the `functions_analyzed` array in the receipt.
5. Checks that `unproven_paths == 0`.

If any check fails, `cep_lint` exits with code 1 and blocks the merge.


**Reservation.** This rule is documented design for the expanded program, not yet a mechanically configured check: the operative 50.3 registry is the configured rule set in `.cep/cep_lint.json`, and the document-synchronization gate compares that registry against the `### Rule` headings only. The implementation is owned by ticket CEP-1072; until it lands, this heading is registered as reserved and the rule cannot fire.---

**Extermination Example:**
**Violation:** A developer adds a bounds check in a cold path but forgets to update the `CEP:ASSUMES` in the hot path, leaving a 1-byte gap where an overflow could occur.
**HUNTER Response:**
```text
EXTERMINATE
Engine: HUNTER (Bounded Symbolic Execution)
Reason: Airlock Gap Defect. Cold path post-condition (len <= 4096) does not imply hot path pre-condition (len <= 4095).
Rule: CEP&CC 67.2.1 / 64.2.1
Action: Tighten the cold path validation or prove the hot path assumption mathematically.
```

HUNTER does not guess. HUNTER does not tolerate silent assumptions. HUNTER proves or it blocks.
---
# HUNTER / ENGINE B
## B.0 Verdict contract

Engine B answers **obligations**, not "finds bugs." An obligation is a tuple:

```
O = (site_id, predicate P, precondition context Q, depth budget K)
```

produced by:
- airlock discharge (`Post_airlock ⇒ Pre_fast`),
- narrowing/overflow proof obligations (Ch. 66.2, 66.4),
- alignment / lifetime / initialization obligations,
- FFI validation obligations (66.6),
- `CEP:ASSUMES` discharge (Law 3).

Verdict domain is exactly three values:

| Verdict | Meaning | Gate effect |
|---|---|---|
| `PROVEN` | `Q ∧ ¬P` unsatisfiable within depth K, certificate produced | pass |
| `VIOLATED` | nonempty **canonical** counterexample set | Severity 0 |
| `UNPROVEN` | logical budget exhausted, or abstraction gap | Severity 1, blocks |

`UNKNOWN` from any internal decision procedure maps to `UNPROVEN`. **Never** to `PROVEN`. Treating a solver timeout as a proof is a Severity 0 integrity defect, not a bug.

Reconciliation with 65.2: Engine B is not "an SMT solver in the per-commit gate." It is a native bounded executor with its own word-level propagators and an incremental SAT core, budgeted in **deterministic work units**, with no external solver on the critical path. External SMT (Ch. 54) is release-qualification only.

---

## B.1 Determinism model: three zones

Parallelism and determinism are only compatible if you partition the engine by *what nondeterminism is allowed to touch*.

**Zone D (deterministic, verdict-bearing).** Everything that can change the verdict, the counterexample set, or the receipt content:
- obligation enumeration and ordering,
- cube partitioning,
- decision variable order and phase,
- loop unroll bounds, pruning decisions, subsumption admissions,
- canonicalization and dedup,
- budget accounting.

All Zone D inputs are derived from **content hashes and stable structural IDs**, never from timing, pointer values, thread ID, or arrival order.

**Zone S (speed-only).** Thread count, work stealing, clause import timing, cache warmth, prefetch depth, SIMD width. Zone S may change wall-clock and work-unit *distribution*, never the Zone D result. Enforced mechanically: **heuristic isolation** — no cross-worker activity counters (VSIDS bumps, LBD scores) may flow into a Zone D decision. Workers may share *sound derived facts* (units, summaries, proven lemmas), never heuristic state. Rationale: heuristic contamination makes budget exhaustion machine-dependent, which makes `UNPROVEN` nondeterministic, which makes the gate nondeterministic.

**Zone T (telemetry).** Wall-clock, IPC, cache misses. Excluded from the hashed receipt body; reported separately and gated as ranges.

Consequence: `verdict(O)` and `cex_set(O)` are pure functions of `(IR hash, contract hash, config hash, engine version)`. Two runs on 8 cores and 128 cores produce byte-identical verdicts and byte-identical canonical counterexample ledgers. This is testable and must be a CI gate (determinism differential: 1-thread vs N-thread replay).

---

## B.2 Data layout

No pointers in the hot representation. Everything is `u32` handles into flat arenas.

**Terms.** Hash-consed DAG, 16-byte node records, SoA:

```
kind: u8   flags: u8   arity: u16
operand[4]: u32        // inline; arity > 4 → side array index
aux: u32               // bitwidth, constant pool index, etc.
```

- Identity across workers = **64-bit structural Merkle hash** of `(kind, aux, operand hashes)`. Content-derived, therefore deterministic.
- Identity within a worker = `u32` local handle (dense, arena index). Local handles are *not* stable across workers or runs; they never escape into Zone D output.
- Hash-consing table: open addressing, linear probing, power-of-two capacity, `folly`-style tag bytes for SIMD probe (16 tags per cache line, one `pcmpeqb`).
- **Batched interning:** lookups are issued in groups of `kProbeBatch` with software-pipelined prefetch (hash → prefetch bucket → probe previous). This is the single highest-leverage optimization in the engine; term interning is a pointer-chase-bound workload and batching converts it to a bandwidth-bound one.

**Path conditions.** Persistent chunked trail of assumption literals. Fork = copy the tail chunk only (`O(chunk)`), share the immutable spine by arena epoch, no refcount atomics. Push/pop = trail truncation, no clause retraction, no relearning.

**Clause DB.** Contiguous, watched literals as `u32` indices, 32-byte aligned, arena-allocated in `kClauseChunkBytes` blocks on huge pages. Learned clauses live in per-worker tiers; export tier is immutable and epoch-reclaimed.

**Symbolic store.** SSA-renamed flat map keyed by `(base_id, version)`; versioned arrays for memory with lazy `select/store` chains. No `std::map`, no `std::string`, names are interned `u32` (53.2.2).

**Per-worker state** is `alignas(cep::target::cache_line_bytes)`, NUMA first-touch allocated, no mutable shared cache line anywhere (53.5.4).

---

## B.3 Search architecture

**B.3.1 Obligation graph, not path enumeration.** Paths are not enumerated blindly. Engine B runs a *directed* search over the obligation graph:

1. Engine C supplies the reachable call graph and the tainted-sink set.
2. Engine A supplies cheap proven domains (intervals, congruences, alignment, non-null).
3. Engine B computes, per obligation, a CFG distance-to-target metric and searches shortest-distance-first with a deterministic radix heap keyed by `(obligation_priority, cfg_distance, depth, stable_state_id)`.

**B.3.2 Compositional summaries.** Functions are summarized bottom-up in reverse topological order over the call graph, SCC-aware. A summary is:

```
Summary(f) = { (precondition_partition_i, symbolic_post_i, side_effect_footprint_i) }
```

keyed by `hash(f_ir, contract, callee_summary_hashes, config)`. Summaries are reused across call sites and across commits (B.8). This is what makes the engine scale: interprocedural symbolic execution is exponential without summaries and roughly linear in call sites with them.

Recursion: SCCs get bounded unrolling with an explicit `kRecursionDepth` and a mandatory `UNPROVEN` verdict if the bound is load-bearing. No silent truncation of the recursion (66.2).

**B.3.3 Sound pruning only.** A path may be pruned only by a fact carrying a **proof tag**:
- Engine A abstract domain result marked `PROVEN`,
- an Engine B derived unit with a derivation record,
- an FV chapter lemma (Ch. 54) with zero `sorry`.

Unproven invariants, profile hints, and "this probably can't happen" may reorder the search. They may never prune. Pruning on an unproven invariant is a Severity 0 unsoundness defect — it is exactly the mechanism by which static analyzers silently lose bugs.

**B.3.4 Subsumption and merging.** Two-tier:
- cheap: syntactic store equality + interval containment (SIMD bitset test);
- exact: incremental implication query `state_a ⇒ state_b` under the current assumption stack, budgeted.

State merging at join points uses `ITE` only when the merged term DAG grows by less than `kMergeGrowthPct`; otherwise states stay split. Merging is a Zone D decision, so its trigger is a structural threshold, not a timing one.

**B.3.5 Loops.** In order of preference:
1. proven invariant from Engine A / FV → summarize, no unrolling;
2. affine recurrence acceleration → closed form (Presburger-decidable fragment);
3. bounded unroll `kLoopUnroll` with an explicit completeness statement;
4. `UNPROVEN` with the loop identified as the abstraction gap.

Every `VIOLATED` verdict from an unrolled loop must state whether the witness is reachable at the real bound or only at the unrolled bound. A witness that exists only because `K` truncated the loop is not a bug report; it is an artifact, and reporting it as a bug is a false positive that will get the engine ignored.

---

## B.4 Incremental solver core

**B.4.1 One persistent context per worker.** No solver restarts. The path condition lives as an assumption-literal stack over a shared prefix trie; sibling paths share learned clauses for free.

**B.4.2 Word-level before bit-level.** Lazy bit-blasting:
- tier 0: interval + congruence propagation over bitvector terms (cheap, SIMD-batched over 8 terms);
- tier 1: word-level rewriting, structural hashing, constant folding, `select/store` algebra;
- tier 2: bit-blast to AIG, structural-hash + SAT-sweep, then incremental CDCL.

Most airlock discharge obligations die at tier 0/1. Bit-blasting every query is the classic performance mistake: it throws away the word-level structure that makes the query trivial.

**B.4.3 Incremental invariants.**
- decision order: static, derived from canonical structural hash (Zone D);
- phase: canonical, `0` first (needed for lex-min in B.6);
- restarts: deterministic Luby sequence indexed by conflict count, not by time;
- clause deletion: deterministic, ordered by `(LBD, size, stable_clause_hash)` — never by activity that crossed a worker boundary.

**B.4.4 Persistent lemma cache.** Learned units and small implied clauses are exported to a content-addressed lemma store keyed by the canonical hash of their support set. Import is sound because a lemma is implied by its support; provenance is tracked so a lemma is only reused when its support hash is present in the current constraint set. Audit mode requires a DRAT derivation for every imported lemma.

---

## B.5 Parallelism

Four levels, all deterministic-partition, **no portfolio racing**.

| Level | Unit | Partition | Determinism mechanism |
|---|---|---|---|
| 1 | obligation | static by `obligation_id`, then work-steal | verdict is per-obligation, order-free |
| 2 | path / subtree | fork on canonical branch literal | trail fork, shared spine |
| 3 | hard query | **cube-and-conquer** | deterministic cubing on canonical decision vars |
| 4 | inner loop | SIMD | data-parallel, no ordering |

**Cube-and-conquer, not portfolios.** A hard obligation is split by a deterministic lookahead cubing procedure into `kCubeTarget` cubes over canonical variables. Cubes are disjoint and covering by construction, so the union of results is complete regardless of scheduling. Portfolios (race N heuristics, take the first answer) are banned: the winner depends on machine load, which makes budget exhaustion — and therefore `UNPROVEN` — nondeterministic.

**Work stealing.** Chase-Lev deques, `u32` task descriptors, lock-free, cache-line padded. Stealing affects only Zone S. Results are admitted at deterministic join barriers ordered by `stable_state_id`.

**Shared immutable term store.** Lock-free append with content-derived slots; reclamation by epoch, never by reference counting (9.33, 53.5.2).

**SIMD.** Watched-literal scanning, tag-byte hash probing, interval-domain intersection over 8 lanes, support-set bitset ops, symmetry-orbit computation. All Zone S or pure-functional Zone D.

**No idle cores** (53.6.2): if the obligation queue is empty but cubes remain, workers steal cubes. If both are empty, the engine is at a join barrier and the remaining work is inherently sequential — that must be measured and reported, not hidden.

---

## B.6 The counterexample quotient

This is the core requirement: **mathematically equivalent counterexamples collapse to one representative.** Deduplicating models is the wrong move; models are infinite and cheap to perturb. We quotient **violation conditions**, then pick a canonical model of each class.

**B.6.1 Definition.** A raw counterexample is `(site, path condition Φ, model M)`. Define its **violation core**:

```
VC(cex) = slice(Φ ∧ ¬P, cone_of_influence(P))
```

i.e. program-slice backward from the violated predicate, drop every constraint not in its cone of influence, drop don't-care inputs. Two counterexamples are **equivalent** iff their violation cores are logically equivalent over a canonically ordered input signature:

```
cex_a ≡ cex_b  ⟺  ⊨ VC_a ↔ VC_b   (after canonical renaming)
```

This identifies: α-renaming, irrelevant input variation, path variation reaching the same root cause, lane/thread/iteration symmetry, and affine reindexing — all without special-casing any of them.

**B.6.2 Canonicalization pipeline.** Six stages, each sound (never merges nonequivalent things):

1. **Cone-of-influence slice.** Remove constraints outside the violated predicate's dependency cone. Kills the "same bug, different unrelated input fields" duplicate class outright.
2. **Support minimization.** Assumption-based shrinking (QuickXplain-style dichotomic reduction) to a minimal constraint subset that still admits the violation. Result is a MUS, not *the* minimum — so stage 4 canonicalizes the order.
3. **Structural canonical form.** AIG rewrite + structural hashing + SAT sweeping, variables renumbered by canonical structural hash of the IR signature (Merkle over the input's type, role, and use-def shape — not by name, not by declaration order).
4. **Symmetry quotient.** Compute the automorphism group of the constraint graph via canonical labeling (nauty-class algorithm, bounded by `kSymmetryNodeBudget`). Emit **lex-leader constraints** so that symmetric assignments map to a single orbit representative. This is what collapses "input lane 3 is bad" and "input lane 7 is bad" into one report.
5. **Lex-min model.** With symmetry broken, compute the exact lexicographically minimum model in canonical variable order:

```
for v in canonical_order(support):
    if SAT(core ∧ assumptions ∧ ¬v): fix v = 0
    else:                              fix v = 1
```
`n` incremental SAT calls on a warm context, all sharing the same clause DB. Output is unique per equivalence class, independent of which worker found the witness first or how the search was scheduled. **Discovery order becomes irrelevant** — this is precisely what makes B.1's Zone S safe.

6. **Canonical key.**
```
key = H( canonical_AIG_hash(VC_min),
         lex_min_model_bytes,
         site_canonical_id,
         ir_signature_hash,
         canon_algorithm_version )
```
Equal keys ⇒ one ledger entry. The ledger keeps the lex-min witness, the orbit size (how many raw witnesses collapsed), and one concrete reproducer.

**B.6.3 Residual semantic equivalence.** Stages 1–5 are syntactic/structural plus symmetry. Two cores can be logically equivalent without being structurally identical (e.g. `x < 4` vs `x ≤ 3` after rewriting misses). For those, a **bounded equivalence registry**:

- candidate pairs are selected by cheap invariants (same site, same support cardinality, same interval envelope, same output-cone hash);
- an incremental query `SAT(VC_a ⊕ VC_b)` runs under `kEquivalenceBudget`;
- `UNSAT` ⇒ proven equivalent ⇒ union-find merge, representative = `min(key_a, key_b)` (deterministic, order-free);
- `SAT` ⇒ genuinely distinct, keep both, and the distinguishing model is recorded as proof of distinctness;
- budget exhausted ⇒ **keep both and emit `UNMERGED-POSSIBLE-DUPLICATE`** with the pair recorded.

That last branch is non-negotiable. Merging on "looks equivalent" loses bugs (Severity 0). Silently keeping duplicates hides the fact that the quotient is incomplete (66.1, silence is a defect). So the ledger states its own incompleteness. Equivalence checking over bounded bitvectors is decidable but coNP-complete; there is no cheap complete answer and the design must not pretend otherwise.

**B.6.4 Ledger output.** Per obligation:

```json
{
  "obligation": "airlock_discharge:decode_fast:len_bound",
  "verdict": "VIOLATED",
  "canonical_classes": 1,
  "raw_witnesses_collapsed": 4127,
  "unmerged_possible_duplicates": 0,
  "witness": { "canonical_key": "…", "inputs": {"len": 4096}, "orbit_size": 4127 },
  "bounded_completeness": { "loops_unrolled": {"scan": 4}, "depth": 12 },
  "certificate": "drat:…"
}
```

`raw_witnesses_collapsed` is the metric that proves the quotient is doing work. A run with 10⁶ raw witnesses and 10⁶ ledger entries means canonicalization is broken.

---

## B.7 Budgets in work units, not seconds

Wall-clock budgets make verdicts machine-dependent. Engine B budgets **logical work**:

| Counter | Unit | Config constant |
|---|---|---|
| propagations | count | `kBudgetPropagationsPerObligation` |
| conflicts | count | `kBudgetConflictsPerObligation` |
| nodes expanded | count | `kBudgetNodesPerObligation` |
| lex-min SAT calls | count | `kBudgetLexMinCalls` |
| equivalence queries | count | `kEquivalenceBudget` |
| per-path hard cap | work units | `kPathWorkCap` (the "5 s" cap re-expressed deterministically) |

All counters `u64`, checked increments, overflow is a fault not a wrap (66.4).

Wall-clock exists only as a **host guard**. If it fires, the verdict is not `PROVEN` and not `UNPROVEN` — it is `BUDGET-HOST-EXHAUSTED`, which blocks the merge and demands replay on a conforming runner. A slower machine may never manufacture a pass, and may never manufacture a silent `UNPROVEN` that a faster machine would have proven.

---

## B.8 Incrementality across commits

CAS keys (53.4.1), never timestamps:

```
obligation_key = H(func_ir_hash, contract_hash, callee_summary_hashes,
                   engine_version, canon_version, config_hash, target_hash)
```

- unchanged function + unchanged dependency closure ⇒ reuse verdict, certificate, and canonical ledger;
- changed function ⇒ invalidate only obligations whose cone-of-influence touches the changed IR nodes (fine-grained dependency graph, 53.4.2);
- changed *contract* (`CEP:ASSUMES` tightened) ⇒ invalidate the discharge obligations of every caller, not the function body's internal obligations;
- changed canon algorithm version ⇒ invalidate all ledgers (the quotient changed, so the representatives changed). Reuse here would be a stale-evidence defect (Law 8).

Summaries, proven lemmas, and canonical cores are all persistent, memory-mapped, content-addressed artifacts. Re-deriving an unchanged summary is the same category of defect as re-parsing an unchanged header (53.4.3).

---

## B.9 Certificates

- `PROVEN` ⇒ DRAT/LRAT refutation of `Q ∧ ¬P`, hashed into the receipt.
- `VIOLATED` ⇒ concrete witness + replay check that the witness actually triggers the violation in the *real* code path, not just in the model. A model-only witness is a modeling bug until replay confirms it (Ch. 54.4 fidelity).
- Per-commit gate: certificate **produced and hashed**, not checked (checking is expensive).
- Release/audit gate: certificates checked by an independent trusted checker. Any certificate that fails checking is a Severity 0 engine defect and invalidates every verdict that reused it.

---

## B.10 Failure modes Engine B must not have

| Mistake | Why it is fatal | Required behavior |
|---|---|---|
| `UNKNOWN` → `PROVEN` | fabricates safety | map to `UNPROVEN`, block |
| prune on unproven invariant | silently loses bugs | proof tag required |
| merge counterexamples without proof | silently loses bugs | merge only on `UNSAT` of XOR |
| keep duplicates silently | hides quotient incompleteness | emit `UNMERGED-POSSIBLE-DUPLICATE` |
| heuristic state crossing workers | verdict becomes machine-dependent | Zone D heuristic isolation |
| portfolio racing | budget exhaustion becomes load-dependent | cube-and-conquer |
| wall-clock budget as verdict input | faster machine = different verdict | work units; host guard blocks |
| model-only witness reported as bug | false positives destroy trust | replay against real path |
| truncating bitwidth in the model | wrong semantics (66.2) | widths explicit, checked |
| `u32` handle overflow | silent aliasing of terms | checked, fault on exhaustion |
| reusing ledger across canon version | stale evidence (Law 8) | version in key |

---

## B.11 Cost evidence required of the engine itself

Engine B is CEP-0 and must satisfy Law 4 on its own code:

```cpp
// CEP:FILE: hot/hunter/engine_b/term_intern.cpp
// CEP:CLASS: CEP-0, HPC-0
// CEP:WHAT: Batched hash-consing of symbolic terms into a flat arena DAG.
// CEP:WHY: Interning is pointer-chase bound; batching + prefetch converts it to
//          bandwidth bound. Rejected: per-term probe (measured 4.1x slower).
// CEP:COST: kProbeBatch=8, 2.3 ns/term on host ref-a, artifact hunter-intern-07.
// CEP:CODEGEN-UOPS: 1 gather-free probe, 1 SIMD tag compare per 16 candidates.
// CEP:INFRA-ALLOC: worker-local arena, bump allocation, zero global heap.
// CEP:INFRA-THREAD: immutable shared store, epoch reclamation, no mutex.
// CEP:HPC-DETERMINISM: identity = content Merkle hash; no insertion-order IDs.
// CEP:EVIDENCE: perf stat hunter-intern-07 (IPC, L1 miss rate, PMC).
```

Required metrics: terms/s, propagations/s, obligations/s, cache miss rate, IPC, core saturation, peak RSS, fork cost, lex-min calls/witness, collapse ratio.

---

## B.12 File topology (Ch. 62)

```
hot/hunter/engine_b/
├── term_store.cpp          # hash-consing only
├── trail_fork.cpp          # persistent path condition
├── word_propagator.cpp     # interval/congruence tier
├── bitblast.cpp            # AIG lowering
├── cdcl_incremental.cpp    # SAT core
├── cube_partition.cpp      # deterministic cubing
├── summary_cache.cpp
├── subsumption.cpp
├── slice_coi.cpp           # cone-of-influence
├── canon_aig.cpp
├── symmetry_lexleader.cpp
├── lexmin_model.cpp
├── equivalence_registry.cpp
└── ledger.cpp
```

One concern per file, ≤ `kMaxHotFileLines`. No `engine_b_utils.cpp`.

---

## B.13 What remains honestly unproven

State these in the design, not in a footnote:

1. Completeness is bounded. Unbounded loops, recursion beyond `kRecursionDepth`, and heap shapes outside the memory model produce `UNPROVEN`, never `PROVEN`.
2. The equivalence quotient is sound but incomplete. `UNMERGED-POSSIBLE-DUPLICATE` is a permanent, visible category, not a bug to be suppressed.
3. Support minimization yields *minimal*, not *minimum*, cores; uniqueness comes from lex-min over the canonical order plus symmetry breaking, not from minimum cardinality.
4. The memory model is an abstraction. Every abstraction gap must be listed as a `CEP:FV-REFINEMENT` gap (54.4.2) or bridged by a runtime check in the airlock. An unlisted gap is the "verified a toy problem" failure.

---

**Summary of the load-bearing ideas:** obligation-directed compositional search with sound-only pruning; one warm incremental context per worker with trail-fork instead of restart; deterministic cube-and-conquer instead of portfolios; heuristic isolation so concurrency touches speed and never verdicts; work-unit budgets so `UNPROVEN` is reproducible; and a six-stage canonicalization — slice, minimize, canonicalize, symmetry-quotient, lex-min, hash — that makes the representative independent of who found the witness, with proof-or-flag semantics for every merge.
---

# 68. Documentation and Knowledge Transfer 
---

## 68.1 The Prime Directive: The Rosetta Mandate

> **Every function must be documented.**
> **Every function must have a globally unique ID.**
> **Every function must be explainable at two distinct levels of depth.**
> **Silent fallbacks, silent truncation, and hidden degradation are not just bugs; they are fraud.**

Violations of the Rosetta Protocol are Severity 0 defects. Consistent violations of the integrity mandates within this chapter result in **immediate and permanent banning**.

---

## 68.2 The Function ID Registry

You cannot document what you cannot name. Every non-trivial function in the repository must be assigned a globally unique identifier.

### 68.2.1 ID Format
The ID format is strictly: `<DOMAIN>-<alphanumeric_id>`.
- **Domains:** `JIT` (JIT Compiler), `IR` (Intermediate Representation), `LEX` (Lexer), `FE` (Frontend), `MEM` (Memory/Allocator), `NET` (Network/Fabric), `GPU` (Accelerator), `HOT` (General Hot Path), `CS` (Cold/Support).
- **ID:** A lowercase alphanumeric string (e.g., `y42`, `a09`, `k99`).

Example: `JIT-y42`, `IR-a01`, `GPU-k99`.

### 68.2.2 Source Code Declaration
The ID must be declared in the function's CEP comment block:
```cpp
// CEP:ID: JIT-y42
// CEP:WHAT: ...
```

### 68.2.3 The Registry Manifest
All IDs must be registered in `docs/registry.json`. This file is mechanically verified by `cep_lint`.
- **Extermination:** A function with a `CEP:ID` that is not in `registry.json` is **exterminated**.
- **Extermination:** A function missing a `CEP:ID` is **exterminated**.

---

## 68.3 The Dual-Tier Documentation Mandate

Every registered function must have a corresponding Markdown file in `docs/functions/<DOMAIN>/<ID>.md`. This file must contain exactly two sections.

### 68.3.1 Tier 1: The Beginner/Onboarding View (The "What" and "Why")
This section must be simple enough for a junior engineer, a new hire, or a reviewer from a different domain to understand in under 5 minutes.
- **No jargon:** Do not mention uops, cache lines, or IR dialects here.
- **Analogies:** Use real-world analogies to explain the control flow.
- **Inputs/Outputs:** What goes in, what comes out, what errors can occur.
- **The Contract:** What are the preconditions? What are the postconditions?
- **Extermination:** If a Tier 1 explanation requires understanding the target microarchitecture to parse, it is **exterminated**.

### 68.3.2 Tier 2: The Advanced/Silicon Reality (The "How" and "At What Cost")
This section is for principal engineers, performance auditors, and hardware specialists. It must go into extreme depth on the silicon reality.
- **Microarchitecture:** Which execution ports are saturated? What is the dependency chain length?
- **Memory Hierarchy:** How does this interact with the L1/L2 cache? Is it prefetch-friendly?
- **IR/Codegen:** What specific IR transformations does this perform? What are the exact assembly instructions generated?
- **Cost Model:** Exact cycle counts, throughput, and latency bounds.
- **Extermination:** If a Tier 2 explanation relies on vague phrases like "it's fast" or "optimized", it is **exterminated**.

---

## 68.4 The Inquisition Reminders (Silent Failure Checklist)

Documentation is not just about explaining the code; it is about actively hunting the silent failures defined in Chapter 66. Every documentation page must include a "Silent Failure Checklist" section that explicitly addresses the following for that specific function:

1. **Fallbacks:** Does this function have a slow path? If so, where is the telemetry counter incremented?
2. **Truncation:** Are there any narrowing conversions? Are they proven safe or explicitly checked?
3. **Wrapping:** Is there arithmetic that could overflow? How is it handled?
4. **Error Codes:** Are all fallible calls checked? What happens if the cold path fails?

If any of these questions are answered with "N/A" without mathematical proof, the documentation is incomplete.

---

## 68.5 The Ban on Silent Fallbacks and the Integrity Mandate

This is the most critical rule in this chapter.

> **Silent fallbacks are not a coding mistake. They are a performance lie.**
> **If your code silently falls back to a scalar path when SIMD fails, you are hiding a regression.**
> **If your code silently drops precision when a fast-math flag is missing, you are corrupting data.**
> **If you consistently write code that silently falls back, you are not a developer; you are a liability.**

### 68.5.1 The Penalty for Silent Fallbacks
A silent fallback is a **Severity 0 defect**. The code is immediately **exterminated**.

However, if a developer *consistently* writes code that silently falls back, hides performance regressions, or masks hardware limitations without telemetry, it crosses the line from incompetence to **fraud**.

Fraud results in the following, with zero appeals:
1. **Immediate termination** from the project.
2. **Permanent blacklisting** from all affiliated repositories, organizations, and partner projects.
3. **Formal notification** to external maintainers and affiliated projects regarding the integrity breach.

You do not get to hide the silicon's reality. You do not get to lie about the cost of your code.

---

## 68.6 Documentation Topology

The `docs/` directory is a first-class citizen of the repository. It is not a graveyard for outdated wikis.

```text
docs/
├── registry.json             # Master list of all Function IDs
├── onboarding/               # High-level architecture guides
├── functions/                # Dual-tier function documentation
│   ├── JIT/
│   │   ├── JIT-y42.md
│   │   └── JIT-y43.md
│   ├── IR/
│   └── GPU/
├── architecture/             # Deep dives into subsystems
└── inquisition/              # Post-mortems of caught silent failures
```

### 68.6.1 Mechanical Enforcement
`cep_lint` enforces the Rosetta Protocol:
- **Rule CEP-LINT-DOC-ID:** Every function with >10 LOC must have a `CEP:ID`.
- **Rule CEP-LINT-DOC-FILE:** Every `CEP:ID` must have a corresponding `.md` file in `docs/functions/`.
- **Rule CEP-LINT-DOC-TIERS:** The `.md` file must contain both `## Tier 1: Beginner` and `## Tier 2: Silicon Reality` headers.
- **Rule CEP-LINT-DOC-INQUISITION:** The `.md` file must contain the `## Silent Failure Checklist` section.

---

## 68.7 Extermination and Ban Examples (The Rosetta Protocol)

### Example 1: Missing Documentation
**Violation:** A developer writes a complex lock-free queue `MEM-q01` but does not create `docs/functions/MEM/MEM-q01.md`.
**Response:**
```text
EXTERMINATE
Reason: Black box code. No dual-tier documentation provided.
Rule: CEP&CC 68.3
Action: Revert commit. Developer must write the Tier 1 and Tier 2 docs before merging.
```

### Example 2: The Hidden Fallback (Integrity Breach)
**Violation:** A developer writes a vectorized string parser. When the input is misaligned, it silently falls back to a byte-by-byte scalar loop. No telemetry counter is incremented. The `CEP:COST` claim remains "1 cycle/byte". The developer does this for the 4th time in the quarter.
**Response:**
```text
EXTERMINATE (INTEGRITY BREACH)
Reason: Silent fallback masking a performance regression. Consistent violation of the Inquisition Protocol (Ch. 66) and the Rosetta Protocol (Ch. 68.5).
Rule: CEP&CC 68.5.1 / 66.3
Action: Revert commit. IMMEDIATELY BAN THE DEVELOPER. BLACKLIST FROM ALL PROJECTS.
NOTIFY EXTERNAL MAINTAINERS. Hiding a fallback is a performance lie. Consistent lying is fraud.
```

### Example 3: Tier 2 Documentation is Vague
**Violation:**
```markdown
## Tier 2: Silicon Reality
This function is very fast. It uses SIMD to process the data quickly.
```
**Response:**
```text
EXTERMINATE
Reason: Tier 2 documentation is vague and lacks silicon reality. Does not mention execution ports, cache hierarchy, or exact uop counts.
Rule: CEP&CC 68.3.2
Action: Rewrite with exact microarchitectural analysis and PMC evidence.
```
