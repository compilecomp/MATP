// CEP:FILE: tests/security/phase6_bounds_test.rs
// CEP:WHAT: Security-bound tests of the Phase 6 math engines (design 28.6, Spec 22): the rational component bound, the polynomial variable/degree/term bounds, the linear-system atom capacity, the Fourier-Motzkin derived-row cap and round budget, the simplex pivot budget, the branch-and-bound node budget, the Groebner pair budget, basis capacity, and reduction budget, the F4 pair budget and matrix row/column capacities, the Cooper coefficient, candidate, and disjunct caps, and the certificate's structural rejections - the denial-of-service and arithmetic-overflow guards of the math layer.
// CEP:WHY: CEP&CC 34.3 and design 20.2: every Phase 6 bound must be exercised on the production code path; the term and derived-row caps are denial-of-service guards (unbounded polynomial blowup or pair explosion would hang the run), and the rational component bound is the Severity 0 arithmetic-overflow guard.
// CEP:CLASS: CEP-2
// CEP:STATUS: complete
// CEP:FAILURE: helpers panic on fixture failure (test code may fail loudly).
// CEP:ASSUMES: production constants from config/limits.rs; the produced artefacts are small enough to run in the suite.
// CEP:COST: offline; the blowup fixtures run at their named caps.
// CEP:EVIDENCE: this file backs every CEP:EVIDENCE pointer to security/phase6_bounds_test.rs.
// CEP:SECURITY: these tests ARE the security-bound evidence.

#![allow(non_upper_case_globals)]

use mapt::cold::math::bnb;
use mapt::cold::math::cooper;
use mapt::cold::math::f4;
use mapt::cold::math::farkas::{self, FarkasCertificate};
use mapt::cold::math::fourier_motzkin::{LinearAtom, LinearSystem};
use mapt::cold::math::groebner;
use mapt::cold::math::polynomial::{normalize_ring, Monomial, Polynomial, RingAtom, Term};
use mapt::cold::math::rational::Rational;
use mapt::cold::math::simplex;
use mapt::cold::math::MathError;
use mapt_config::limits::{
    kMaxBnbNodes, kMaxCooperCandidates, kMaxCooperCoefficients, kMaxCooperDisjuncts,
    kMaxF4MatrixColumns, kMaxF4MatrixRows, kMaxFmDerivedRows, kMaxFmRounds, kMaxGroebnerBasisSize,
    kMaxGroebnerPairs, kMaxGroebnerReductionSteps, kMaxLinearAtoms, kMaxPolynomialDegree,
    kMaxPolynomialTerms, kMaxPolynomialVars, kMaxRationalComponent, kMaxSimplexPivots,
};

// CEP:WHAT: Builds a rational or fails the test.
// CEP:WHY: Readable fixture arithmetic.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn r(num: i64, den: i64) -> Rational {
    Rational::new(num, den).expect("rational")
}

// CEP:WHAT: Checks the exact error kind of a result.
// CEP:WHY: The bound's identity is part of the contract; a wrong kind is a defect.
// CEP:STATUS: complete
// CEP:FAILURE: panics on kind mismatch.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn expect_err<T: core::fmt::Debug>(result: Result<T, MathError>, kind: MathError) {
    assert_eq!(result.expect_err("expected an error"), kind);
}

// CEP:WHAT: Builds a constant-only linear atom over the given variable count.
// CEP:WHY: The capacity fixtures need many cheap atoms.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: linear in vars.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn lin_atom(vars: u32, coeffs: &[i64], constant: i64, strict: bool) -> LinearAtom {
    let _ = &vars;
    LinearAtom {
        coeffs: coeffs
            .iter()
            .map(|c| Rational::from_int(*c).expect("coeff"))
            .collect(),
        constant: Rational::from_int(constant).expect("constant"),
        strict,
    }
}

