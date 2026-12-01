// CEP:FILE: tests/unit/cold/math_test.rs
// CEP:WHAT: Unit tests for the cold/math engines (design 28.6, Spec 22): rational canonicalization and failure paths, the ring/abelian normalizers and their certificate replay, Fourier-Motzkin decisions with Farkas certificates (feasible, refuted, strict, pruned), the simplex decision core with witness models and strict-phase refutations, the branch-and-bound integer engine with tightening and budget stops, the Groebner-basis engine's membership decisions with cofactor certificates (both arms, the replay paths, the zero-ideal edge), the F4 reduction-matrix engine's decisions with exact model-verified values, stats, and the cross-engine basis containment, the Cooper quantifier-elimination engine's decisions with exact model-verified projections, stats, witness values, and refutation leaves, and the checker's accept and reject paths - every MathError variant is exercised.
// CEP:WHY: Design 28.6 requires the engines' conclusions to be certificate-backed; the unit pins cover the exact failure vocabulary (Law 6) and the fixed-point identities the property families then generalize over random instances.
// CEP:CLASS: CEP-2
// CEP:STATUS: complete
// CEP:FAILURE: tests fail loudly on any verdict deviation.
// CEP:ASSUMES: production constants from config/limits.rs.
// CEP:COST: offline; runtime cost irrelevant.
// CEP:EVIDENCE: this file is the evidence cited by cold/math/rational.rs, cold/math/polynomial.rs, cold/math/fourier_motzkin.rs, cold/math/farkas.rs, cold/math/simplex.rs, cold/math/bnb.rs, cold/math/groebner.rs, and config/limits.rs (kMaxBnbTightenRounds).
// CEP:SECURITY: the bound failures are exercised here and in security/phase6_bounds_test.rs.

#![allow(non_upper_case_globals)]

use mapt::cold::math::bnb::{self, BnbOutcome};
use mapt::cold::math::cooper::{self, CooperOutcome};
use mapt::cold::math::f4::{self, F4Outcome};
use mapt::cold::math::farkas::{self, FarkasCertificate};
use mapt::cold::math::fourier_motzkin::{FmOutcome, LinearAtom, LinearSystem};
use mapt::cold::math::groebner::{self, GroebnerOutcome};
use mapt::cold::math::polynomial::{
    normalize_abelian, normalize_ring, verify_normalization, Monomial, Polynomial, RingAtom, Term,
};
use mapt::cold::math::rational::Rational;
use mapt::cold::math::simplex::{self, SimplexOutcome};
use mapt::cold::math::MathError;

// CEP:WHAT: Builds a rational or fails the test.
// CEP:WHY: Readable fixture arithmetic.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure (test code may fail loudly).
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn r(num: i64, den: i64) -> Rational {
    Rational::new(num, den).expect("rational")
}

// CEP:WHAT: Builds an atom of a linear system: coeffs . x + constant <= 0 (strict flag).
// CEP:WHY: Readable system construction.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: linear in vars.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn atom(vars: u32, coeffs: &[i64], constant: i64, strict: bool) -> LinearAtom {
    let _ = &vars;
    let coeffs = coeffs
        .iter()
        .map(|c| Rational::from_int(*c).expect("coeff"))
        .collect();
    LinearAtom {
        coeffs,
        constant: Rational::from_int(constant).expect("constant"),
        strict,
    }
}

// CEP:WHAT: Checks the exact error kind of a result.
// CEP:WHY: The failure vocabulary is part of the contract (Law 6); a wrong kind is a defect.
// CEP:STATUS: complete
// CEP:FAILURE: panics on kind mismatch.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn expect_err<T: core::fmt::Debug>(result: Result<T, MathError>, kind: MathError) {
    assert_eq!(result.expect_err("expected an error"), kind);
}

#[test]
// CEP:WHAT: Canonicalization: 6/4 reduces to 3/2, the sign moves to the numerator, zero is 0/1.
// CEP:WHY: The canonical-form invariant is what makes Eq structural (Spec 22 section 2).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/rational.rs (CEP:EVIDENCE rational_canonicalizes).
// CEP:SECURITY: none.
fn rational_canonicalizes() {
    assert_eq!(r(6, 4), Rational::new(3, 2).expect("rational"));
    assert_eq!(r(-6, 4), r(-3, 2));
    assert_eq!(r(6, -4), r(-3, 2));
    assert_eq!(Rational::zero(), r(0, 7));
    assert!(Rational::zero().is_zero());
    assert!(r(1, 3).is_positive());
    assert!(r(-1, 3).is_negative());
    assert_eq!(r(1, 3).numerator(), 1);
    assert_eq!(r(1, 3).denominator(), 3);
}

#[test]
// CEP:WHAT: Zero denominators are rejected in construction and division.
// CEP:WHY: The loud failure vocabulary (Law 6).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/rational.rs (CEP:EVIDENCE rational_zero_denominator_rejected).
// CEP:SECURITY: none.
fn rational_zero_denominator_rejected() {
    expect_err(Rational::new(1, 0), MathError::RationalZeroDenominator);
    expect_err(
        r(1, 2).div(&Rational::zero()),
        MathError::RationalZeroDenominator,
    );
}

#[test]
// CEP:WHAT: Component overflow is loud: construction and multiplication past kMaxRationalComponent fail with RationalOverflow, never wrap.
// CEP:WHY: The Severity 0 arithmetic-overflow guard (config/limits.rs).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: kMaxRationalComponent = 2^40.
// CEP:COST: constant.
// CEP:EVIDENCE: config/limits.rs (CEP:EVIDENCE rational_overflow_loud).
// CEP:SECURITY: overflow-unsoundness guard.
fn rational_overflow_loud() {
    expect_err(
        Rational::from_int((1 << 40) + 1),
        MathError::RationalOverflow,
    );
    // CEP:NOTE: (2^20 + 1)^2 = 2^40 + 2^21 + 1 escapes the component bound.
    let a = Rational::from_int((1 << 20) + 1).expect("rational");
    expect_err(a.mul(&a), MathError::RationalOverflow);
}

#[test]
// CEP:WHAT: The order cross-multiplies: 1/3 < 2/5 < 1/2, negatives sort below positives.
// CEP:WHY: A derived field-wise compare would order 1/3 and 1/2 wrongly; the cross-multiplication form is the exact one.
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/rational.rs (CEP:EVIDENCE rational_order_cross_multiplies).
// CEP:SECURITY: none.
fn rational_order_cross_multiplies() {
    assert!(r(1, 3) < r(2, 5));
    assert!(r(2, 5) < r(1, 2));
    assert!(r(-1, 3) < Rational::zero());
    assert!(r(-1, 2) < r(-1, 3));
    assert_eq!(r(1, 2), r(3, 6));
}

#[test]
// CEP:WHAT: Arithmetic round trip: (a + b) - b = a, (a x b) / b = a (b nonzero), negation, abs, and small powers.
// CEP:WHY: The algebraic identities the engines rely on at every step.
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/rational.rs (CEP:EVIDENCE rational_arithmetic_round_trip).
// CEP:SECURITY: none.
fn rational_arithmetic_round_trip() {
    let a = r(7, 3);
    let b = r(-5, 11);
    assert_eq!(a.add(&b).expect("add").sub(&b).expect("sub"), a);
    assert_eq!(a.mul(&b).expect("mul").div(&b).expect("div"), a);
    assert_eq!(
        a.neg().expect("neg").add(&a).expect("add"),
        Rational::zero()
    );
    assert_eq!(r(-7, 3).abs().expect("abs"), a);
    assert_eq!(r(3, 2).pow(3).expect("pow"), r(27, 8));
    assert_eq!(r(3, 2).pow(0).expect("pow"), Rational::one());
}

#[test]
// CEP:WHAT: The ring normalizer cancels: (x + y)^2 - (x^2 + 2xy + y^2) normalizes to zero, and a nonzero difference keeps its canonical form sorted by graded lex.
// CEP:WHY: The identity decision is the canonical form (design 28.6 item 17).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/polynomial.rs (CEP:EVIDENCE ring_identity_by_cancellation).
// CEP:SECURITY: none.
fn ring_identity_by_cancellation() {
    let vars = 2;
    // CEP:NOTE: the presentation of (x + y)^2: x^2 + xy + yx + y^2 - the
    // unsorted duplicate-monomial form the normalizer must sort and cancel.
    let lhs = vec![
        ring_atom(vars, 1, &[2, 0]),
        ring_atom(vars, 1, &[1, 1]),
        ring_atom(vars, 1, &[1, 1]),
        ring_atom(vars, 1, &[0, 2]),
    ];
    let rhs = vec![
        ring_atom(vars, 1, &[2, 0]),
        ring_atom(vars, 2, &[1, 1]),
        ring_atom(vars, 1, &[0, 2]),
    ];
    let lhs_form = normalize_ring(vars, &lhs).expect("normalize");
    let rhs_form = normalize_ring(vars, &rhs).expect("normalize");
    assert_eq!(lhs_form, rhs_form);
    assert!(!lhs_form.is_zero());
    let difference = lhs_form.sub(&rhs_form).expect("sub");
    assert!(difference.is_zero());

    // CEP:NOTE: a nontrivial difference keeps the canonical order: x^2 - y^2
    // is [-y^2, x^2] under graded lex (both degree 2; the y-row is lex
    // smaller, so it sorts first).
    let p = vec![ring_atom(vars, 1, &[2, 0]), ring_atom(vars, -1, &[0, 2])];
    let form = normalize_ring(vars, &p).expect("normalize");
    assert_eq!(form.terms().len(), 2);
    assert_eq!(form.terms()[0].monomial.degrees(), &[0, 2]);
    assert_eq!(form.terms()[0].coeff, r(-1, 1));
    assert_eq!(form.terms()[1].monomial.degrees(), &[2, 0]);
    assert_eq!(form.terms()[1].coeff, r(1, 1));
}

