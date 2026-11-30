// CEP:FILE: cold/math/mod.rs
// CEP:WHAT: The math-engine module of the cold crate (design 28.6's linear-arithmetic and normalizer core, ticket CEP-1060): exact rational arithmetic, the Fourier-Motzkin elimination for linear real inequalities, the Farkas-certificate checker every refutation lands as, and the polynomial/abelian normalizers of the ring family.
// CEP:WHY: Design 28.6 requires the mathematical engines to deliver their refutations as checkable certificates and to carry named bounds (config/limits.rs); the delivered core is the exact-Q linear-arithmetic chain (rationals -> Fourier-Motzkin -> Farkas certificate) plus the ring and abelian normalizers that the tactic layer (CEP-1061) consumes. The remaining design 28.6 engines (Groebner bases, CAD, Wu's method, Cooper, the Omega test, simplex, branch-and-bound, bit-blasting, arrays, datatypes) stay ticketed (CEP-1071).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete (core; CEP-1071 owns the schedule of the remaining engines)
// CEP:FAILURE: every engine returns MathError on bound escape, arithmetic overflow, or shape mismatch; no engine panics on bounded input.
// CEP:ASSUMES: single-threaded callers; cold-side execution (never inside the hot loop); every capacity comes from config/limits.rs.
// CEP:COST: rational ops are O(1) gcd-normalized; one elimination round is O(D^2 x vars) over the derived-row cap D; one normalization is the schoolbook term product bounded by kMaxPolynomialTerms; measured surfaces in benches/cold/math_bench.rs (bench CEP-BENCH-0015).
// CEP:EVIDENCE: unit/cold/math_test.rs, property/math_property_test.rs (3 families x 48 fixed seeds against independently implemented oracles), security/phase6_bounds_test.rs, benches/cold/math_bench.rs.
// CEP:SECURITY: every loop is bounded by the named limits (kMaxPolynomialVars, kMaxPolynomialDegree, kMaxPolynomialTerms, kMaxLinearAtoms, kMaxFmDerivedRows, kMaxFmRounds, kMaxRationalComponent); arithmetic is checked i128 with loud overflow.
// CEP:UNSAFE: none; this file is safe Rust.

//! The math-engine module of the cold crate: exact rational arithmetic, Fourier-Motzkin elimination with Farkas refutation certificates, and the polynomial/abelian normalizers (design 28.6 core, Spec 22). Cold-side CEP-1 code: deterministic, bounded by the named config limits, never called from hot code.

/// The Farkas certificate and its replay checker (design 28.6 item 6).
pub mod farkas;
/// Fourier-Motzkin elimination over exact rational linear inequalities (design 28.6 item 5).
pub mod fourier_motzkin;
/// Deterministic polynomial ring normalizer (design 28.6 items 17-18: the ring and abelian normalizers).
pub mod polynomial;
/// Exact rational arithmetic over checked i128 intermediates (the engines' coefficient domain).
pub mod rational;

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
}