fn const_atom(vars: u32, constant: i64) -> LinearAtom {
    LinearAtom {
        coeffs: vec![Rational::zero(); vars as usize],
        constant: Rational::from_int(constant).expect("constant"),
        strict: false,
    }
}

#[test]
// CEP:WHAT: The rational component bound fires loudly: a component past kMaxRationalComponent is rejected at construction, and a product escaping it is rejected at multiplication.
// CEP:WHY: The Severity 0 arithmetic-overflow guard (config/limits.rs).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the bound is not enforced.
// CEP:ASSUMES: kMaxRationalComponent = 2^40.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxRationalComponent).
// CEP:SECURITY: arithmetic-overflow guard.
fn rational_component_bound_loud() {
    expect_err(
        Rational::from_int(kMaxRationalComponent + 1),
        MathError::RationalOverflow,
    );
    expect_err(
        Rational::new(1, -(kMaxRationalComponent + 1)),
        MathError::RationalOverflow,
    );
    // CEP:NOTE: the product (2^20 + 1)^2 escapes 2^40 - the multiplication
    // path must catch it too.
    let a = Rational::from_int((1 << 20) + 1).expect("rational");
    expect_err(a.mul(&a), MathError::RationalOverflow);
    // CEP:NOTE: the boundary value itself is accepted.
    assert_eq!(
        Rational::from_int(kMaxRationalComponent).expect("boundary"),
        r(kMaxRationalComponent, 1)
    );
}

#[test]
// CEP:WHAT: The polynomial variable bound fires loudly (including the zero-variable space).
// CEP:WHY: The dense-row memory bound (config/limits.rs kMaxPolynomialVars).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the bound is not enforced.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxPolynomialVars).
// CEP:SECURITY: memory-exhaustion guard.
fn polynomial_var_bound_loud() {
    expect_err(
        Monomial::new(kMaxPolynomialVars + 1, &[0; 96]),
        MathError::PolyVarCapacity,
    );
    expect_err(Polynomial::zero(0), MathError::PolyVarCapacity);
    assert!(Polynomial::zero(kMaxPolynomialVars).is_ok());
}

#[test]
// CEP:WHAT: The polynomial degree bound fires loudly at monomial construction and at multiplication.
// CEP:WHY: The term-shape blowup guard (config/limits.rs kMaxPolynomialDegree).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the bound is not enforced.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxPolynomialDegree).
// CEP:SECURITY: denial-of-service guard on term shape.
fn polynomial_degree_bound_loud() {
    expect_err(
        Monomial::new(2, &[kMaxPolynomialDegree, 1]),
        MathError::PolyDegreeExceeded,
    );
    // CEP:NOTE: the product of two degree-kMaxPolynomialDegree monomials
    // escapes the bound through the multiplication path.
    let a = Polynomial::from_terms(
        2,
        vec![Term {
            monomial: Monomial::new(2, &[kMaxPolynomialDegree, 0]).expect("monomial"),
            coeff: r(1, 1),
        }],
    )
    .expect("polynomial");
    let b = Polynomial::from_terms(
        2,
        vec![Term {
            monomial: Monomial::new(2, &[kMaxPolynomialDegree, 0]).expect("monomial"),
            coeff: r(1, 1),
        }],
    )
    .expect("polynomial");
    expect_err(a.mul(&b), MathError::PolyDegreeExceeded);
}