// CEP:WHAT: Builds a ring presentation atom.
// CEP:WHY: Readable presentation construction.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn ring_atom(vars: u32, coeff: i64, degrees: &[u32]) -> RingAtom {
    RingAtom {
        coeff: Rational::from_int(coeff).expect("coeff"),
        degrees: {
            let _ = vars;
            degrees.to_vec()
        },
    }
}

#[test]
// CEP:WHAT: The graded-lex order is total and stable over a mixed term set.
// CEP:WHY: The canonical form's uniqueness rests on the total monomial order (Spec 22 section 3).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/polynomial.rs (CEP:EVIDENCE canonical_form_order_is_total).
// CEP:SECURITY: none.
fn canonical_form_order_is_total() {
    let vars = 3;
    let a = Monomial::new(vars, &[2, 0, 0]).expect("monomial");
    let b = Monomial::new(vars, &[1, 1, 0]).expect("monomial");
    let c = Monomial::new(vars, &[0, 0, 1]).expect("monomial");
    let d = Monomial::new(vars, &[0, 0, 0]).expect("monomial");
    // CEP:NOTE: degree 1 before degree 2 before degree 0 (ascending degree);
    // equal degrees tie by the lexicographically smaller row (xy before x^2).
    assert!(b < a);
    assert!(c < b);
    assert!(d < c);
    assert_eq!(
        a.cmp(&Monomial::new(vars, &[2, 0, 0]).expect("monomial")),
        core::cmp::Ordering::Equal
    );
    assert!(a.total_degree() == 2);
    assert!(d.is_constant());
    assert_eq!(Monomial::constant(vars).expect("monomial"), d);
}

#[test]
// CEP:WHAT: The abelian normalizer accepts linear presentations and collects coefficients.
// CEP:WHY: Abelian reasoning is exactly degree-1 normalization (design 28.6 item 18).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/polynomial.rs (CEP:EVIDENCE abelian_normalizes_linear).
// CEP:SECURITY: none.
fn abelian_normalizes_linear() {
    let vars = 2;
    let presentation = vec![
        ring_atom(vars, 3, &[1, 0]),
        ring_atom(vars, -5, &[1, 0]),
        ring_atom(vars, 2, &[0, 1]),
    ];
    let form = normalize_abelian(vars, &presentation).expect("normalize");
    assert_eq!(form.terms().len(), 2);
    // CEP:NOTE: the y-row [0,1] is lex smaller than the x-row [1,0], so the
    // +2y term sorts first.
    assert_eq!(form.terms()[0].coeff, r(2, 1));
    assert_eq!(form.terms()[0].monomial.degrees(), &[0, 1]);
    assert_eq!(form.terms()[1].coeff, r(-2, 1));
    assert_eq!(form.terms()[1].monomial.degrees(), &[1, 0]);
}

#[test]
// CEP:WHAT: The abelian normalizer rejects non-linear atoms and row-length mismatches loudly.
// CEP:WHY: The fragment rejection keeps the tactic's soundness domain explicit (design 28.6 item 18).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/polynomial.rs (CEP:EVIDENCE abelian_rejects_nonlinear).
// CEP:SECURITY: the loud rejection keeps non-linear input out of the abelian tactic.
fn abelian_rejects_nonlinear() {
    let vars = 2;
    let nonlinear = vec![ring_atom(vars, 1, &[2, 0]), ring_atom(vars, 1, &[0, 1])];
    expect_err(
        normalize_abelian(vars, &nonlinear),
        MathError::PolyShapeUnsupported,
    );
    // CEP:NOTE: a row length that does not match the variable count is the
    // same shape failure.
    let mismatched = vec![RingAtom {
        coeff: Rational::one(),
        degrees: vec![1],
    }];
    expect_err(
        normalize_abelian(vars, &mismatched),
        MathError::PolyShapeUnsupported,
    );
}

#[test]
// CEP:WHAT: The normalization-certificate replay accepts the true canonical form and rejects a tampered claim.
// CEP:WHY: The certificate discipline (design 28.6: every conclusion is verified before it enters the search).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: the replay is deterministic.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/polynomial.rs (CEP:EVIDENCE normalization_certificate_replay).
// CEP:SECURITY: the checker is the normalizer's trust boundary.
fn normalization_certificate_replay() {
    let vars = 2;
    let presentation = vec![
        ring_atom(vars, 2, &[1, 0]),
        ring_atom(vars, 3, &[0, 1]),
        ring_atom(vars, -2, &[1, 0]),
    ];
    let truth = normalize_ring(vars, &presentation).expect("normalize");
    assert!(verify_normalization(vars, &presentation, &truth).expect("verify"));
    // CEP:NOTE: the tampered claim flips one coefficient - the replay
    // detects it.
    let forged = Polynomial::from_terms(
        vars,
        vec![Term {
            monomial: Monomial::new(vars, &[0, 1]).expect("monomial"),
            coeff: r(7, 1),
        }],
    )
    .expect("polynomial");
    assert!(!verify_normalization(vars, &presentation, &forged).expect("verify"));
}

#[test]
// CEP:WHAT: FM decides a feasible triangle system Feasible.
// CEP:WHY: The complete-decision half of the elimination contract (Spec 22 section 4).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/fourier_motzkin.rs (CEP:EVIDENCE fm_decides_feasible_system).
// CEP:SECURITY: none.
fn fm_decides_feasible_system() {
    let vars = 2;
    let system = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[1, 1], -2, false),  // x + y <= 2
            atom(vars, &[-1, 0], 0, false),  // -x <= 0
            atom(vars, &[0, -1], 0, false),  // -y <= 0
            atom(vars, &[-1, -1], 0, false), // -x - y <= 0
        ],
    )
    .expect("system");
    assert!(matches!(
        system.eliminate().expect("eliminate"),
        FmOutcome::Feasible
    ));
}

#[test]
// CEP:WHAT: FM refutes an infeasible system and lands a certificate the checker accepts.
// CEP:WHY: The refutation half of the contract with the certificate discipline (design 28.6 items 5-6).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/fourier_motzkin.rs (CEP:EVIDENCE fm_refutes_with_certificate).
// CEP:SECURITY: the certificate is self-verified before the outcome leaves the engine.
fn fm_refutes_with_certificate() {
    let vars = 2;
    let system = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[1, 0], 0, false),  // x <= 0
            atom(vars, &[-1, 0], 1, false), // -x + 1 <= 0 (x >= 1)
        ],
    )
    .expect("system");
    let outcome = system.eliminate().expect("eliminate");
    let FmOutcome::Infeasible(cert) = outcome else {
        panic!("expected an infeasible outcome");
    };
    assert_eq!(cert.multipliers.len(), system.atom_count());
    assert!(farkas::verify(&system, &cert).is_ok());
    // CEP:NOTE: the certificate is x <= 0 with weight 1 and x >= 1 with
    // weight 1: the constant sum is -1 < 0.
    assert_eq!(cert.multipliers[0], r(1, 1));
    assert_eq!(cert.multipliers[1], r(1, 1));
}

#[test]
// CEP:WHAT: Strict inequalities compose: x < 0 and x > 1 refute, and the certificate needs the strictness rule.
// CEP:WHY: The strictness composition (any strict parent is strict) and the certificate's zero-constant case (Spec 22 section 5).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/fourier_motzkin.rs (CEP:EVIDENCE fm_strict_refutation).
// CEP:SECURITY: none.
fn fm_strict_refutation() {
    let vars = 1;
    let system = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[1], -1, true), // x < 1
            atom(vars, &[-1], 1, true), // x > 1
        ],
    )
    .expect("system");
    let outcome = system.eliminate().expect("eliminate");
    let FmOutcome::Infeasible(cert) = outcome else {
        panic!("expected an infeasible outcome");
    };
    assert!(farkas::verify(&system, &cert).is_ok());
}

#[test]
// CEP:WHAT: Dominance pruning: a dominated row is dropped without changing the decision, and the true-versus-false constant rows are handled correctly.
// CEP:WHY: The per-round pruning rule (design 28.6 item 5) with the zero-direction soundness case the implementation review caught (a true constant row must never prune a false one).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/fourier_motzkin.rs (CEP:EVIDENCE fm_prunes_dominated_rows).
// CEP:SECURITY: none.
fn fm_prunes_dominated_rows() {
    let vars = 1;
    // CEP:NOTE: x <= 1 is dominated by x <= 0 given x >= 0; the decision
    // (feasible: x = 0) is unchanged, and the refutation-free system ends
    // Feasible.
    let system = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[1], 0, false),
            atom(vars, &[-1], 0, false),
            atom(vars, &[1], -1, false),
        ],
    )
    .expect("system");
    assert!(matches!(
        system.eliminate().expect("eliminate"),
        FmOutcome::Feasible
    ));

    // CEP:NOTE: the zero-direction case: a true constant row beside a false
    // one still refutes (the pruning must not drop the false row).
    let contradiction = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[0], -1, false), // true: 0 <= 1
            atom(vars, &[0], 5, false),  // false: 0 <= -5
        ],
    )
    .expect("system");
    let outcome = contradiction.eliminate().expect("eliminate");
    let FmOutcome::Infeasible(cert) = outcome else {
        panic!("the false constant row must refute");
    };
    assert!(farkas::verify(&contradiction, &cert).is_ok());
}

