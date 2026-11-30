# MAPT

MAPT is a first-order automated theorem prover with an integrated CDCL SAT solver, AVATAR-style clause splitting, theory reasoning, portfolio concurrency, and certified proof production (see `DESIGN.md`). This repository currently contains **Phases 1-4, the revised-build-order Phase 4, the revised-build-order Phase 5 theory rows (DPLL(T) integration, congruence closure, Nelson-Oppen combination; `hot/theory/`, Spec 21 - the higher-order row remains ticketed under CEP-1033/CEP-1062), and the revised-build-order Phase 6 math-engine core (exact rationals, Fourier-Motzkin elimination, Farkas certificates, the ring/abelian normalizers; `cold/math/`, Spec 22 - the remaining design 28.6 engines remain ticketed under CEP-1071): Foundations, Core Engines, Search Loops, Integration, Automated Induction / Conjecture Generation / Proof Recording, Theory Reasoning, and the Mathematical Engines core**, together with the input-parsing layer (DIMACS CNF and TPTP CNF/FOF, `cold/parsing/`, Spec 20), built to the letter of the **CEP&CC 0.4** coding standard (`standard.md`). Documentation follows the Documentation Style Guide (`doc standard.md`): every component document in `doc/` carries its section 3 structure (Abstract, Formal Definitions, Algorithm, Invariants, Integration Points, Known Limitations), and its section 5 CI gates run in the `docs` job.

## Revised-build-order Phase 4 contents (automated induction, conjecture generation, proof recording)

| Component | Status | Location |
|---|---|---|
| Structural induction schemes (declaration-validated, E-induction.ax-compatible two-clause clausifications, attempts budget) | complete | `hot/induction/` |
| Well-founded (strong) induction schemes over a declared well-order | complete | `hot/induction/scheme.rs` |
| Conjecture harvest (T1 symmetry, T2 transitivity, T3 constructor instances; bounded deterministic enumeration) | complete | `hot/conjecture/template.rs` |
| Bounded mini-refutation filter (fresh mini space, ConjectureNegation premise, injectable MiniCapacities) | complete | `hot/conjecture/filter.rs` |
| Subproof import with the ConjectureLemma reductio rule (id-translation invariants, vacuous-refutation rejection) | complete | `hot/conjecture/filter.rs`, `hot/search/given_clause.rs` |
| Proof-recording extension (schemes as named theory axioms; checker replay arms for superposition, equality resolution, equality factoring; the mechanical reductio check) | complete | `cold/proof_output/tstp.rs` |
| Engine corrections delivered with the phase (term-bound error misclassification, parked-demodulant flag loss, missing checker arms) | complete | Spec 17 section 5 |
| Formal specs 15-17 (induction, conjecture generation, proof recording) | complete | `doc/formal/` |

## Revised-build-order Phase 5 contents (theory reasoning)

| Component | Status | Location |
|---|---|---|
| Hash-consed ground term graph, congruence closure (EUF, signature-fixpoint form; use-list follow-up CEP-1070) | complete | `hot/theory/` |
| Difference logic over Q (fixed-point weights, Bellman-Ford consistency, exact one-unit-epsilon negation) | complete | `hot/theory/difference.rs` |
| Nelson-Oppen combination (bidirectional equality propagation, two-orientation entailment probe) | complete | `hot/theory/nelson_oppen.rs` |
| DPLL(T) outer loop over the CDCL solver (theory lemmas through the axiom path, `return_to_root_level`, value-aware root-level attach) | complete | `hot/theory/dpll_t.rs` |
| Formal spec 21 (theory reasoning) | complete | `doc/formal/21_theory_reasoning.md` |

## Revised-build-order Phase 6 contents (math engines core)