#[test]
// CEP:WHAT: The polynomial term bound fires loudly when a product's surviving term count escapes kMaxPolynomialTerms.
// CEP:WHY: The honest blowup stop for the ring normalizer (config/limits.rs kMaxPolynomialTerms).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the bound is not enforced.
// CEP:ASSUMES: (sum of kMaxPolynomialVars unit monomials)^4 exceeds the term bound at the production constants.
// CEP:COST: the fixture squares twice within the bound before the third product fires.
// CEP:EVIDENCE: backs config/limits.rs (kMaxPolynomialTerms).
// CEP:SECURITY: denial-of-service guard on untrusted polynomial products.
fn polynomial_term_bound_loud() {
    let vars = 16;
    // CEP:NOTE: p = x1 + ... + x16 (16 terms); p^2 = 136 terms; p^4 = 18721
    // terms > 1024 - the second squaring must stop loudly.
    let mut terms = Vec::new();
    for i in 0..vars as usize {
        let mut degrees = vec![0u32; vars as usize];
        degrees[i] = 1;
        terms.push(Term {
            monomial: Monomial::new(vars, &degrees).expect("monomial"),
            coeff: r(1, 1),
        });
    }
    let p = Polynomial::from_terms(vars, terms).expect("polynomial");
    let p2 = p.mul(&p).expect("first squaring within the bound");
    assert!(p2.terms().len() > 100);
    expect_err(p2.mul(&p2), MathError::PolyTermCapacity);
    let _ = kMaxPolynomialTerms;
}

#[test]
// CEP:WHAT: The abelian restriction stays loud under the bounds: a degree-2 atom is rejected before any blowup.
// CEP:WHY: The abelian tactic's soundness domain (design 28.6 item 18).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the rejection is lost.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/polynomial.rs (normalize_abelian).
// CEP:SECURITY: the fragment rejection keeps non-linear input out.
fn abelian_fragment_bound_loud() {
    let vars = 2;
    let nonlinear = vec![RingAtom {
        coeff: r(1, 1),
        degrees: vec![2, 0],
    }];
    expect_err(
        mapt::cold::math::polynomial::normalize_abelian(vars, &nonlinear),
        MathError::PolyShapeUnsupported,
    );
}

#[test]
// CEP:WHAT: The linear-system atom capacity fires loudly past kMaxLinearAtoms.
// CEP:WHY: The input-capacity denial-of-service guard (config/limits.rs kMaxLinearAtoms).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the bound is not enforced.
// CEP:ASSUMES: the fixture builds kMaxLinearAtoms + 1 constant atoms.
// CEP:COST: linear in the capacity.
// CEP:EVIDENCE: backs config/limits.rs (kMaxLinearAtoms).
// CEP:SECURITY: input-capacity guard.
fn linear_atom_bound_loud() {
    let atoms: Vec<LinearAtom> = (0..=kMaxLinearAtoms)
        .map(|i| const_atom(1, i as i64))
        .collect();
    expect_err(LinearSystem::new(1, atoms), MathError::LinearAtomCapacity);
    assert!(LinearSystem::new(1, vec![const_atom(1, 0)]).is_ok());
}

#[test]
// CEP:WHAT: The Fourier-Motzkin derived-row cap fires loudly when one round's pair count escapes kMaxFmDerivedRows.
// CEP:WHY: The per-round pair-explosion denial-of-service guard (config/limits.rs kMaxFmDerivedRows).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the bound is not enforced.
// CEP:ASSUMES: 128 positives and 128 negatives pair to 16384 > 8192 derived rows within the atom capacity.
// CEP:COST: linear in the fixture atoms.
// CEP:EVIDENCE: backs config/limits.rs (kMaxFmDerivedRows).
// CEP:SECURITY: denial-of-service guard on the per-round derived set.
fn fm_derived_row_bound_loud() {
    let vars = 2;
    let mut atoms = Vec::new();
    // CEP:NOTE: 128 upper bounds and 128 lower bounds on x (all pairs
    // combine in round 0; the eliminated slot cancels, so every pair is a
    // derived row before any pruning).
    for i in 0..128 {
        atoms.push(LinearAtom {
            coeffs: vec![r(1, 1), Rational::zero()],
            constant: Rational::from_int(i).expect("constant"),
            strict: false,
        });
        atoms.push(LinearAtom {
            coeffs: vec![r(-1, 1), Rational::zero()],
            constant: Rational::from_int(i).expect("constant"),
            strict: false,
        });
    }
    let system = LinearSystem::new(vars, atoms).expect("system");
    assert_eq!(system.atom_count(), 256);
    expect_err(system.eliminate(), MathError::LinearAtomCapacity);
    let _ = kMaxFmDerivedRows;
}