#[test]
// CEP:WHAT: The checker accepts a hand-built valid certificate (independent of the elimination's provenance machinery).
// CEP:WHY: The accept path must work for certificates from any producer, not only the engine's own chain.
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/farkas.rs (CEP:EVIDENCE farkas_accepts_valid_certificate).
// CEP:SECURITY: none.
fn farkas_accepts_valid_certificate() {
    let vars = 1;
    let system = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[1], -2, false), // x <= 2
            atom(vars, &[-1], 3, false), // x >= 3
        ],
    )
    .expect("system");
    // CEP:NOTE: the hand-built witness: weights 1 and 1 give the variable
    // part 1 - 1 = 0 and the constant sum -2 - 3 = -5 < 0 - a contradiction.
    let cert = FarkasCertificate {
        multipliers: vec![r(1, 1), r(1, 1)],
    };
    assert!(farkas::verify(&system, &cert).is_ok());
    // CEP:NOTE: a rational weight also verifies: 1/2 and 1/2 halve both sums.
    let halved = FarkasCertificate {
        multipliers: vec![r(1, 2), r(1, 2)],
    };
    assert!(farkas::verify(&system, &halved).is_ok());
}

#[test]
// CEP:WHAT: A tampered multiplier (negated) is rejected as CertificateShape; a wrong-length vector too.
// CEP:WHY: The structural rejection half of the checker contract.
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/farkas.rs (CEP:EVIDENCE farkas_rejects_tampered_multiplier).
// CEP:SECURITY: forged certificates do not verify.
fn farkas_rejects_tampered_multiplier() {
    let vars = 1;
    let system = LinearSystem::new(
        vars,
        vec![atom(vars, &[1], 0, false), atom(vars, &[-1], 1, false)],
    )
    .expect("system");
    let FmOutcome::Infeasible(cert) = system.eliminate().expect("eliminate") else {
        panic!("expected a refutation");
    };
    // CEP:NOTE: negate one multiplier - the combination is no longer
    // non-negative, which is a structural rejection.
    let mut forged = cert.clone();
    forged.multipliers[0] = forged.multipliers[0].neg().expect("neg");
    expect_err(
        farkas::verify(&system, &forged),
        MathError::CertificateShape,
    );
    let mut short = cert.clone();
    short.multipliers.pop();
    expect_err(farkas::verify(&system, &short), MathError::CertificateShape);
    // CEP:NOTE: a zero-weight certificate certifies nothing: the combination
    // is vacuous (constant sum zero, no strict weight) - CertificateInvalid.
    let vacuous = FarkasCertificate {
        multipliers: vec![Rational::zero(); system.atom_count()],
    };
    expect_err(
        farkas::verify(&system, &vacuous),
        MathError::CertificateInvalid,
    );
}

#[test]
// CEP:WHAT: A structurally valid vector with a nonzero variable part or a non-contradicting constant is CertificateInvalid.
// CEP:WHY: The semantic rejection half of the checker contract (the recomputation catches forged weights).
// CEP:STATUS: complete
// CEP:FAILURE: panics on deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: cold/math/farkas.rs (CEP:EVIDENCE farkas_rejects_shape_corruption).
// CEP:SECURITY: forged certificates do not verify.
fn farkas_rejects_shape_corruption() {
    let vars = 1;
    let system = LinearSystem::new(
        vars,
        vec![atom(vars, &[1], 0, false), atom(vars, &[-1], 1, false)],
    )
    .expect("system");
    // CEP:NOTE: weight 1 on x <= 0 only: variable part nonzero -> invalid.
    let unbalanced = FarkasCertificate {
        multipliers: vec![r(1, 1), Rational::zero()],
    };
    expect_err(
        farkas::verify(&system, &unbalanced),
        MathError::CertificateInvalid,
    );
    // CEP:NOTE: weights 1 and 1 on a feasible pair (x <= 2, x >= 1): the
    // constant sum is positive -> invalid (no contradiction).
    let feasible = LinearSystem::new(
        vars,
        vec![atom(vars, &[1], -2, false), atom(vars, &[-1], 1, false)],
    )
    .expect("system");
    let forged = FarkasCertificate {
        multipliers: vec![r(1, 1), r(1, 1)],
    };
    expect_err(
        farkas::verify(&feasible, &forged),
        MathError::CertificateInvalid,
    );
}

// CEP:WHAT: The test-side evaluation of one atom at a witness point (the strict-aware semantics coeffs . x + constant <= 0, strict: < 0).
// CEP:WHY: The Feasible side's checker discipline: the pins replay the atom semantics over the engine's witness without sharing the engines' evaluation code paths.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture arithmetic failure (test code may fail loudly).
// CEP:ASSUMES: witness.len() == the atom's coefficient count.
// CEP:COST: linear in vars.
// CEP:EVIDENCE: used by this file and tests/property/math_property_test.rs.
// CEP:SECURITY: none.
fn witness_satisfies(atom: &LinearAtom, witness: &[Rational]) -> bool {
    let mut sum = atom.constant;
    for (slot, coeff) in atom.coeffs.iter().enumerate() {
        if coeff.is_zero() {
            continue;
        }
        let product = coeff.mul(&witness[slot]).expect("product");
        sum = sum.add(&product).expect("sum");
    }
    if atom.strict {
        sum.is_negative()
    } else {
        !sum.is_positive()
    }
}

