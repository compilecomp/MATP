# Formal Specification 22: Mathematical Engines — Exact Rationals, Fourier-Motzkin Elimination, Farkas Certificates, Ring and Abelian Normalizers

## Abstract

This document is the normative reference for `cold/math/` (design 28.6's linear-arithmetic and normalizer core, ticket CEP-1060, Phase 6 of the revised build order). It defines the exact rational arithmetic over bounded coprime pairs with checked i128 intermediates, the deterministic polynomial normalizer in canonical graded-lex form with its certificate replay, the Fourier-Motzkin elimination for linear real inequalities with per-round syntactic dominance pruning, and the Farkas certificate every refutation lands as, together with its replay checker. The remaining design 28.6 engines (Groebner bases, CAD, Wu's method, Cooper's algorithm, the Omega test, simplex for LIA/LRA, branch-and-bound, bit-blasting, array reasoning, algebraic datatype reasoning) are owned by their open ticket (CEP-1071) and are not covered here; the congruence-closure and union-find rows of design 28.6 are delivered by `hot/theory/` (Spec 21). References: Schrijver, *Theory of Linear and Integer Programming* (Fourier-Motzkin elimination, Farkas' lemma); Design 28.6; Spec 19 (the kernel's replay discipline the normalizer's certificate check follows); Spec 21 (the delivered theory layer).

## Formal Definitions

### 1. Scope and bounds

The engines work over exact rationals (`kMaxRationalComponent` per component), one variable space (`kMaxPolynomialVars`, sized above `kMaxFmRounds` so the round budget stays reachable), monomial total degree (`kMaxPolynomialDegree`), polynomial nonzero terms (`kMaxPolynomialTerms`), linear-system input atoms (`kMaxLinearAtoms`), per-round derived rows (`kMaxFmDerivedRows`), and elimination rounds (`kMaxFmRounds`). Every arithmetic intermediate is computed in checked i128 arithmetic and every escape past a bound is the loud `MathError` of the exact kind (`RationalOverflow`, the capacity family, `FmRoundBudget`, the certificate family); no engine panics on bounded input and every loop is bounded by a named capacity.

### 2. Exact rationals (the coefficient domain)

A rational is a coprime pair (numerator, denominator) with the denominator positive and each component's magnitude at most `kMaxRationalComponent`; zero is 0/1. Every construction and every operation normalizes through one Euclid gcd pass over i128 intermediates and rejects an escape past the component bound with `RationalOverflow`.

**Theorem 2.1 (exactness and loudness).** For components within the bound, the four arithmetic operations, comparison by cross-multiplication, and small integer powers return the exact rational result; no operation wraps or truncates, and the first intermediate that would escape the representation is a loud `RationalOverflow`. *Proof.* The i128 intermediates of two bounded i64 components cannot overflow (the static assert pins `kMaxRationalComponent^2 x kMaxLinearAtoms < i128::MAX`); normalization by gcd is exact; the component check is the last step of every constructor, so a result outside the bound cannot exist. The order cross-multiplication `num1 x den2 <=> num2 x den1` is exact for positive denominators. ∎ The canonical form makes structural equality semantic equality (equal rationals share the one representation), which the polynomial canonical form and the direction-group maps rely on.

### 3. The polynomial normalizers (design 28.6 items 17-18)

