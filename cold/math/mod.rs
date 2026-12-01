// CEP:FILE: cold/math/mod.rs
// CEP:WHAT: The math-engine module of the cold crate (design 28.6, tickets CEP-1060, CEP-1071 narrowed, and CEP-1073 narrowed three times): exact rational arithmetic, the Fourier-Motzkin elimination for linear real inequalities, the Farkas-certificate checker every refutation lands as, the polynomial/abelian normalizers of the ring family, the simplex decision core for LRA with witness models, the branch-and-bound engine for the integer fragment, the Groebner-basis engine (Buchberger over the canonical graded-lex form) for ideal membership with the full certificate package, the F4 reduction-matrix engine (batch S-polynomial reduction through dense matrices with per-matrix measurement stats) over the shared Groebner core, and the Cooper quantifier-elimination engine (the small-model elimination for the quantified dense-real fragment) over the simplex decision core.
// CEP:WHY: Design 28.6 requires the mathematical engines to deliver their conclusions as checkable certificates and to carry named bounds (config/limits.rs); the delivered chain is the exact-Q linear-arithmetic stack (rationals -> Fourier-Motzkin / simplex -> Farkas certificate, now with the quantifier-elimination layer over it) with witness-model extraction on the Feasible side, the ring and abelian normalizers that the tactic layer (CEP-1061) consumes, and the Groebner engines (Buchberger and F4, sharing the deterministic reduction core and the criterion self-check) whose Member/NotMember outcomes carry replayable cofactor expansions and a three-part basis verification. The remaining design 28.6 engines (F5, CAD, Wu's method, the Omega test, bit-blasting, arrays, datatypes) stay ticketed (CEP-1073, narrowed three times).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete (core + simplex + branch-and-bound + Groebner/Buchberger + F4 + Cooper QE; CEP-1073 narrowed three times owns the schedule of the remaining engines)
// CEP:FAILURE: every engine returns MathError on bound escape, arithmetic overflow, or shape mismatch; no engine panics on bounded input.
// CEP:ASSUMES: single-threaded callers; cold-side execution (never inside the hot loop); every capacity comes from config/limits.rs.
// CEP:COST: rational ops are O(1) gcd-normalized; one elimination round is O(D^2 x vars) over the derived-row cap D; one simplex run is pivot-count x O(nnz) over Bland's rule; one normalization is the schoolbook term product bounded by kMaxPolynomialTerms; one Groebner run is phase A plus the pair loop over kMaxGroebnerPairs S-polynomial reductions; one F4 run is phase A plus the block loop over kMaxGroebnerPairs pairs through matrices bounded by kMaxF4MatrixRows x kMaxF4MatrixColumns; one Cooper run is at most kMaxCooperQuantifiedRounds (the quantified-variable count) elimination rounds over at most kMaxCooperDisjuncts disjuncts of at most kMaxCooperCandidates simplex decisions each; measured surfaces in benches/cold/math_bench.rs (bench CEP-BENCH-0015).
// CEP:EVIDENCE: unit/cold/math_test.rs, property/math_property_test.rs (11 families x 48 fixed seeds against independently implemented oracles), security/phase6_bounds_test.rs, benches/cold/math_bench.rs.
// CEP:SECURITY: every loop is bounded by the named limits (kMaxPolynomialVars, kMaxPolynomialDegree, kMaxPolynomialTerms, kMaxLinearAtoms, kMaxFmDerivedRows, kMaxFmRounds, kMaxRationalComponent, kMaxSimplexPivots, kMaxBnbNodes, kMaxBnbTightenRounds, kMaxGroebnerPairs, kMaxGroebnerBasisSize, kMaxGroebnerReductionSteps, kMaxF4MatrixRows, kMaxF4MatrixColumns, kMaxCooperCoefficients, kMaxCooperCandidates, kMaxCooperDisjuncts); arithmetic is checked i128 with loud overflow.
// CEP:UNSAFE: none; this file is safe Rust.

//! The math-engine module of the cold crate: exact rational arithmetic, Fourier-Motzkin elimination and the simplex decision core with Farkas refutation certificates and witness models, the branch-and-bound integer engine, the polynomial/abelian normalizers, the Groebner engines (Buchberger and the F4 reduction matrix), and the Cooper quantifier-elimination engine (design 28.6, Spec 22). Cold-side CEP-1 code: deterministic, bounded by the named config limits, never called from hot code.