#[test]
// CEP:WHAT: The simplex decides a feasible box system and returns a witness satisfying every atom (the witness self-check runs on this production path).
// CEP:WHY: The Feasible side of design 28.6 item 12: the witness-model extraction is the simplex engine's deliverable beyond FM (Spec 22 section 6), and the engine replays the atoms over the witness before returning it.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict or a violated witness.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/simplex.rs (CEP:EVIDENCE simplex_decides_feasible_with_witness) and cold/math/simplex.rs (check_witness).
// CEP:SECURITY: none.
fn simplex_decides_feasible_with_witness() {
    let vars = 3;
    let system = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[1, 0, 0], -5, false),  // x <= 5
            atom(vars, &[-1, 0, 0], 0, false),  // x >= 0
            atom(vars, &[0, 1, 0], -3, false),  // y <= 3
            atom(vars, &[0, -1, 0], -1, false), // y >= -1
            atom(vars, &[0, 0, 2], -4, false),  // 2z <= 4
        ],
    )
    .expect("system");
    match simplex::decide(&system).expect("decide") {
        SimplexOutcome::Feasible(witness) => {
            assert_eq!(witness.len(), 3);
            for a in system.atoms() {
                assert!(
                    witness_satisfies(a, &witness),
                    "the witness violates an atom"
                );
            }
        }
        other => panic!("expected a feasible witness, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The simplex refutes an infeasible system through the relaxed phase and the certificate re-verifies through the delivered checker arm.
// CEP:WHY: The Infeasible side of design 28.6 item 12: the certificate is the objective row's slack coefficients at the phase-1 optimum (Theorem 6.1) and shares the farkas::verify trust gate with FM (design 28.6 item 6).
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict or a certificate the checker rejects.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/simplex.rs (CEP:EVIDENCE simplex_refutes_with_certificate).
// CEP:SECURITY: no unverified refutation leaves the engine.
fn simplex_refutes_with_certificate() {
    let vars = 1;
    let system = LinearSystem::new(
        vars,
        vec![atom(vars, &[1], -2, false), atom(vars, &[-1], 3, false)],
    )
    .expect("system");
    match simplex::decide(&system).expect("decide") {
        SimplexOutcome::Infeasible(cert) => {
            assert_eq!(cert.multipliers.len(), system.atom_count());
            assert!(cert.multipliers.iter().all(|m| !m.is_negative()));
            farkas::verify(&system, &cert).expect("the certificate re-verifies");
        }
        other => panic!("expected a refutation, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: Strict atoms route through the strict phase: a strictly satisfiable system returns a strictly valid witness, and a system whose strict demand is unsatisfiable refutes with a zero-constant, strict-weighted certificate (the Theorem 5.1 second case).
// CEP:WHY: The strict phase (Spec 22 section 6's max-min auxiliary LP) is the simplex engine's completeness half over the strict fragment FM also decides; both sides replay through the checker discipline.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, a violated witness, or a rejected certificate.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/simplex.rs (CEP:EVIDENCE simplex_strict_refutation_through_t_phase).
// CEP:SECURITY: no unverified conclusion leaves the engine.
fn simplex_strict_refutation_through_t_phase() {
    let vars = 1;
    // CEP:NOTE: x <= 0 with the strict demand x < 0 is satisfiable (x = -1);
    // the strict phase must return a witness below zero.
    let satisfiable = LinearSystem::new(
        vars,
        vec![atom(vars, &[1], 0, false), atom(vars, &[1], 0, true)],
    )
    .expect("system");
    match simplex::decide(&satisfiable).expect("decide") {
        SimplexOutcome::Feasible(witness) => {
            assert!(
                witness_satisfies(&atom(vars, &[1], 0, true), &witness),
                "the witness does not satisfy the strict atom"
            );
        }
        other => panic!("expected a strict-feasible witness, got {:?}", other),
    }
    // CEP:NOTE: x <= 0 and x >= 0 with the strict demand x < 0 force x = 0,
    // which violates the strict atom: the strict phase's optimum is zero and
    // the certificate contradicts through the S = 0 strict-weight case.
    let refutable = LinearSystem::new(
        vars,
        vec![
            atom(vars, &[1], 0, false),
            atom(vars, &[-1], 0, false),
            atom(vars, &[1], 0, true),
        ],
    )
    .expect("system");
    match simplex::decide(&refutable).expect("decide") {
        SimplexOutcome::Infeasible(cert) => {
            farkas::verify(&refutable, &cert).expect("the certificate re-verifies");
            // CEP:NOTE: the strict atom carries positive weight (the
            // zero-constant contradiction case needs it).
            assert!(cert.multipliers[2].is_positive());
        }
        other => panic!("expected a strict refutation, got {:?}", other),
    }
}

// CEP:WHAT: Builds an atom with an exact rational constant.
// CEP:WHY: The branch-and-bound fixtures need non-integer bounds (fractional relaxations).
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure (test code may fail loudly).
// CEP:ASSUMES: none.
// CEP:COST: linear in vars.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn atom_r(vars: u32, coeffs: &[i64], constant: Rational, strict: bool) -> LinearAtom {
    let _ = vars;
    let coeffs = coeffs
        .iter()
        .map(|c| Rational::from_int(*c).expect("coeff"))
        .collect();
    LinearAtom {
        coeffs,
        constant,
        strict,
    }
}

#[test]
// CEP:WHAT: The branch-and-bound decides an integer-feasible system whose linear relaxation is fractional, exploring exactly the deterministic branch tree (root, floor child refuted by its relaxation, ceil child integral).
// CEP:WHY: The Feasible side of design 28.6 item 13: the largest-fraction branching on the fractional witness (x = 1/2) with the integer witness returned from the ceil side.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict or a non-integral witness.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/bnb.rs (CEP:EVIDENCE bnb_decides_integral_system).
// CEP:SECURITY: none.
fn bnb_decides_integral_system() {
    let vars = 2;
    let system = LinearSystem::new(
        vars,
        vec![
            atom_r(vars, &[-1, 0], r(1, 2), false), // x >= 1/2
            atom_r(vars, &[1, 0], r(-3, 2), false), // x <= 3/2
            atom(vars, &[-1, 1], 0, false),         // y <= x
        ],
    )
    .expect("system");
    match bnb::decide(&system).expect("decide") {
        BnbOutcome::Feasible(witness) => {
            assert_eq!(witness.len(), 2);
            assert!(witness.iter().all(|value| value.denominator() == 1));
            // CEP:NOTE: the deterministic tree returns the ceil side's
            // integral point (x = 1, y = 0).
            assert_eq!(witness[0], r(1, 1));
            assert_eq!(witness[1], r(0, 1));
            for a in system.atoms() {
                assert!(witness_satisfies(a, &witness), "witness violates an atom");
            }
        }
        other => panic!("expected an integral witness, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The branch-and-bound refutes an integer-infeasible system (the relaxation forces x = 1/2; both branch children are relaxation-infeasible) with both leaves counted.
// CEP:WHY: The Infeasible side of design 28.6 item 13: the exhausted tree is the integer refutation, and every leaf's relaxation refutation was self-verified by the simplex engine (the honest scoping of Spec 22 section 7).
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict or leaf count.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/bnb.rs (CEP:EVIDENCE bnb_refutes_integer_infeasible).
// CEP:SECURITY: none.
fn bnb_refutes_integer_infeasible() {
    // CEP:NOTE: x = 1/2 forced over the integers: the tightening box derives
    // x >= 1 and x <= 0 at the ROOT, so the emptied box refutes it without a
    // simplex call (the box argument is the leaf; count 1).
    let vars = 1;
    let system = LinearSystem::new(
        vars,
        vec![atom(vars, &[2], -1, false), atom(vars, &[-2], 1, false)],
    )
    .expect("system");
    match bnb::decide(&system).expect("decide") {
        BnbOutcome::Infeasible { refuted_leaves } => {
            assert_eq!(refuted_leaves, 1);
        }
        other => panic!("expected an integer refutation, got {:?}", other),
    }
    // CEP:NOTE: x + y = 3/2 over the non-negative integers: the box cannot
    // refute (x, y in [0, 1] with a fractional sum), so the tree branches and
    // every leaf's relaxation is simplex-refuted (certificate-verified).
    let vars = 2;
    let tree = LinearSystem::new(
        vars,
        vec![
            atom_r(vars, &[1, 1], r(3, 2), false),    // x + y <= 3/2
            atom_r(vars, &[-1, -1], r(-3, 2), false), // x + y >= 3/2
            atom(vars, &[1, 0], 0, false),            // x >= 0
            atom(vars, &[0, 1], 0, false),            // y >= 0
        ],
    )
    .expect("system");
    match bnb::decide(&tree).expect("decide") {
        BnbOutcome::Infeasible { refuted_leaves } => {
            // CEP:NOTE: the deterministic tree branches on the fractional
            // witness values; its two leaves mix the two sound prune kinds
            // (emptied tightening boxes and simplex-refuted relaxations),
            // both counted. The count is a fixed-seed-free constant of the
            // deterministic rules.
            assert_eq!(refuted_leaves, 2);
        }
        other => panic!("expected an integer refutation, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The tightening rounds: a bound chain whose propagation needs more rounds than kMaxBnbTightenRounds still decides soundly past the cap (the sound skip), and a chain short enough to reach the fixpoint prunes the root through the emptied box without a simplex call.
// CEP:WHY: kMaxBnbTightenRounds is an accelerator budget (Spec 22 section 7): the pin shows both behaviors - the fixpoint prune (refuted_leaves = 1) and the cap-exceeded run that still decides correctly.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict or leaf count.
// CEP:ASSUMES: none.
// CEP:COST: linear in the chain length.
// CEP:EVIDENCE: backs cold/math/bnb.rs (CEP:EVIDENCE bnb_tighten_rounds_exercised) and config/limits.rs (kMaxBnbTightenRounds).
// CEP:SECURITY: none.
fn bnb_tighten_rounds_exercised() {
    // CEP:NOTE: 12 variables with x0 <= 5 and x_{i+1} <= x_i - 1 and x11 >= 0:
    // the propagation reaches the fixpoint inside the round budget and the
    // emptied box (x11 <= -6 < 0) refutes the root box-only.
    let short_vars = 12u32;
    let mut atoms: Vec<LinearAtom> = vec![{
        let mut coeffs = vec![Rational::zero(); short_vars as usize];
        coeffs[0] = r(1, 1);
        LinearAtom {
            coeffs,
            constant: r(-5, 1),
            strict: false,
        }
    }];
    for i in 0..(short_vars - 1) {
        let mut coeffs = vec![Rational::zero(); short_vars as usize];
        coeffs[i as usize] = r(-1, 1);
        coeffs[i as usize + 1] = r(1, 1);
        atoms.push(LinearAtom {
            coeffs,
            constant: r(1, 1),
            strict: false,
        });
    }
    let mut high_last = vec![Rational::zero(); short_vars as usize];
    high_last[(short_vars - 1) as usize] = r(-1, 1);
    atoms.push(LinearAtom {
        coeffs: high_last,
        constant: Rational::zero(),
        strict: false,
    });
    let short = LinearSystem::new(short_vars, atoms).expect("system");
    match bnb::decide(&short).expect("decide") {
        BnbOutcome::Infeasible { refuted_leaves } => {
            assert_eq!(refuted_leaves, 1, "the emptied box prunes the root");
        }
        other => panic!("expected the box prune, got {:?}", other),
    }
    // CEP:NOTE: a 40-variable chain needs 39 propagation rounds, past the
    // cap; the run still decides (soundly skipping the remaining rounds).
    let long_vars = 40u32;
    let mut atoms: Vec<LinearAtom> = vec![{
        let mut coeffs = vec![Rational::zero(); long_vars as usize];
        coeffs[0] = r(1, 1);
        LinearAtom {
            coeffs,
            constant: r(-5, 1),
            strict: false,
        }
    }];
    for i in 0..(long_vars - 1) {
        let mut coeffs = vec![Rational::zero(); long_vars as usize];
        coeffs[i as usize] = r(-1, 1);
        coeffs[i as usize + 1] = r(1, 1);
        atoms.push(LinearAtom {
            coeffs,
            constant: r(1, 1),
            strict: false,
        });
    }
    let long = LinearSystem::new(long_vars, atoms).expect("system");
    match bnb::decide(&long).expect("decide") {
        BnbOutcome::Feasible(witness) => {
            assert!(witness.iter().all(|value| value.denominator() == 1));
        }
        other => panic!("expected a feasible decision past the cap, got {:?}", other),
    }
}

// CEP:WHAT: Builds a polynomial from (coefficient, exponent-row) pairs.
// CEP:WHY: Readable Groebner fixtures without nested slice literals.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: every row's length equals vars.
// CEP:COST: linear in the terms.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn poly_terms(vars: u32, atoms: &[(i64, Vec<u32>)]) -> Polynomial {
    let terms = atoms
        .iter()
        .map(|(c, row)| Term {
            monomial: Monomial::new(vars, row).expect("monomial"),
            coeff: Rational::from_int(*c).expect("coeff"),
        })
        .collect();
    Polynomial::from_terms(vars, terms).expect("polynomial")
}

#[test]
// CEP:WHAT: The Groebner engine decides an ideal-membership case exactly: over the generators x - y and y - 1, the target 5x - 3y - 2xy = (5 - 2y)(x - y) - 2y(y - 1) comes out Member with exactly those cofactors, the basis has the two phase-A elements, and the checker replays the expansion.
// CEP:WHY: The Member arm of design 28.6's certificate discipline (Spec 22 section 8): the cofactor vector is the membership witness, and the exact values pin the deterministic first-divisor reduction end to end.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, cofactor values, basis size, or checker verdict.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/groebner.rs (CEP:EVIDENCE groebner_decides_ideal_membership).
// CEP:SECURITY: none.
fn groebner_decides_ideal_membership() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = poly_terms(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = poly_terms(vars, &[(5, vec![1, 0]), (-3, vec![0, 1]), (-2, vec![1, 1])]); // 5x - 3y - 2xy
    match groebner::solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve") {
        GroebnerOutcome::Member { cofactors, basis } => {
            assert_eq!(cofactors.len(), 2);
            assert_eq!(
                cofactors[0],
                poly_terms(vars, &[(5, vec![0, 0]), (-2, vec![0, 1])])
            );
            assert_eq!(cofactors[1], poly_terms(vars, &[(-2, vec![0, 1])]));
            assert_eq!(basis.elements.len(), 2);
            assert!(
                groebner::verify_membership(vars, &[f1, f2], &target, &cofactors).expect("verify")
            );
        }
        other => panic!("expected a membership decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Groebner engine refutes a non-membership case exactly: over xy - 1 and x^2 - 1, the target x^3 - y^2 (which vanishes at the common zero (1, 1) but not at (-1, -1)) comes out NotMember with exactly the normal form y - 1 against the four-element basis the pair loop completed, and the four-part checker accepts the certificate.
// CEP:WHY: The NotMember arm of design 28.6's certificate discipline (Spec 22 section 8): the nonzero normal form is the canonical counter-witness, its non-membership resting on the replayed basis verification.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, normal form, basis size, or checker verdict.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/groebner.rs (CEP:EVIDENCE groebner_refutes_nonmembership).
// CEP:SECURITY: none.
fn groebner_refutes_nonmembership() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 1]), (-1, vec![0, 0])]); // xy - 1
    let f2 = poly_terms(vars, &[(1, vec![2, 0]), (-1, vec![0, 0])]); // x^2 - 1
    let target = poly_terms(vars, &[(1, vec![3, 0]), (-1, vec![0, 2])]); // x^3 - y^2
    match groebner::solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve") {
        GroebnerOutcome::NotMember { normal_form, basis } => {
            assert_eq!(
                normal_form,
                poly_terms(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])])
            );
            assert_eq!(basis.elements.len(), 4);
            assert!(
                groebner::verify_nonmembership(vars, &[f1, f2], &target, &normal_form, &basis)
                    .expect("verify")
            );
        }
        other => panic!("expected a non-membership decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Buchberger pair loop completes the basis: over xy - 1 and x^2 - 1 the S-polynomial y - x and the second addition 1 - y^2 join the phase-A pair (final size four, six pairs processed), and the membership case 5xy + y - x - 5 = (x + 5)(xy - 1) - y(x^2 - 1) comes out Member with exactly those cofactors.
// CEP:WHY: The pair loop is the algorithm's completion step (Spec 22 section 8): without it the basis would not be Groebner and the membership decisions could not be trusted; the exact cofactor values pin the S-polynomial bookkeeping.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong basis size, verdict, cofactor values, or checker verdict.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/groebner.rs (CEP:EVIDENCE groebner_pair_loop_adds_basis_elements).
// CEP:SECURITY: none.
fn groebner_pair_loop_adds_basis_elements() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 1]), (-1, vec![0, 0])]); // xy - 1
    let f2 = poly_terms(vars, &[(1, vec![2, 0]), (-1, vec![0, 0])]); // x^2 - 1
    let target = poly_terms(
        vars,
        &[
            (5, vec![1, 1]),
            (1, vec![0, 1]),
            (-1, vec![1, 0]),
            (-5, vec![0, 0]),
        ],
    ); // 5xy + y - x - 5
    match groebner::solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve") {
        GroebnerOutcome::Member { cofactors, basis } => {
            assert_eq!(basis.elements.len(), 4);
            assert_eq!(cofactors.len(), 2);
            assert_eq!(
                cofactors[0],
                poly_terms(vars, &[(1, vec![1, 0]), (5, vec![0, 0])])
            );
            assert_eq!(cofactors[1], poly_terms(vars, &[(-1, vec![0, 1])]));
            assert!(
                groebner::verify_membership(vars, &[f1, f2], &target, &cofactors).expect("verify")
            );
        }
        other => panic!("expected a membership decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Groebner checker's accept and reject paths: a scaled cofactor and a tampered normal form are rejected (false), a wrong cofactor count and a truncated basis cofactor vector are the loud CertificateShape, a swapped basis cofactor vector and a non-Groebner partial basis are rejected by the replays.
// CEP:WHY: The checkers are the trust boundary of the Groebner claims (design 28.6, Spec 19's replay discipline): every defective certificate must land in its named rejection path, never a silent pass.
// CEP:STATUS: complete
// CEP:FAILURE: panics on any unexpected accept, reject, or error kind.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/groebner.rs (CEP:EVIDENCE groebner_certificate_replay_paths).
// CEP:SECURITY: the rejection paths are the security surface of the certificate claims.
fn groebner_certificate_replay_paths() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 1]), (-1, vec![0, 0])]); // xy - 1
    let f2 = poly_terms(vars, &[(1, vec![2, 0]), (-1, vec![0, 0])]); // x^2 - 1
    let member_target = poly_terms(
        vars,
        &[
            (5, vec![1, 1]),
            (1, vec![0, 1]),
            (-1, vec![1, 0]),
            (-5, vec![0, 0]),
        ],
    );
    let not_member_target = poly_terms(vars, &[(1, vec![3, 0]), (-1, vec![0, 2])]);
    let member = groebner::solve(vars, &[f1.clone(), f2.clone()], &member_target).expect("solve");
    let not_member =
        groebner::solve(vars, &[f1.clone(), f2.clone()], &not_member_target).expect("solve");
    let (member_cofactors, member_basis) = match &member {
        GroebnerOutcome::Member { cofactors, basis } => (cofactors.clone(), basis.clone()),
        other => panic!("expected a membership decision, got {:?}", other),
    };
    let (normal_form, basis) = match &not_member {
        GroebnerOutcome::NotMember { normal_form, basis } => (normal_form.clone(), basis.clone()),
        other => panic!("expected a non-membership decision, got {:?}", other),
    };
    // CEP:NOTE: the honest certificates replay (accept).
    assert!(groebner::verify_membership(
        vars,
        &[f1.clone(), f2.clone()],
        &member_target,
        &member_cofactors
    )
    .expect("verify"));
    assert!(groebner::verify_nonmembership(
        vars,
        &[f1.clone(), f2.clone()],
        &not_member_target,
        &normal_form,
        &basis
    )
    .expect("verify"));
    // CEP:NOTE: a scaled cofactor breaks the expansion identity (reject).
    let mut scaled = member_cofactors.clone();
    scaled[0] = scaled[0]
        .scale(&Rational::from_int(3).expect("3"))
        .expect("scale");
    assert!(
        !groebner::verify_membership(vars, &[f1.clone(), f2.clone()], &member_target, &scaled)
            .expect("verify")
    );
    // CEP:NOTE: a wrong cofactor count is the loud shape rejection.
    expect_err(
        groebner::verify_membership(
            vars,
            &[f1.clone(), f2.clone()],
            &member_target,
            &member_cofactors[..1],
        ),
        MathError::CertificateShape,
    );
    // CEP:NOTE: a tampered normal form is rejected by the reduction replay.
    let tampered = normal_form
        .add(&poly_terms(vars, &[(1, vec![0, 0])]))
        .expect("add");
    assert!(!groebner::verify_nonmembership(
        vars,
        &[f1.clone(), f2.clone()],
        &not_member_target,
        &tampered,
        &basis
    )
    .expect("verify"));
    // CEP:NOTE: a swapped basis cofactor vector breaks the containment expansion (reject).
    let mut swapped = basis.clone();
    swapped.generator_cofactors.swap(0, 1);
    assert!(!groebner::verify_nonmembership(
        vars,
        &[f1.clone(), f2.clone()],
        &not_member_target,
        &normal_form,
        &swapped
    )
    .expect("verify"));
    // CEP:NOTE: a truncated inner cofactor vector is the loud shape rejection.
    let mut truncated = basis.clone();
    truncated.generator_cofactors[0].pop();
    expect_err(
        groebner::verify_nonmembership(
            vars,
            &[f1.clone(), f2.clone()],
            &not_member_target,
            &normal_form,
            &truncated,
        ),
        MathError::CertificateShape,
    );
    // CEP:NOTE: a partial basis (one element, its honest cofactor) fails part 2 - the
    // dropped generator does not reduce to zero modulo it (reject, not error).
    let partial_basis = member_basis.elements[..1].to_vec();
    let partial_cof = member_basis.generator_cofactors[..1].to_vec();
    let partial = mapt::cold::math::groebner::GroebnerBasis {
        elements: partial_basis,
        generator_cofactors: partial_cof,
    };
    assert!(!groebner::verify_nonmembership(
        vars,
        &[f1.clone(), f2.clone()],
        &member_target,
        &poly_terms(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]),
        &partial
    )
    .expect("verify"));
}