| Component | Status | Location |
|---|---|---|
| Exact rational arithmetic over bounded coprime pairs with checked i128 intermediates (loud overflow) | complete | `cold/math/rational.rs` |
| Deterministic polynomial normalizer in canonical graded-lex form with the certificate replay (the `ring` tactic's engine) | complete | `cold/math/polynomial.rs` |
| Abelian-group normalizer (the linear restriction with the loud fragment rejection; the `abel` tactic's engine) | complete | `cold/math/polynomial.rs` |
| Fourier-Motzkin elimination (pair combinations, scaled-constant dominance pruning per round, the zero-direction soundness case) | complete | `cold/math/fourier_motzkin.rs` |
| Farkas certificates and the replay checker (self-verified refutations; the strictness rule at S = 0) | complete | `cold/math/farkas.rs` |
| Named bounds with static asserts (`kMaxRationalComponent`, `kMaxPolynomialVars`, `kMaxPolynomialDegree`, `kMaxPolynomialTerms`, `kMaxLinearAtoms`, `kMaxFmDerivedRows`, `kMaxFmRounds`) | complete | `config/limits.rs` |
| Evidence: 17 unit pins, 4 property families x 48 seeds against independent oracles, 9 security-bound pins, bench CEP-BENCH-0015 | complete | `tests/unit/cold/math_test.rs`, `tests/property/math_property_test.rs`, `tests/security/phase6_bounds_test.rs`, `benches/cold/math_bench.rs` |
| Formal spec 22 (math engines core) | complete | `doc/formal/22_math_engines.md` |
| Remaining design 28.6 engines (Groebner, CAD, Wu, Cooper, Omega, simplex, branch-and-bound, bit-blasting, arrays, datatypes) | ticketed | CEP-1071 |

## Phase 4 contents (design section 26 — integration)

| Component | Status | Location |
|---|---|---|
| AVATAR splitter (variable-dependency components, min-size gate, node budget) | complete | `hot/avatar/splitter.rs` |
| AVATAR component table (hash-consing, dense assertion variables) | complete | `hot/avatar/component.rs` |
| AVATAR controller (model-guided activation, conflict clauses, rotation; monotone protocol) | complete | `hot/avatar/controller.rs` |
| Chase-Lev work-stealing deque (owner LIFO, thief FIFO, last-element CAS race) | complete | `hot/concurrency/chase_lev.rs` |
| Bounded MPMC clause-sharing pool (Vyukov cells, exactly-once) | complete | `hot/concurrency/mpmc_pool.rs` |
| Portable clause codec (fixed-budget word records, validated decode) | complete | `hot/concurrency/clause_codec.rs` |
| Portfolio manager (scoped threads, wall-clock slices, first-to-finish, graceful shutdown, sharing) | complete | `cold/portfolio/manager.rs` |
| Unified proof reconstruction (walk, pruning, TSTP writer, replay checker) | complete | `cold/proof_output/tstp.rs` |
| Clause-id side table (proof walks, ancestry, export scans) | complete | `hot/ir/clause.rs` |
| Formal specs 12-14 (AVATAR, concurrency, proof reconstruction) | complete | `doc/formal/` |
| Subsumption resolution + condensation (CEP-1034: RV03 exact-match SR, BG94 per-literal condensation, the simplify-chain extension, the two kernel replay arms) | complete | `hot/inference/subsumption.rs`, `hot/search/given_clause.rs`, `cold/kernel.rs` |
| Conjecture-distance + set-of-support selection (CEP-1035: the fourth priority strategy and the fifth restriction row of design 15.2, the kClauseFlagSos mark, config/strategy.rs presets) | complete | `hot/search/passive.rs`, `hot/search/given_clause.rs`, `hot/ir/clause.rs`, `config/strategy.rs` |
| Two-level bucket heap for VSIDS (CEP-1030: the static geometric ladder + per-band key-sorted lists, exact-order-preserving, no sift trees, batched backtrack waves, sort-free rescale rebuild) | complete | `hot/sat/vsids.rs`, `hot/sat/solver.rs` |
| Theory-laden literal flags (CEP-1012: the design 13.1 theory-tag vocabulary in the literal flags byte with the coupling invariant, codec carriage and validation of the flags word) | complete | `hot/ir/literal.rs`, `hot/concurrency/clause_codec.rs` |

## Phase 3 contents (design section 26)

| Component | Status | Location |
|---|---|---|
| Given-clause loop (bounded, budget-injected) | complete | `hot/search/given_clause.rs` |
| Passive set (age/weight ratio, weight, age strategies) | complete | `hot/search/passive.rs` |
| Active set (atom tree, rule tree, feature-vector filter) | complete | `hot/search/active.rs`, `hot/index/feature_vector.rs` |
| Superposition + resolution + factoring (+ equality resolution/factoring, demodulation, subsumption) | complete | `hot/inference/` |
| Bounded inference generator (deferrable cursor) | complete | `hot/search/generate.rs` |
| SAT: clause registry + learnt deletion (LBD/age policy) | complete | `hot/sat/registry.rs` |
| SAT: preprocessing (subsumption, self-subsumption, tautology, duplicates, vivification, probing, hyper-binary resolution, bounded variable elimination, blocked-clause elimination with model reconstruction) | complete | `hot/sat/preprocess.rs` |
| Theory reasoning: DPLL(T), congruence closure (EUF), difference logic over Q, Nelson-Oppen combination | complete | `hot/theory/` |
| SAT: incremental solving + assumptions with failed cores | complete | `hot/sat/solver.rs`, `hot/sat/cdcl.rs` |
| SAT: DRAT proof recording, writer, internal RUP/RAT checker | complete | `hot/sat/proof.rs`, `cold/proof_output/` |
| Formal specs 07-11 (rules, loop, preprocessing, assumptions, DRAT) | complete | `doc/formal/` |
| Input parsers: DIMACS CNF and TPTP CNF/FOF with includes and the full design 6.3 bound set (CEP-1006 narrowed; SMT-LIB/TFF/THF open) | complete (narrowed) | `cold/parsing/` |

## Phase 1-2 contents (design section 26)

| Component | Status | Location |
|---|---|---|
| Arena allocator (bump, generations, exhaustion) | complete | `hot/memory/arena.rs` |
| Term representation + hash-consing (FNV-1a, open addressing, load-factor bound) | complete | `hot/ir/term.rs` |
| Clause representation (inline literals, overflow, monotonic IDs, derivation steps) | complete | `hot/ir/clause.rs`, `hot/ir/literal.rs` |
| Symbol table (frozen, CEP-1 builder) | complete | `hot/ir/symbol_table.rs`, `cold/symbol_table_builder.rs` |
| Substitution engine (flat array, trail, application, records) | complete | `hot/unification/substitution.rs` |
| SAT: literals, assignment store, trail, watch lists, clause database | complete | `hot/sat/` |
| SAT: BCP engine (OPT-0, watched literals, amortized O(1)) | complete | `hot/sat/bcp.rs` |
| CEP-1: arena host, IR verifier, debug printer | complete | `cold/` |
| Target hooks: cycle counters (x86-64, arm64, riscv64, generic) | complete | `target/` |
| Named limits and target configuration | complete | `config/` |
| `cep_lint` mechanical enforcement (C++26, 18 rules, self-test) | complete | `tools/cep_lint/`, `.cep/cep_lint.json` |

## Gates (all must pass before merge)

```sh
# Lint: build, self-test, self-lint, repo lint (severity 0 and 1 must be zero)
./tools/cep_lint/build.sh
./tools/cep_lint/build/cep_lint --self-test
./tools/cep_lint/build/cep_lint tools/cep_lint/src
./tools/cep_lint/build/cep_lint hot cold config target src tests benches scripts

# Rust: format, clippy, tests (debug + release incl. expensive), determinism
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release -- --ignored
python3 scripts/check_determinism.py

# Docs: rustdoc with warnings as errors, doc tests (doc standard.md section 5)
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
cargo test --doc

# Benchmarks: measure, gate against baselines, extract disassembly evidence
cargo bench
python3 scripts/bench_gate.py
cargo rustc -p mapt-hot --release -- --emit asm
python3 scripts/extract_disasm.py
```

CI runs all of these on every push (`.github/workflows/ci.yml`), plus AddressSanitizer and UBSan builds (CEP&CC 6.6)