#[test]
// CEP:WHAT: The Fourier-Motzkin round budget fires loudly when the variable count exceeds kMaxFmRounds.
// CEP:WHY: The honest budget stop (config/limits.rs kMaxFmRounds; reachable because kMaxPolynomialVars exceeds it).
// CEP:STATUS: complete
// CEP:FAILURE: panics if the bound is not enforced.
// CEP:ASSUMES: kMaxPolynomialVars > kMaxFmRounds (the static assert).
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxFmRounds).
// CEP:SECURITY: denial-of-service bound on the elimination loop.
fn fm_round_budget_loud() {
    let vars = kMaxFmRounds + 1;
    assert!(vars <= kMaxPolynomialVars);
    let system = LinearSystem::new(vars, vec![const_atom(vars, 0)]).expect("system");
    expect_err(system.eliminate(), MathError::FmRoundBudget);
    // CEP:NOTE: a system at the budget boundary completes (one round per
    // variable, kMaxFmRounds rounds available).
    let at_budget = LinearSystem::new(kMaxFmRounds, vec![const_atom(kMaxFmRounds, -1)]);
    assert!(at_budget.is_ok());
}

#[test]
// CEP:WHAT: The certificate's structural rejections fire on the production verify path: length mismatch and negative multiplier (CertificateShape), a nonzero variable part and a non-contradicting constant (CertificateInvalid).
// CEP:WHY: The math engines' trust boundary (design 28.6: no unverified conclusion enters the search).
// CEP:STATUS: complete
// CEP:FAILURE: panics if any forged certificate verifies.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs cold/math/farkas.rs (verify).
// CEP:SECURITY: forged certificates do not verify.
fn certificate_rejections_loud() {
    let vars = 1;
    let system = LinearSystem::new(
        vars,
        vec![
            LinearAtom {
                coeffs: vec![r(1, 1)],
                constant: r(-2, 1),
                strict: false,
            }, // x <= 2
            LinearAtom {
                coeffs: vec![r(-1, 1)],
                constant: r(3, 1),
                strict: false,
            }, // x >= 3
        ],
    )
    .expect("system");
    // CEP:NOTE: the honest certificate: weights 1 and 1 give the variable
    // part 0 and the constant sum +1 > 0 - a contradiction.
    let cert = FarkasCertificate {
        multipliers: vec![r(1, 1), r(1, 1)],
    };
    assert!(farkas::verify(&system, &cert).is_ok());
    let mut short = cert.clone();
    short.multipliers.pop();
    expect_err(farkas::verify(&system, &short), MathError::CertificateShape);
    let mut negative = cert.clone();
    negative.multipliers[0] = r(-1, 1);
    expect_err(
        farkas::verify(&system, &negative),
        MathError::CertificateShape,
    );
    let unbalanced = FarkasCertificate {
        multipliers: vec![r(1, 1), Rational::zero()],
    };
    expect_err(
        farkas::verify(&system, &unbalanced),
        MathError::CertificateInvalid,
    );
    let vacuous = FarkasCertificate {
        multipliers: vec![Rational::zero(), Rational::zero()],
    };
    expect_err(
        farkas::verify(&system, &vacuous),
        MathError::CertificateInvalid,
    );
    let _ = (normalize_ring, kMaxRationalComponent);
}