#[test]
// CEP:WHAT: The zero-ideal edge: all-zero generators leave the basis empty - the zero target is a Member with all-zero cofactors, a nonzero target is a NotMember whose normal form is the target itself, and a dropped zero generator keeps the cofactor indexing over the original generators (the second generator's unit cofactor).
// CEP:WHY: The empty-basis paths of both arms and the verifiers must stay sound at the degenerate end of the fragment (Spec 22 section 8); a silent mis-indexed cofactor vector here would corrupt every witness.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, cofactor values, basis size, or checker verdict.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/groebner.rs (CEP:EVIDENCE groebner_zero_generators_edge).
// CEP:SECURITY: none.
fn groebner_zero_generators_edge() {
    let vars = 2u32;
    let zero = Polynomial::zero(vars).expect("zero");
    let f2 = poly_terms(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
                                                                     // CEP:NOTE: the empty ideal {0}: the zero target is a member, x is not.
    let zero_target = Polynomial::zero(vars).expect("zero");
    match groebner::solve(vars, &[zero.clone(), zero.clone()], &zero_target).expect("solve") {
        GroebnerOutcome::Member { cofactors, basis } => {
            assert_eq!(basis.elements.len(), 0);
            assert_eq!(cofactors.len(), 2);
            assert!(cofactors.iter().all(|c| c.is_zero()));
            assert!(groebner::verify_membership(
                vars,
                &[zero.clone(), zero.clone()],
                &zero_target,
                &cofactors
            )
            .expect("verify"));
        }
        other => panic!("expected a membership decision, got {:?}", other),
    }
    let x = poly_terms(vars, &[(1, vec![1, 0])]);
    match groebner::solve(vars, &[zero.clone(), zero.clone()], &x.clone()).expect("solve") {
        GroebnerOutcome::NotMember { normal_form, basis } => {
            assert_eq!(normal_form, x);
            assert_eq!(basis.elements.len(), 0);
            assert!(groebner::verify_nonmembership(
                vars,
                &[zero.clone(), zero.clone()],
                &x,
                &normal_form,
                &basis
            )
            .expect("verify"));
        }
        other => panic!("expected a non-membership decision, got {:?}", other),
    }
    // CEP:NOTE: a dropped zero generator keeps the cofactor vector indexed over the
    // original generators: y - 1 is a member with cofactors [0, 1].
    let target = poly_terms(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]);
    match groebner::solve(vars, &[zero.clone(), f2.clone()], &target.clone()).expect("solve") {
        GroebnerOutcome::Member { cofactors, basis } => {
            assert_eq!(basis.elements.len(), 1);
            assert!(cofactors[0].is_zero());
            assert_eq!(cofactors[1], poly_terms(vars, &[(1, vec![0, 0])]));
            assert!(
                groebner::verify_membership(vars, &[zero, f2], &target, &cofactors)
                    .expect("verify")
            );
        }
        other => panic!("expected a membership decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Groebner decision is deterministic: two solves over the same generators and target return structurally identical outcomes, and the injectable-for-tests entry at production budgets returns the same outcome as the production entry.
// CEP:WHY: The replay discipline (Spec 19, CEP&CC 38.10) rests on the solve's determinism: the same inputs must produce the same basis, cofactors, and normal form, or the checkers' replays would not pin the claims.
// CEP:STATUS: complete
// CEP:FAILURE: panics on any structural deviation between the runs.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/groebner.rs (CEP:EVIDENCE groebner_solve_is_deterministic) and its CEP:HPC-DETERMINISM note.
// CEP:SECURITY: none.
fn groebner_solve_is_deterministic() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 1]), (-1, vec![0, 0])]); // xy - 1
    let f2 = poly_terms(vars, &[(1, vec![2, 0]), (-1, vec![0, 0])]); // x^2 - 1
    let target = poly_terms(vars, &[(1, vec![3, 0]), (-1, vec![0, 2])]); // x^3 - y^2
    let first = groebner::solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve");
    let second = groebner::solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve");
    assert_eq!(first, second);
    let injected = groebner::solve_with_budgets(
        vars,
        &[f1.clone(), f2.clone()],
        &target,
        mapt_config::limits::kMaxGroebnerPairs,
        mapt_config::limits::kMaxGroebnerBasisSize,
        mapt_config::limits::kMaxGroebnerReductionSteps,
    )
    .expect("solve");
    assert_eq!(first, injected);
}

