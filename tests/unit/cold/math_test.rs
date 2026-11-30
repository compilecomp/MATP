// CEP:FILE: tests/unit/cold/math_test.rs
// CEP:WHAT: Unit tests for the cold/math engines (design 28.6 core, Spec 22): rational canonicalization and failure paths, the ring/abelian normalizers and their certificate replay, Fourier-Motzkin decisions with Farkas certificates (feasible, refuted, strict, pruned), and the checker's accept and reject paths - every MathError variant is exercised.
// CEP:WHY: Design 28.6 requires the engines' conclusions to be certificate-backed; the unit pins cover the exact failure vocabulary (Law 6) and the fixed-point identities the property families then generalize over random instances.
// CEP:CLASS: CEP-2
// CEP:STATUS: complete
// CEP:FAILURE: tests fail loudly on any verdict deviation.
// CEP:ASSUMES: production constants from config/limits.rs.
// CEP:COST: offline; runtime cost irrelevant.
// CEP:EVIDENCE: this file is the evidence cited by cold/math/rational.rs, cold/math/polynomial.rs, cold/math/fourier_motzkin.rs, and cold/math/farkas.rs.
// CEP:SECURITY: the bound failures are exercised here and in security/phase6_bounds_test.rs.

#![allow(non_upper_case_globals)]

use mapt::cold::math::farkas::{self, FarkasCertificate};
use mapt::cold::math::fourier_motzkin::{FmOutcome, LinearAtom, LinearSystem};
use mapt::cold::math::polynomial::{
    normalize_abelian, normalize_ring, verify_normalization, Monomial, Polynomial, RingAtom, Term,
};
use mapt::cold::math::rational::Rational;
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