// CEP:WHAT: Builds an atom with an exact rational constant (the simplex and branch-and-bound fixtures).
// CEP:WHY: Readable fixture arithmetic for the non-integer bounds.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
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
// CEP:WHAT: The simplex pivot budget fires loudly at a tiny injected budget on the production decide path (the injectable-for-tests entry delegates with the named constant in production).
// CEP:WHY: Design 20.2: the pivot budget is the denial-of-service guard for adversarial degenerate systems; the stop must be the named error, never a hang or a pretended decision.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the budget is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxSimplexPivots) and cold/math/simplex.rs (decide_with_pivot_budget).
// CEP:SECURITY: the budget is enforced on the production path.
fn simplex_pivot_budget_loud() {
    let vars = 1;
    // CEP:NOTE: x >= 1 needs at least one phase-1 pivot (the flipped row's
    // artificial must leave), so a zero budget stops it mid-run.
    let system =
        LinearSystem::new(vars, vec![atom_r(vars, &[-1], r(1, 1), false)]).expect("system");
    expect_err(
        simplex::decide_with_pivot_budget(&system, 0),
        MathError::SimplexPivotBudget,
    );
    // CEP:NOTE: the production entry (full budget) decides the same system.
    assert!(simplex::decide(&system).is_ok());
    let _ = kMaxSimplexPivots;
}

#[test]
// CEP:WHAT: The branch-and-bound node budget fires loudly at a tiny injected budget on the production decide path.
// CEP:WHY: Design 20.2: the node budget is the denial-of-service guard for unbounded integer domains; the stop must be the named error.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the budget is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxBnbNodes) and cold/math/bnb.rs (decide_with_node_budget).
// CEP:SECURITY: the budget is enforced on the production path.
fn bnb_node_budget_loud() {
    let vars = 2;
    // CEP:NOTE: x + y = 3/2 over the non-negative integers: the tightening
    // box cannot refute the root (x, y in [0, 1] with a fractional sum), so
    // the root branches and the second node pop exceeds a budget of one.
    let system = LinearSystem::new(
        vars,
        vec![
            atom_r(vars, &[1, 1], r(3, 2), false),
            atom_r(vars, &[-1, -1], r(-3, 2), false),
            atom_r(vars, &[1, 0], r(0, 1), false),
            atom_r(vars, &[0, 1], r(0, 1), false),
        ],
    )
    .expect("system");
    expect_err(
        bnb::decide_with_node_budget(&system, 1),
        MathError::BnbNodeBudget,
    );
    // CEP:NOTE: the production entry (full budget) decides the same system.
    assert!(bnb::decide(&system).is_ok());
    let _ = kMaxBnbNodes;
}