#[test]
// CEP:WHAT: The F4 engine decides an ideal-membership case exactly: over x - y and y - 1 the target 5x - 3y - 2xy comes out Member with exactly the cofactors (5 - 2y, -2y) against the two-element phase-A basis, the block matrix measured at 4x4 with 6 post-reduction nonzeros and 6 row operations, and the shared checker replays the expansion.
// CEP:WHY: The F4 Member arm of design 28.6's certificate discipline (Spec 22 section 8, Theorem 8.4): the exact values are cross-verified against an independent Python model of the same algorithm (exact rationals, the same monomial order, the same block and echelon rules), so the pin pins the matrix machinery end to end.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, cofactor values, basis size, stats, or checker verdict.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/f4.rs (CEP:EVIDENCE f4_decides_membership_exactly).
// CEP:SECURITY: none.
fn f4_decides_membership_exactly() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = poly_terms(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = poly_terms(vars, &[(5, vec![1, 0]), (-3, vec![0, 1]), (-2, vec![1, 1])]); // 5x - 3y - 2xy
    match f4::f4_solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve") {
        F4Outcome::Member {
            cofactors,
            basis,
            stats,
        } => {
            assert_eq!(cofactors.len(), 2);
            assert_eq!(
                cofactors[0],
                poly_terms(vars, &[(5, vec![0, 0]), (-2, vec![0, 1])])
            );
            assert_eq!(cofactors[1], poly_terms(vars, &[(-2, vec![0, 1])]));
            assert_eq!(basis.elements.len(), 2);
            assert_eq!(
                stats,
                f4::F4Stats {
                    matrices: 1,
                    max_rows: 4,
                    max_columns: 4,
                    total_nonzeros: 6,
                    total_row_ops: 6,
                }
            );
            assert!(
                groebner::verify_membership(vars, &[f1, f2], &target, &cofactors).expect("verify")
            );
        }
        other => panic!("expected a membership decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The F4 engine refutes a non-membership case exactly: over xy - 1 and x^2 - 1 the target x^3 - y^2 comes out NotMember with exactly the normal form y - 1 against the four-element basis the block loop completed (xy - 1, x^2 - 1, x - y, y^2 - 1 in delivery order), the five matrices measured at a 6x4 peak with 18 post-reduction nonzeros and 18 row operations, and the shared four-part checker accepts the certificate.
// CEP:WHY: The F4 NotMember arm of design 28.6's certificate discipline (Spec 22 section 8, Theorem 8.4): the F4 basis differs from the Buchberger driver's (associates in a different order), so the engine's own exact outputs are pinned per engine - all cross-verified against the independent Python model.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, normal form, basis elements, stats, or checker verdict.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/f4.rs (CEP:EVIDENCE f4_refutes_nonmembership_exactly).
// CEP:SECURITY: none.
fn f4_refutes_nonmembership_exactly() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 1]), (-1, vec![0, 0])]); // xy - 1
    let f2 = poly_terms(vars, &[(1, vec![2, 0]), (-1, vec![0, 0])]); // x^2 - 1
    let target = poly_terms(vars, &[(1, vec![3, 0]), (-1, vec![0, 2])]); // x^3 - y^2
    match f4::f4_solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve") {
        F4Outcome::NotMember {
            normal_form,
            basis,
            stats,
        } => {
            assert_eq!(
                normal_form,
                poly_terms(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])])
            );
            assert_eq!(basis.elements.len(), 4);
            assert_eq!(basis.elements[0], f1);
            assert_eq!(basis.elements[1], f2);
            assert_eq!(
                basis.elements[2],
                poly_terms(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])])
            ); // x - y
            assert_eq!(
                basis.elements[3],
                poly_terms(vars, &[(1, vec![0, 2]), (-1, vec![0, 0])])
            ); // y^2 - 1
            assert_eq!(
                stats,
                f4::F4Stats {
                    matrices: 5,
                    max_rows: 6,
                    max_columns: 4,
                    total_nonzeros: 18,
                    total_row_ops: 18,
                }
            );
            assert!(
                groebner::verify_nonmembership(vars, &[f1, f2], &target, &normal_form, &basis)
                    .expect("verify")
            );
        }
        other => panic!("expected a non-membership decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The two engines' bases of the same ideal contain one another: every F4 basis element reduces to zero modulo the Buchberger basis and every Buchberger element reduces to zero modulo the F4 basis (the public reduction replay over the delivered bases).
// CEP:WHY: F4 and Buchberger run different addition orders and deliver associate-in-different-order elements; mutual reduction-to-zero between two Groebner bases is exactly the same-ideal statement (Theorem 8.2), so the pin proves the batch engine computes the same ideal - the strongest structural cross-check short of the verdict agreement the property family generalizes.
// CEP:STATUS: complete
// CEP:FAILURE: panics on any non-zero cross-reduction.
// CEP:ASSUMES: none.
// CEP:COST: linear in the elements.
// CEP:EVIDENCE: backs cold/math/f4.rs (CEP:EVIDENCE f4_basis_matches_buchberger_ideal) and cold/math/groebner.rs (reduce_against).
// CEP:SECURITY: none.
fn f4_basis_matches_buchberger_ideal() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 1]), (-1, vec![0, 0])]); // xy - 1
    let f2 = poly_terms(vars, &[(1, vec![2, 0]), (-1, vec![0, 0])]); // x^2 - 1
    let probe = poly_terms(vars, &[(1, vec![3, 0]), (-1, vec![0, 2])]); // x^3 - y^2
    let buchberger = match groebner::solve(vars, &[f1.clone(), f2.clone()], &probe).expect("solve")
    {
        GroebnerOutcome::NotMember { basis, .. } => basis,
        other => panic!("expected a non-membership decision, got {:?}", other),
    };
    let batch = match f4::f4_solve(vars, &[f1.clone(), f2.clone()], &probe).expect("solve") {
        F4Outcome::NotMember { basis, .. } => basis,
        other => panic!("expected a non-membership decision, got {:?}", other),
    };
    for element in &batch.elements {
        let nf = groebner::reduce_against(element, &buchberger).expect("reduce");
        assert!(nf.is_zero(), "an F4 element survived the Buchberger basis");
    }
    for element in &buchberger.elements {
        let nf = groebner::reduce_against(element, &batch).expect("reduce");
        assert!(nf.is_zero(), "a Buchberger element survived the F4 basis");
    }
}