/// The branch-and-bound engine for the integer fragment (design 28.6 item 13).
pub mod bnb;
/// The Cooper quantifier-elimination engine (design 28.6, CEP-1073 narrowed again: small-model elimination for the quantified dense-real fragment over the simplex decision core).
pub mod cooper;
/// The F4 reduction-matrix engine (design 28.6, CEP-1073 narrowed again: batch S-polynomial reduction through dense matrices over the shared Groebner core, with the per-matrix measurement stats).
pub mod f4;
/// The Farkas certificate and its replay checker (design 28.6 item 6).
pub mod farkas;
/// Fourier-Motzkin elimination over exact rational linear inequalities (design 28.6 item 5).
pub mod fourier_motzkin;
/// The Groebner-basis engine (design 28.6, CEP-1073 narrowed: Buchberger over the canonical graded-lex form with the certificate package, plus the shared engine core the F4 driver reuses).
pub mod groebner;
/// Deterministic polynomial ring normalizer (design 28.6 items 17-18: the ring and abelian normalizers).
pub mod polynomial;
/// Exact rational arithmetic over checked i128 intermediates (the engines' coefficient domain).
pub mod rational;
/// The two-phase tableau simplex over Bland's rule for LRA (design 28.6 item 12).
pub mod simplex;

/// CEP:WHAT: The error vocabulary of the math engines.
/// CEP:WHY: CEP&CC Law 6: every failure names itself; the callers branch on the exact kind (a budget stop is honest degradation, an overflow is a loud rejection, a certificate rejection names the defect).
/// CEP:STATUS: complete
/// CEP:FAILURE: this type IS the failure vocabulary.
/// CEP:ASSUMES: none.
/// CEP:COST: a plain enum; construction is a store.
/// CEP:EVIDENCE: unit/cold/math_test.rs exercises every variant.
/// CEP:SECURITY: none.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MathError {
    /// A rational's denominator is zero (construction or division by zero).
    RationalZeroDenominator,
    /// A rational component escaped kMaxRationalComponent (checked i128 arithmetic caught it).
    RationalOverflow,
    /// A system's variable count escaped kMaxPolynomialVars.
    PolyVarCapacity,
    /// A monomial's total degree escaped kMaxPolynomialDegree.
    PolyDegreeExceeded,
    /// A polynomial's nonzero-term count escaped kMaxPolynomialTerms.
    PolyTermCapacity,
    /// The input's shape does not match the requested normalizer (variable-count mismatch, or a non-linear atom under the abelian restriction).
    PolyShapeUnsupported,
    /// A linear system's input atoms or derived rows escaped their capacities (kMaxLinearAtoms, kMaxFmDerivedRows).
    LinearAtomCapacity,
    /// A system needs more elimination rounds than kMaxFmRounds provides.
    FmRoundBudget,
    /// A certificate's structure is invalid (wrong length, negative multiplier).
    CertificateShape,
    /// A structurally valid certificate does not certify a contradiction when recomputed.
    CertificateInvalid,
    /// A Groebner run needs more S-pairs than kMaxGroebnerPairs provides.
    GroebnerPairBudget,
    /// A Groebner basis grew past kMaxGroebnerBasisSize.
    GroebnerBasisCapacity,
    /// A Groebner reduction needs more steps than kMaxGroebnerReductionSteps provides.
    GroebnerReductionBudget,
    /// A Groebner basis failed the engine's S-pair criterion self-check.
    GroebnerCriterionBreach,
    /// An F4 reduction matrix grew past kMaxF4MatrixRows.
    F4MatrixRowCapacity,
    /// An F4 reduction matrix's symbolic closure grew past kMaxF4MatrixColumns.
    F4MatrixColumnCapacity,
    /// A Cooper normalization's coefficients grew past kMaxCooperCoefficients.
    CooperCoefficientBound,
    /// A Cooper elimination round enumerated more candidates than kMaxCooperCandidates provides.
    CooperCandidateCapacity,
    /// The Cooper elimination held more disjuncts than kMaxCooperDisjuncts provides.
    CooperDisjunctCapacity,
    /// A simplex run needs more pivots than kMaxSimplexPivots provides.
    SimplexPivotBudget,
    /// A branch-and-bound run needs more nodes than kMaxBnbNodes provides.
    BnbNodeBudget,
    /// An engine's own witness or an impossible internal state failed its self-check (the loud internal-error vocabulary; never swallowed).
    WitnessInvalid,
}