A monomial is a dense exponent row over the shared variable space with total degree at most `kMaxPolynomialDegree`; a polynomial is a finite set of (monomial, nonzero rational) terms sorted ascending by the **graded-lex order** (smaller total degree first; ties by the lexicographically smaller exponent row). The canonical form is the unique such representation: `from_terms` validates each row against the bounds, accumulates into a monomial-keyed map (exact-rational addition is commutative and associative, so the map's iteration order never reaches the result), drops cancellations, sorts by the total order, and enforces the term bound on the post-cancel count. Multiplication is the schoolbook term product with the degree and term bounds checked per accumulated entry.

**Theorem 3.1 (canonical-form identity decision).** Two presentations over Q denote the same ring element exactly when their canonical polynomials are equal; a presented difference normalizes to the zero polynomial exactly when the identity holds. *Proof.* The map from polynomials to their canonical forms is a bijection onto the sorted term sets (the graded-lex order is total, monomials are unique, coefficients nonzero); distribution, sorting, and cancellation compute the canonical form of the presented sum, and two elements of the free commutative Q-algebra are equal exactly when their normal forms coincide. ∎

The **ring normalizer** (`normalize_ring`) is this pipeline over a presented atom list; the **abelian normalizer** (`normalize_abelian`) first rejects any atom of total degree above 1 with `PolyShapeUnsupported` (the abelian fragment is linear; the loud rejection keeps the tactic's soundness domain explicit), then normalizes. The **certificate** of a normalization is its claimed canonical polynomial, and `verify_normalization` replays the production normalization over the recorded input atoms and accepts exactly when the canonical forms match - the kernel's replay discipline (Spec 19): the replay is deterministic, so acceptance means the claim IS the input's normal form.

### 4. Fourier-Motzkin elimination (design 28.6 item 5)

A linear atom is an affine row `coeffs . x + constant <= 0` (strict: `< 0`). Elimination runs one round per variable: the rows partition by the eliminated slot's coefficient sign (positive, negative, zero), every (positive, negative) pair combines through `|c_n| x upper + c_p x lower` - both multipliers positive, so the combination is a non-negative consequence of its parents and the eliminated slot cancels exactly - the zero-coefficient rows carry through, and strictness composes (any strict parent makes the combined row strict).

**Theorem 4.1 (per-round dominance, scaled constants).** Pruning a row whose direction-group contains a member with a greater-or-equal **scaled** constant under compatible strictness preserves the projection. *Proof.* Rows sharing the scaled direction (the coefficient row divided by the magnitude of its first nonzero coefficient - a positive scaling) are positive multiples of one another; in the row semantics `u . x + c <= 0` the member's half-space is contained in the row's exactly when `c_member >= c_row` on the scaled constants (a raw comparison across differently scaled rows is meaningless - the defect the vertex-oracle property family caught), and at equal scaled constants the containment holds when the member is strict and fails when only the row is strict. Every solution of the pruned system satisfies the kept rows, hence their consequences, hence the dropped rows. ∎ The zero direction is handled separately: a false constant row is the refutation and is kept unconditionally (the half-space containment argument inverts there), and a true one is dropped.

**Theorem 4.2 (decision completeness over Q).** The elimination decides feasibility exactly: it reports `Infeasible` with a certificate iff the system is infeasible over Q, and `Feasible` otherwise, provided the variable count is within `kMaxFmRounds` (past it the run stops with the honest `FmRoundBudget`). *Proof.* Each round eliminates one variable and replaces the system by its projection (the combined rows enumerate exactly the projected consequences by the classical Fourier-Motzkin argument; pruning drops only projected-redundant rows by Theorem 4.1). After the last round every row is constant, and a false constant row exists iff the original system is infeasible. Coefficient growth and the pair explosion are bounded by the named capacities with loud errors - the budget stops are honest degradation, not silent incompleteness. ∎

### 5. Farkas certificates (design 28.6 item 6)

A certificate is a dense vector of non-negative rational multipliers, one per input atom. Each atom asserts `a_i . x + c_i <= 0`, so the non-negative combination asserts `(sum m_i a_i) . x + S <= 0` with `S = sum m_i c_i`.

**Theorem 5.1 (certificate soundness).** The combination contradicts iff the variable part is identically zero and either `S > 0`, or `S = 0` while some strict atom carries positive weight. *Proof.* With a zero variable part the asserted inequality is `S <= 0`, which is false exactly when `S > 0`; the strict-weighted combination asserts `S < 0`, false also at `S = 0`; a negative `S` asserts a true inequality and contradicts nothing. Every satisfying assignment makes each asserted atom true, hence their non-negative combination true - so a contradicting combination cannot hold in any model, which is infeasibility. ∎

The checker (`farkas::verify`) recomputes the combination from the certificate alone - no trust in the derivation walk - and rejects with `CertificateShape` (length mismatch, negative multiplier) or `CertificateInvalid` (nonzero variable part, or a non-contradicting constant). The elimination engine self-verifies every certificate through this checker before an `Infeasible` outcome leaves the engine: the certificate is replayed like any recorded step, and an internal-invariant breach is a loud error, never a silent pass.

### 6. Evidence

The executable evidence: `unit/cold/math_test.rs` (17 pins: canonicalization, the failure vocabulary, the identity decisions, the FM decisions with certificates, the checker's accept and reject paths - every `MathError` variant is exercised), `tests/property/math_property_test.rs` (4 families x 48 fixed seeds against independently implemented oracles: the i128 arithmetic reference, the naive expansion map, the Cramer-rule vertex enumeration for the bounded non-strict fragment, and the test-side certificate recomputation for every refutation, including the strict contradiction family), `security/phase6_bounds_test.rs` (9 pins: every named bound fires on the production code path), and bench CEP-BENCH-0015 (4 measurements, artifacts committed, gate baselines recorded).

## Invariants

1. Canonical forms: rationals are coprime with positive denominators and bounded components; polynomials are sorted, unique-monomial, nonzero-coefficient term sets (sections 2-3; the unit pins).
2. Exactness: every arithmetic intermediate is checked i128; overflow and bound escapes are loud `MathError` values of the exact kind (section 1; the security pins).
3. Certificate discipline: every FM refutation self-verifies through the checker before leaving the engine, and the checker's rejections name their defect (section 5; `fm_refutes_with_certificate`, the property families).
4. Honest budgets: the round budget and the capacity family stop with the named error, never with a pretended decision (sections 1, 4; the security pins).
5. Determinism: the canonical sort, the elimination's fixed round order, and the pruning's direction groups are total orders over exact values (CEP&CC 38.10; the property families are fixed-seed).

## Integration Points

Depends on:

- `config/limits.rs` for every capacity (`kMaxRationalComponent`, `kMaxPolynomialVars`, `kMaxPolynomialDegree`, `kMaxPolynomialTerms`, `kMaxLinearAtoms`, `kMaxFmDerivedRows`, `kMaxFmRounds`) with the static asserts pinning the range relations.

Depended on by:

- The tactic layer (CEP-1061): the ring and abelian normalizers are the `ring`/`abel` tactic engines, and their certificate replay is the verified-simplifier contract.
- The design 28.6 engines that consume the rational domain and the certificate discipline (CEP-1071: simplex, branch-and-bound, Cooper, the Omega test, Groebner bases).
- `tests/unit/cold/math_test.rs`, `tests/property/math_property_test.rs`, `tests/security/phase6_bounds_test.rs`, and `benches/cold/math_bench.rs`, the executable evidence for invariants 1 through 5.

## Known Limitations

- The delivered core is the linear-arithmetic chain and the ring family; the Groebner, CAD, Wu, Cooper, Omega, simplex, branch-and-bound, bit-blasting, array, and datatype engines of design 28.6 are not delivered (CEP-1071 owns the schedule and their named bounds: `kMaxGroebnerPairs`, `kMaxCadVariables`, `kMaxCooperCoefficients`, `kMaxBnbNodes`).
- The rational component bound makes coefficient growth a loud failure: adversarial elimination chains that inflate coefficients past `kMaxRationalComponent` stop with `RationalOverflow` instead of deciding (honest degradation; the bound is the wraparound-unsoundness guard).
- Fourier-Motzkin's pair explosion is bounded per round (`kMaxFmDerivedRows`) and the variable count by the round budget; systems past the caps stop loudly instead of deciding (the simplex engine of CEP-1071 is the polynomial-cost alternative).
- The elimination decides feasibility but produces no witness model on the Feasible side (the certificate side is the refutation); witness extraction follows with the simplex engine.
- The clause-level integration (arithmetic atoms in the ATP proof graph) waits on the theory input formats (CEP-1006's numeric-term deferral); until then the engines are the tactic layer's and the offline certification's surface.