#[test]
// CEP:WHAT: The F4 run's measurement stats are recorded and deterministic: two solves over the same generators and target return structurally identical outcomes (the stats included, all five counters equal), and the injectable entry at production budgets returns the same outcome.
// CEP:WHY: The ticket's reduction-matrix measurement discipline makes the stats part of the evidence, so they must be deterministic like every other engine output (CEP&CC 38.10) - a counter that drifts between runs is a defect the pin catches.
// CEP:STATUS: complete
// CEP:FAILURE: panics on any structural deviation between the runs.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/f4.rs (CEP:EVIDENCE f4_stats_are_recorded_and_deterministic) and its CEP:HPC-DETERMINISM note.
// CEP:SECURITY: none.
fn f4_stats_are_recorded_and_deterministic() {
    let vars = 2u32;
    let f1 = poly_terms(vars, &[(1, vec![1, 1]), (-1, vec![0, 0])]); // xy - 1
    let f2 = poly_terms(vars, &[(1, vec![2, 0]), (-1, vec![0, 0])]); // x^2 - 1
    let target = poly_terms(vars, &[(1, vec![3, 0]), (-1, vec![0, 2])]); // x^3 - y^2
    let first = f4::f4_solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve");
    let second = f4::f4_solve(vars, &[f1.clone(), f2.clone()], &target).expect("solve");
    assert_eq!(first, second);
    match &first {
        F4Outcome::NotMember { stats, .. } => {
            assert!(stats.matrices >= 1);
            assert!(stats.max_rows >= 1);
            assert!(stats.max_columns >= 1);
            assert!(stats.total_nonzeros > 0);
            assert!(stats.total_row_ops > 0);
        }
        other => panic!("expected a non-membership decision, got {:?}", other),
    }
    let injected = f4::f4_solve_with_budgets(
        vars,
        &[f1.clone(), f2.clone()],
        &target,
        mapt_config::limits::kMaxGroebnerPairs,
        mapt_config::limits::kMaxGroebnerBasisSize,
        mapt_config::limits::kMaxGroebnerReductionSteps,
        mapt_config::limits::kMaxF4MatrixRows,
        mapt_config::limits::kMaxF4MatrixColumns,
    )
    .expect("solve");
    assert_eq!(first, injected);
}