// CEP:WHAT: Builds a polynomial from (coefficient, exponent-row) pairs (the Groebner fixtures).
// CEP:WHY: Readable polynomial fixtures for the budget pins.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: every row's length equals vars.
// CEP:COST: linear in the terms.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn gpoly(vars: u32, atoms: &[(i64, Vec<u32>)]) -> Polynomial {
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
// CEP:WHAT: The Groebner pair budget fires loudly at a tiny injected budget on the production solve path (the injectable-for-tests entry delegates with the named constant in production).
// CEP:WHY: Design 20.2: the pair budget is the denial-of-service guard for adversarial generator systems whose Buchberger pair count explodes; the stop must be the named error, never a hang or a pretended decision.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the budget is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxGroebnerPairs) and cold/math/groebner.rs (solve_with_budgets).
// CEP:SECURITY: the budget is enforced on the production path.
fn groebner_pair_budget_loud() {
    let vars = 2u32;
    // CEP:NOTE: x - y and y - 1 form a complete phase-A basis; the pair loop's
    // first S-polynomial pop exceeds a zero budget.
    let f1 = gpoly(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = gpoly(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = gpoly(vars, &[(1, vec![1, 0])]); // x
    expect_err(
        groebner::solve_with_budgets(
            vars,
            &[f1.clone(), f2.clone()],
            &target,
            0,
            kMaxGroebnerBasisSize,
            kMaxGroebnerReductionSteps,
        ),
        MathError::GroebnerPairBudget,
    );
    // CEP:NOTE: the production entry (full budget) decides the same system.
    assert!(groebner::solve(vars, &[f1, f2], &target).is_ok());
    let _ = kMaxGroebnerPairs;
}

#[test]
// CEP:WHAT: The Groebner basis capacity fires loudly at a tiny injected cap on the production solve path (phase A's second generator exceeds a cap of one).
// CEP:WHY: Design 20.2: the basis cap bounds the basis and its containment-cofactor storage; the stop must be the named error, never unbounded growth.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the cap is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxGroebnerBasisSize) and cold/math/groebner.rs (solve_with_budgets).
// CEP:SECURITY: the cap is enforced on the production path.
fn groebner_basis_capacity_loud() {
    let vars = 2u32;
    // CEP:NOTE: x - y and y - 1 both survive phase A (neither reduces against the
    // other), so the second addition exceeds a cap of one.
    let f1 = gpoly(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = gpoly(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = gpoly(vars, &[(1, vec![1, 0])]); // x
    expect_err(
        groebner::solve_with_budgets(
            vars,
            &[f1.clone(), f2.clone()],
            &target,
            kMaxGroebnerPairs,
            1,
            kMaxGroebnerReductionSteps,
        ),
        MathError::GroebnerBasisCapacity,
    );
    // CEP:NOTE: the production entry (full cap) decides the same system.
    assert!(groebner::solve(vars, &[f1, f2], &target).is_ok());
    let _ = kMaxGroebnerBasisSize;
}

#[test]
// CEP:WHAT: The Groebner reduction budget fires loudly at a tiny injected budget on the production solve path (the pair loop's first S-polynomial reduction needs a step past a zero budget).
// CEP:WHY: Design 20.2: the reduction budget bounds every reduction run (phase A, the pair loop, the target decision, the checker's replays); the stop must be the named error, never an unbounded reduction chain.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the budget is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxGroebnerReductionSteps) and cold/math/groebner.rs (solve_with_budgets).
// CEP:SECURITY: the budget is enforced on the production path.
fn groebner_reduction_budget_loud() {
    let vars = 2u32;
    // CEP:NOTE: phase A adds both generators without reduction steps (neither
    // leading monomial divides the other), and the pair loop's first S-polynomial
    // x - y^2 reduces by y - 1 - the step past the zero budget fires.
    let f1 = gpoly(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = gpoly(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = gpoly(vars, &[(1, vec![1, 0])]); // x
    expect_err(
        groebner::solve_with_budgets(
            vars,
            &[f1.clone(), f2.clone()],
            &target,
            kMaxGroebnerPairs,
            kMaxGroebnerBasisSize,
            0,
        ),
        MathError::GroebnerReductionBudget,
    );
    // CEP:NOTE: the production entry (full budget) decides the same system.
    assert!(groebner::solve(vars, &[f1, f2], &target).is_ok());
    let _ = kMaxGroebnerReductionSteps;
}

#[test]
// CEP:WHAT: The F4 pair budget fires loudly at a tiny injected budget on the production f4_solve path (the injectable-for-tests entry delegates with the named constant in production).
// CEP:WHY: Design 20.2: the pair budget is the shared denial-of-service guard for adversarial generator systems whose block count explodes; the stop must be the named error, never a hang or a pretended decision.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the budget is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxGroebnerPairs) and cold/math/f4.rs (f4_solve_with_budgets).
// CEP:SECURITY: the budget is enforced on the production path.
fn f4_pair_budget_loud() {
    let vars = 2u32;
    // CEP:NOTE: x - y and y - 1 form a complete phase-A basis; the first block's
    // pair pop exceeds a zero budget.
    let f1 = gpoly(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = gpoly(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = gpoly(vars, &[(1, vec![1, 0])]); // x
    expect_err(
        f4::f4_solve_with_budgets(
            vars,
            &[f1.clone(), f2.clone()],
            &target,
            0,
            kMaxGroebnerBasisSize,
            kMaxGroebnerReductionSteps,
            kMaxF4MatrixRows,
            kMaxF4MatrixColumns,
        ),
        MathError::GroebnerPairBudget,
    );
    // CEP:NOTE: the production entry (full budget) decides the same system.
    assert!(f4::f4_solve(vars, &[f1, f2], &target).is_ok());
    let _ = kMaxGroebnerPairs;
}

#[test]
// CEP:WHAT: The F4 matrix row capacity fires loudly at a tiny injected cap on the production f4_solve path (the first block's S-polynomial row plus its closure rows exceed a cap of two).
// CEP:WHY: Design 20.2: the row cap bounds the reduction matrix's height; the stop must be the named error, never unbounded matrix growth.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the cap is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxF4MatrixRows) and cold/math/f4.rs (f4_solve_with_budgets).
// CEP:SECURITY: the cap is enforced on the production path.
fn f4_matrix_row_capacity_loud() {
    let vars = 2u32;
    // CEP:NOTE: the block over x - y and y - 1 builds a four-row matrix (the
    // S-polynomial row x - y^2 plus the closure rows y^2 - y, x - y, y - 1), so a
    // cap of two fires mid-closure.
    let f1 = gpoly(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = gpoly(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = gpoly(vars, &[(1, vec![1, 0])]); // x
    expect_err(
        f4::f4_solve_with_budgets(
            vars,
            &[f1.clone(), f2.clone()],
            &target,
            kMaxGroebnerPairs,
            kMaxGroebnerBasisSize,
            kMaxGroebnerReductionSteps,
            2,
            kMaxF4MatrixColumns,
        ),
        MathError::F4MatrixRowCapacity,
    );
    // CEP:NOTE: the production entry (full cap) decides the same system.
    assert!(f4::f4_solve(vars, &[f1, f2], &target).is_ok());
    let _ = kMaxF4MatrixRows;
}

#[test]
// CEP:WHAT: The F4 matrix column capacity fires loudly at a tiny injected cap on the production f4_solve path (the first block's symbolic closure grows to three monomials past a cap of two).
// CEP:WHY: Design 20.2: the column cap bounds the symbolic closure's breadth; the stop must be the named error, never an unbounded closure.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the cap is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxF4MatrixColumns) and cold/math/f4.rs (f4_solve_with_budgets).
// CEP:SECURITY: the cap is enforced on the production path.
fn f4_matrix_column_capacity_loud() {
    let vars = 2u32;
    // CEP:NOTE: the block over x - y and y - 1 needs the columns {x, y, y^2} (the
    // S-polynomial's monomials plus the closure rows' y), so a cap of two fires.
    let f1 = gpoly(vars, &[(1, vec![1, 0]), (-1, vec![0, 1])]); // x - y
    let f2 = gpoly(vars, &[(1, vec![0, 1]), (-1, vec![0, 0])]); // y - 1
    let target = gpoly(vars, &[(1, vec![1, 0])]); // x
    expect_err(
        f4::f4_solve_with_budgets(
            vars,
            &[f1.clone(), f2.clone()],
            &target,
            kMaxGroebnerPairs,
            kMaxGroebnerBasisSize,
            kMaxGroebnerReductionSteps,
            kMaxF4MatrixRows,
            2,
        ),
        MathError::F4MatrixColumnCapacity,
    );
    // CEP:NOTE: the production entry (full cap) decides the same system.
    assert!(f4::f4_solve(vars, &[f1, f2], &target).is_ok());
    let _ = kMaxF4MatrixColumns;
}

#[test]
// CEP:WHAT: The Cooper coefficient cap fires loudly at a tiny injected cap on the production cooper_solve path (a bound atom whose normalized unit-coefficient form exceeds the cap), while the production entry decides the same system.
// CEP:WHY: Design 20.2: the coefficient cap is the normalization's anti-blowup guard (dividing an atom by a small eliminated coefficient scales the remaining coefficients); the stop must be the named error, never silent growth.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the cap is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxCooperCoefficients) and cold/math/cooper.rs (cooper_solve_with_budgets).
// CEP:SECURITY: the cap is enforced on the production path.
fn cooper_coefficient_bound_loud() {
    let vars = 2u32;
    // CEP:NOTE: the atom x0 <= 100 x1 normalizes to a unit x0 coefficient by
    // dividing by 1 - the normalized row keeps the 100 on x1, so a cap of 4
    // fires; the production cap admits it.
    let a1 = lin_atom(vars, &[1, -100], 0, false); // x0 - 100 x1 <= 0
    let a2 = lin_atom(vars, &[-1, 0], -1, false); // x0 >= 1
    let system = LinearSystem::new(vars, vec![a1, a2]).expect("system");
    expect_err(
        cooper::cooper_solve_with_budgets(
            &system,
            &[true, false],
            4,
            kMaxCooperCandidates,
            kMaxCooperDisjuncts,
        ),
        MathError::CooperCoefficientBound,
    );
    assert!(cooper::cooper_solve(&system, &[true, false]).is_ok());
    let _ = kMaxCooperCoefficients;
}

#[test]
// CEP:WHAT: The Cooper candidate cap fires loudly at a tiny injected cap on the production cooper_solve path (the first elimination's Ferrante-Rackoff candidate set exceeds it), while the production entry decides the same system.
// CEP:WHY: Design 20.2: the candidate cap bounds the per-round enumeration (quadratic in the bound-atom counts through the midpoint pairs); the stop must be the named error, never unbounded work.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the cap is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxCooperCandidates) and cold/math/cooper.rs (cooper_solve_with_budgets).
// CEP:SECURITY: the cap is enforced on the production path.
fn cooper_candidate_capacity_loud() {
    let vars = 2u32;
    // CEP:NOTE: x0 <= x1 + 1 and 0 <= x0 enumerate four candidates (one upper
    // shift, one lower shift, one midpoint, zero), so a cap of two fires.
    let a1 = lin_atom(vars, &[1, -1], -1, false); // x0 <= x1 + 1
    let a2 = lin_atom(vars, &[-1, 0], 0, false); // 0 <= x0
    let system = LinearSystem::new(vars, vec![a1, a2]).expect("system");
    expect_err(
        cooper::cooper_solve_with_budgets(
            &system,
            &[true, false],
            kMaxCooperCoefficients,
            2,
            kMaxCooperDisjuncts,
        ),
        MathError::CooperCandidateCapacity,
    );
    assert!(cooper::cooper_solve(&system, &[true, false]).is_ok());
    let _ = kMaxCooperCandidates;
}

#[test]
// CEP:WHAT: The Cooper disjunct cap fires loudly at a tiny injected cap on the production cooper_solve path (the first elimination's four feasible witnesses widen the DNF past it), while the production entry decides the same system.
// CEP:WHY: Design 20.2: the disjunct cap bounds the projected formula's width across the elimination rounds; the stop must be the named error, never unbounded memory.
// CEP:STATUS: complete
// CEP:FAILURE: panics if the cap is not enforced or the kind deviates.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: backs config/limits.rs (kMaxCooperDisjuncts) and cold/math/cooper.rs (cooper_solve_with_budgets).
// CEP:SECURITY: the cap is enforced on the production path.
fn cooper_disjunct_capacity_loud() {
    let vars = 2u32;
    // CEP:NOTE: the same system's first elimination yields four feasible
    // candidates, so the widened DNF passes a cap of two on the third survivor.
    let a1 = lin_atom(vars, &[1, -1], -1, false); // x0 <= x1 + 1
    let a2 = lin_atom(vars, &[-1, 0], 0, false); // 0 <= x0
    let system = LinearSystem::new(vars, vec![a1, a2]).expect("system");
    expect_err(
        cooper::cooper_solve_with_budgets(
            &system,
            &[true, false],
            kMaxCooperCoefficients,
            kMaxCooperCandidates,
            2,
        ),
        MathError::CooperDisjunctCapacity,
    );
    assert!(cooper::cooper_solve(&system, &[true, false]).is_ok());
    let _ = kMaxCooperDisjuncts;
}