#[test]
// CEP:WHAT: The F4 engine's zero-ideal edge: all-zero generators leave the basis empty with zero matrices recorded - the zero target is a Member with all-zero cofactors, a nonzero target is a NotMember whose normal form is the target itself - and both certificates replay through the shared checkers.
// CEP:WHY: The empty-basis paths of both arms, the verifiers, and the stats counters must stay sound at the degenerate end of the fragment (Spec 22 section 8); the zero-matrix stats are the honest measurement of a run with no batch work.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, cofactor values, basis size, stats, or checker verdict.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/f4.rs (CEP:EVIDENCE f4_zero_generators_edge).
// CEP:SECURITY: none.
fn f4_zero_generators_edge() {
    let vars = 2u32;
    let zero = Polynomial::zero(vars).expect("zero");
    let zero_target = Polynomial::zero(vars).expect("zero");
    match f4::f4_solve(vars, &[zero.clone(), zero.clone()], &zero_target).expect("solve") {
        F4Outcome::Member {
            cofactors,
            basis,
            stats,
        } => {
            assert_eq!(basis.elements.len(), 0);
            assert_eq!(cofactors.len(), 2);
            assert!(cofactors.iter().all(|c| c.is_zero()));
            assert_eq!(
                stats,
                f4::F4Stats {
                    matrices: 0,
                    max_rows: 0,
                    max_columns: 0,
                    total_nonzeros: 0,
                    total_row_ops: 0,
                }
            );
            assert!(groebner::verify_membership(
                vars,
                &[zero.clone(), zero.clone()],
                &zero_target,
                &cofactors
            )
            .expect("verify"));
        }
        other => panic!("expected a membership decision, got {:?}", other),
    }
    let x = poly_terms(vars, &[(1, vec![1, 0])]);
    match f4::f4_solve(vars, &[zero.clone(), zero.clone()], &x.clone()).expect("solve") {
        F4Outcome::NotMember {
            normal_form,
            basis,
            stats,
        } => {
            assert_eq!(normal_form, x);
            assert_eq!(basis.elements.len(), 0);
            assert_eq!(
                stats,
                f4::F4Stats {
                    matrices: 0,
                    max_rows: 0,
                    max_columns: 0,
                    total_nonzeros: 0,
                    total_row_ops: 0,
                }
            );
            assert!(groebner::verify_nonmembership(
                vars,
                &[zero.clone(), zero.clone()],
                &x,
                &normal_form,
                &basis
            )
            .expect("verify"));
        }
        other => panic!("expected a non-membership decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Cooper engine decides a feasible quantified system exactly: over the mask (x0 quantified, x1 free) with the atoms x0 <= x1 + 1 and 0 <= x0, the outcome is Feasible with all four Ferrante-Rackoff candidates feasible - the four projections in delivery order with the first projection's atoms exactly ([0,0], -1) and ([0,-1], 0), the measured stats (4 candidates, 4 feasible, 8 substitutions, 4 final disjuncts), and the witness satisfying the original system.
// CEP:WHY: The Feasible arm of design 28.6's QE discipline (Spec 22 section 9, Theorem 9.2): the exact projections and stats are cross-verified against an independent Python model of the same algorithm (exact rationals, the same candidate order, the same mini-Fourier-Motzkin feasibility), so the pin pins the elimination end to end.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, projection count or content, stats, or witness validity.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/cooper.rs (CEP:EVIDENCE cooper_decides_feasible_with_projections).
// CEP:SECURITY: none.
fn cooper_decides_feasible_with_projections() {
    let vars = 2u32;
    let a1 = atom(vars, &[1, -1], -1, false); // x0 <= x1 + 1
    let a2 = atom(vars, &[-1, 0], 0, false); // 0 <= x0
    let system = LinearSystem::new(vars, vec![a1, a2]).expect("system");
    match cooper::cooper_solve(&system, &[true, false]).expect("solve") {
        CooperOutcome::Feasible {
            witness,
            projections,
            stats,
        } => {
            assert_eq!(projections.len(), 4);
            let first = LinearSystem::new(
                vars,
                vec![
                    atom(vars, &[0, 0], -1, false),
                    atom(vars, &[0, -1], 0, false),
                ],
            )
            .expect("system");
            assert_eq!(projections[0], first);
            for p in &projections {
                for a in p.atoms() {
                    assert!(a.coeffs[0].is_zero(), "a projection kept an x0 column");
                }
            }
            assert_eq!(
                stats,
                cooper::CooperStats {
                    eliminations: 1,
                    candidates: 4,
                    feasible_candidates: 4,
                    substitutions: 8,
                    disjuncts_final: 4,
                }
            );
            for a in system.atoms() {
                let mut value = a.constant;
                for (c, v) in a.coeffs.iter().zip(witness.iter()) {
                    value = value.add(&c.mul(v).expect("mul")).expect("add");
                }
                assert!(
                    value.numerator() <= 0,
                    "the witness violates an original atom"
                );
            }
        }
        other => panic!("expected a feasible decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Cooper engine refutes an infeasible quantified system exactly: over x0 <= x1 and x0 >= x1 + 2 every one of the four candidates is infeasible, the Refuted outcome carries exactly four refutation leaves, every leaf's Farkas certificate replays through the shared checker against its leaf system, and the stats show the exhaustive enumeration (4 candidates, 0 feasible, 0 final disjuncts).
// CEP:WHY: The Refuted arm of design 28.6's QE discipline (Spec 22 section 9, Theorem 9.1's contrapositive): the per-candidate certificates are the replayable record of the exhaustive refutation, each independently checkable.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, leaf count, a failed certificate replay, or stats deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/cooper.rs (CEP:EVIDENCE cooper_refutes_with_certificates).
// CEP:SECURITY: none.
fn cooper_refutes_with_certificates() {
    let vars = 2u32;
    let b1 = atom(vars, &[1, -1], 0, false); // x0 <= x1
    let b2 = atom(vars, &[-1, 1], 2, false); // x0 >= x1 + 2
    let system = LinearSystem::new(vars, vec![b1, b2]).expect("system");
    match cooper::cooper_solve(&system, &[true, false]).expect("solve") {
        CooperOutcome::Refuted { refutations, stats } => {
            assert_eq!(refutations.len(), 4);
            for (leaf, cert) in &refutations {
                farkas::verify(leaf, cert).expect("verify");
                for a in leaf.atoms() {
                    assert!(a.coeffs[0].is_zero(), "a leaf kept an x0 column");
                }
            }
            assert_eq!(
                stats,
                cooper::CooperStats {
                    eliminations: 1,
                    candidates: 4,
                    feasible_candidates: 0,
                    substitutions: 8,
                    disjuncts_final: 0,
                }
            );
        }
        other => panic!("expected a refutation, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Cooper engine eliminates two quantified variables: over three variables with x0 and x1 quantified and four atoms, the run performs two elimination rounds through 38 candidate decisions (six then thirty-two, one infeasible in the first round) and delivers the 27-disjunct projection with the first projection's atoms exactly ([0,0,0], -3), ([0,0,0], -1), ([0,0,-1], -1), ([0,0,0], -1) and the full measured stats (38 candidates, 32 feasible, 152 substitutions, 27 final disjuncts), all cross-verified against the independent Python model's per-round counts.
// CEP:WHY: The multi-variable elimination path (the DNF widening across rounds): the exact projection count and stats are cross-verified against the independent Python model, pinning the round composition and the deterministic candidate order end to end.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, projection count or content, or stats deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/cooper.rs (CEP:EVIDENCE cooper_eliminates_two_variables).
// CEP:SECURITY: none.
fn cooper_eliminates_two_variables() {
    let vars = 3u32;
    let c1 = atom(vars, &[1, 1, -1], -3, false);
    let c2 = atom(vars, &[-1, 0, 0], -1, false);
    let c3 = atom(vars, &[0, -1, 0], -1, false);
    let c4 = atom(vars, &[1, 1, -1], -1, false);
    let system = LinearSystem::new(vars, vec![c1, c2, c3, c4]).expect("system");
    match cooper::cooper_solve(&system, &[true, true, false]).expect("solve") {
        CooperOutcome::Feasible {
            witness,
            projections,
            stats,
        } => {
            assert_eq!(projections.len(), 27);
            let first = LinearSystem::new(
                vars,
                vec![
                    atom(vars, &[0, 0, 0], -3, false),
                    atom(vars, &[0, 0, 0], -1, false),
                    atom(vars, &[0, 0, -1], -1, false),
                    atom(vars, &[0, 0, 0], -1, false),
                ],
            )
            .expect("system");
            assert_eq!(projections[0], first);
            assert_eq!(
                stats,
                cooper::CooperStats {
                    eliminations: 2,
                    candidates: 38,
                    feasible_candidates: 32,
                    substitutions: 152,
                    disjuncts_final: 27,
                }
            );
            for a in system.atoms() {
                let mut value = a.constant;
                for (c, v) in a.coeffs.iter().zip(witness.iter()) {
                    value = value.add(&c.mul(v).expect("mul")).expect("add");
                }
                assert!(
                    value.numerator() <= 0,
                    "the witness violates an original atom"
                );
            }
        }
        other => panic!("expected a feasible decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Cooper engine's witness comes from the midpoint candidate when the unit shifts cannot witness: over x0 >= 12/5, x0 <= 5/2, and x0 < 5/2 the shifts u - 1 and l + 1 are all infeasible and the surviving chain is the lower-upper midpoint 49/20, so the witness's quantified value is exactly 49/20 with two surviving projections.
// CEP:WHY: The load-bearing candidate of Theorem 9.1 (the sliver case the pure shifts cannot cover): the exact witness value pins the midpoint enumeration and the completeness argument's live case, cross-verified against the independent Python model.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, witness value, projection count, or stats deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/cooper.rs (CEP:EVIDENCE cooper_needs_the_midpoint_candidate) and Spec 22 Theorem 9.1.
// CEP:SECURITY: none.
fn cooper_needs_the_midpoint_candidate() {
    let vars = 2u32;
    let d1 = atom(vars, &[-10, 0], 24, false); // x0 >= 12/5
    let d2 = atom(vars, &[10, 0], -25, false); // x0 <= 5/2
    let d3 = atom(vars, &[10, 0], -25, true); // x0 < 5/2
    let system = LinearSystem::new(vars, vec![d1, d2, d3]).expect("system");
    match cooper::cooper_solve(&system, &[true, false]).expect("solve") {
        CooperOutcome::Feasible {
            witness,
            projections,
            stats,
        } => {
            assert_eq!(witness[0], Rational::new(49, 20).expect("rational"));
            assert_eq!(projections.len(), 2);
            assert_eq!(
                stats,
                cooper::CooperStats {
                    eliminations: 1,
                    candidates: 6,
                    feasible_candidates: 2,
                    substitutions: 18,
                    disjuncts_final: 2,
                }
            );
        }
        other => panic!("expected a feasible decision, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Cooper engine's free-fragment passthrough: an all-false mask performs no eliminations - a feasible system returns the system itself as the single projection with a valid witness and zeroed counters, and an infeasible system returns the single refutation leaf whose certificate replays.
// CEP:WHY: The degenerate end of the fragment (Spec 22 section 9): with nothing quantified the engine must not invent work - the projections are the input verbatim and the decision is the simplex core's own.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a wrong verdict, projection identity, leaf count, or stats deviation.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/cooper.rs (CEP:EVIDENCE cooper_free_fragment_passthrough).
// CEP:SECURITY: none.
fn cooper_free_fragment_passthrough() {
    let vars = 2u32;
    let e1 = atom(vars, &[1, -1], -1, false); // x0 <= x1 + 1
    let e2 = atom(vars, &[-1, 0], -2, false); // x0 >= 2
    let system = LinearSystem::new(vars, vec![e1.clone(), e2.clone()]).expect("system");
    match cooper::cooper_solve(&system, &[false, false]).expect("solve") {
        CooperOutcome::Feasible {
            witness,
            projections,
            stats,
        } => {
            assert_eq!(projections.len(), 1);
            let same = LinearSystem::new(vars, vec![e1, e2]).expect("system");
            assert_eq!(projections[0], same);
            assert_eq!(
                stats,
                cooper::CooperStats {
                    eliminations: 0,
                    candidates: 0,
                    feasible_candidates: 0,
                    substitutions: 0,
                    disjuncts_final: 1,
                }
            );
            for a in system.atoms() {
                let mut value = a.constant;
                for (c, v) in a.coeffs.iter().zip(witness.iter()) {
                    value = value.add(&c.mul(v).expect("mul")).expect("add");
                }
                assert!(value.numerator() <= 0);
            }
        }
        other => panic!("expected a feasible decision, got {:?}", other),
    }
    let f1 = atom(vars, &[1, 0], -3, false); // x0 <= 3
    let f2 = atom(vars, &[-1, 0], 5, false); // x0 >= 5
    let bad = LinearSystem::new(vars, vec![f1, f2]).expect("system");
    match cooper::cooper_solve(&bad, &[false, false]).expect("solve") {
        CooperOutcome::Refuted { refutations, stats } => {
            assert_eq!(refutations.len(), 1);
            let (leaf, cert) = &refutations[0];
            farkas::verify(leaf, cert).expect("verify");
            assert_eq!(
                stats,
                cooper::CooperStats {
                    eliminations: 0,
                    candidates: 0,
                    feasible_candidates: 0,
                    substitutions: 0,
                    disjuncts_final: 0,
                }
            );
        }
        other => panic!("expected a refutation, got {:?}", other),
    }
}

#[test]
// CEP:WHAT: The Cooper solve is deterministic: two solves over the two-variable elimination fixture return structurally identical outcomes (witness, projections, and stats included), and the injectable entry at production caps returns the same outcome.
// CEP:WHY: The determinism contract (CEP&CC 38.10): the candidate order, the substitution arithmetic, and the simplex core's rules are fixed total orders over exact values, so a replay must be identical - a drifting witness or projection order is a defect the pin catches.
// CEP:STATUS: complete
// CEP:FAILURE: panics on any structural deviation between the runs.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/cooper.rs (CEP:EVIDENCE cooper_solve_is_deterministic) and its CEP:HPC-DETERMINISM note.
// CEP:SECURITY: none.
fn cooper_solve_is_deterministic() {
    let vars = 3u32;
    let c1 = atom(vars, &[1, 1, -1], -3, false);
    let c2 = atom(vars, &[-1, 0, 0], -1, false);
    let c3 = atom(vars, &[0, -1, 0], -1, false);
    let c4 = atom(vars, &[1, 1, -1], -1, false);
    let system = LinearSystem::new(vars, vec![c1, c2, c3, c4]).expect("system");
    let first = cooper::cooper_solve(&system, &[true, true, false]).expect("solve");
    let second = cooper::cooper_solve(&system, &[true, true, false]).expect("solve");
    assert_eq!(first, second);
    let injected = cooper::cooper_solve_with_budgets(
        &system,
        &[true, true, false],
        mapt_config::limits::kMaxCooperCoefficients,
        mapt_config::limits::kMaxCooperCandidates,
        mapt_config::limits::kMaxCooperDisjuncts,
    )
    .expect("solve");
    assert_eq!(first, injected);
}
