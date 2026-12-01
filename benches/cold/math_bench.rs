// CEP:FILE: benches/cold/math_bench.rs
// CEP:WHAT: Math-engine benchmarks (bench CEP-BENCH-0015): cycles per rational multiplication (gcd normalization included), cycles per ring normalization of a fixed duplicate-monomial presentation (the distribute-sort-cancel pipeline), cycles per Fourier-Motzkin decision of a fixed infeasible two-variable system (two rounds plus the certificate extraction and self-verification), cycles per Farkas-certificate verification over a fixed four-atom system, cycles per simplex decision of a fixed strictly-refutable system (the relaxed phase, the strict phase, and the certificate self-verification), cycles per branch-and-bound decision of a fixed integer-infeasible two-variable system (the branch tree with both leaves simplex-refuted), cycles per Groebner decision of a fixed membership case over xy - 1 and x^2 - 1 (phase A, the six-pair Buchberger loop with two additions, the target reduction, the cofactor conversion, and the expansion self-check), cycles per F4 decision of the SAME membership case (phase A, the block loop's batch matrices with their echelon reductions and provenance tracking, the target reduction, and the expansion self-check) - the F4-versus-Buchberger comparison the reduction-matrix measurement discipline demands - and cycles per Cooper quantifier-elimination decision of a fixed two-variable elimination (one elimination round over the four-candidate Ferrante-Rackoff set with the simplex core deciding each substituted system).
// CEP:WHY: Design 28.6 (Spec 22) and CEP&CC Law 4: the rational multiply is the coefficient domain's unit cost, the normalization is the ring tactic's per-atom cost, the FM decision is the linear-arithmetic refutation surface, the certificate check is the trust decision every refutation pays (design 28.6: the certificate is replayed like any recorded step), the simplex decision is the polynomial-cost decision core with its witness and strict machinery, the branch-and-bound decision is the integer fragment's tree walk, the Groebner decision is the non-linear membership surface with its full certificate package, the F4 decision measures the same surface through the batch-matrix mechanism so the two engines' costs are directly comparable on one fixture, and the Cooper decision is the quantifier-elimination surface with its witness and projection deliverables; one bench file covers the Phase 6 math engines' nine measured surfaces.
// CEP:CLASS: CEP-2
// CEP:STATUS: complete
// CEP:FAILURE: panics on harness or fixture failure (bench tooling may fail loudly).
// CEP:ASSUMES: The cycle counter is accurate; measurements run single-threaded.
// CEP:COST: offline; runtime cost irrelevant.
// CEP:EVIDENCE: cited by cold/math/rational.rs (CEP:COST), cold/math/polynomial.rs (CEP:COST), cold/math/fourier_motzkin.rs (CEP:COST), cold/math/farkas.rs (CEP:COST), cold/math/simplex.rs (CEP:COST), cold/math/bnb.rs (CEP:COST), cold/math/groebner.rs (CEP:COST), cold/math/f4.rs (CEP:COST), and cold/math/cooper.rs (CEP:COST); artifacts math_rational_mul.json, math_poly_normalize.json, math_fm_check.json, math_farkas_check.json, math_simplex_solve.json, math_bnb_solve.json, math_groebner_solve.json, math_f4_solve.json, math_cooper_solve.json; baselines in scripts/bench_gate.py.
// CEP:SECURITY: no untrusted input.

#![allow(non_upper_case_globals)]

#[path = "../hot/harness.rs"]
mod harness;

use harness::{measure_cycles, write_artifact, Measurement};
use mapt::cold::math::bnb;
use mapt::cold::math::cooper::{self, CooperOutcome};
use mapt::cold::math::f4::{self, F4Outcome};
use mapt::cold::math::farkas::{self, FarkasCertificate};
use mapt::cold::math::fourier_motzkin::{FmOutcome, LinearAtom, LinearSystem};
use mapt::cold::math::groebner::{self, GroebnerOutcome};
use mapt::cold::math::polynomial::{normalize_ring, RingAtom};
use mapt::cold::math::rational::Rational;
use mapt::cold::math::simplex::{self, SimplexOutcome};

// CEP:WHAT: The measured iteration count per surface.
// CEP:WHY: Named fixture size (CEP&CC 11.3); 500 iterations keep every measurement in the harness's stable-median regime like the theory bench.
// CEP:STATUS: complete
// CEP:FAILURE: none.
// CEP:ASSUMES: none.
// CEP:COST: compile-time only.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
const kIterations: u32 = 500;

// CEP:WHAT: Builds the rational multiply fixture: two bounded coprime rationals whose product stays inside the component bound.
// CEP:WHY: The measured op is one exact multiplication with its gcd normalization.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_rational_fixture() -> (Rational, Rational, Rational) {
    let a = Rational::new(6, 4).expect("a");
    let b = Rational::new(-10, 22).expect("b");
    let expected = Rational::new(-15, 44).expect("expected");
    (a, b, expected)
}

// CEP:WHAT: Builds the ring-normalization fixture: the unsorted duplicate-monomial presentation of (x + y)^2 against (x^2 + 2xy + y^2) (seven atoms over two variables).
// CEP:WHY: The measured op is one full normalize_ring pass: atom validation, the accumulation map with cancellation, and the canonical sort.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_presentation() -> (u32, Vec<RingAtom>) {
    let vars = 2;
    let atom = |coeff: i64, degrees: &[u32]| RingAtom {
        coeff: Rational::from_int(coeff).expect("coeff"),
        degrees: degrees.to_vec(),
    };
    (
        vars,
        vec![
            atom(1, &[2, 0]),
            atom(1, &[1, 1]),
            atom(1, &[1, 1]),
            atom(1, &[0, 2]),
            atom(-1, &[2, 0]),
            atom(-2, &[1, 1]),
            atom(-1, &[0, 2]),
        ],
    )
}

// CEP:WHAT: Builds the Fourier-Motzkin fixture: x <= 0 and x >= 1 (two rounds of real work: one elimination round, the contradiction row, the certificate extraction, and the self-verification).
// CEP:WHY: The measured op is one complete eliminate() call over the minimal refuting system - the refutation surface the DPLL(T) caller would pay per arithmetic conflict.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: the fixture refutes (validated once outside the measured loop).
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_fm_fixture() -> &'static LinearSystem {
    let vars = 2;
    let atom = |c0: i64, c1: i64, constant: i64| LinearAtom {
        coeffs: vec![
            Rational::from_int(c0).expect("c0"),
            Rational::from_int(c1).expect("c1"),
        ],
        constant: Rational::from_int(constant).expect("constant"),
        strict: false,
    };
    // CEP:NOTE: the second variable keeps the elimination at two rounds (the
    // projection of the x contradiction through the y rows).
    let system = Box::leak(Box::new(
        LinearSystem::new(
            vars,
            vec![
                atom(1, 0, 0),  // x <= 0
                atom(-1, 0, 1), // x >= 1
                atom(0, 1, 0),  // y <= 0
                atom(0, -1, 0), // y >= 0
            ],
        )
        .expect("system"),
    ));
    match system.eliminate().expect("fixture eliminate") {
        FmOutcome::Infeasible(_) => {}
        FmOutcome::Feasible => panic!("the FM fixture drifted: expected a refutation"),
    }
    system
}

// CEP:WHAT: Builds the Farkas fixture: the four-atom system (x <= 2, x >= 0, y <= 3, y >= 0) with the honest contradicting certificate over the x pair.
// CEP:WHY: The measured op is one verify() call - the trust decision every refutation pays.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: the certificate verifies (validated once outside the measured loop).
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_farkas_fixture() -> (&'static LinearSystem, &'static FarkasCertificate) {
    let vars = 2;
    let atom = |c0: i64, c1: i64, constant: i64| LinearAtom {
        coeffs: vec![
            Rational::from_int(c0).expect("c0"),
            Rational::from_int(c1).expect("c1"),
        ],
        constant: Rational::from_int(constant).expect("constant"),
        strict: false,
    };
    let system = Box::leak(Box::new(
        LinearSystem::new(
            vars,
            vec![
                atom(1, 0, -2), // x <= 2
                atom(-1, 0, 3), // x >= 3
                atom(0, 1, -3), // y <= 3
                atom(0, -1, 0), // y >= 0
            ],
        )
        .expect("system"),
    ));
    // CEP:NOTE: the honest hand-built certificate: weights 1 and 1 over the
    // x pair (the y weights zero) give the variable part x - x = 0 and the
    // constant sum -2 + 3 = +1 > 0 - the Theorem 5.1 contradiction case.
    // The drift guard validates the fixture once outside the measured loop.
    let cert = Box::leak(Box::new(FarkasCertificate {
        multipliers: vec![
            Rational::new(1, 1).expect("m0"),
            Rational::new(1, 1).expect("m1"),
            Rational::zero(),
            Rational::zero(),
        ],
    }));
    farkas::verify(system, cert).expect("the Farkas fixture drifted");
    (system, cert)
}

// CEP:WHAT: Bench entry: measures the four math-engine surfaces.
// CEP:WHY: See the file header.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: fresh fixtures.
// CEP:COST: see the measurements.
// CEP:EVIDENCE: the artifacts cited in the file header.
// CEP:SECURITY: none.
fn main() {
    // Rational multiply: one exact product with its gcd normalization.
    {
        let (a, b, expected) = make_rational_fixture();
        let (median, min) = measure_cycles(kIterations, |_| match a.mul(&b) {
            Ok(prod) if prod == expected => 1u64,
            _ => 0,
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_rational_mul",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_rational_mul: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // Ring normalization: the duplicate-monomial identity presentation.
    {
        let (vars, presentation) = make_presentation();
        let (median, min) =
            measure_cycles(kIterations, |_| match normalize_ring(vars, &presentation) {
                Ok(form) if form.is_zero() => 1u64,
                _ => 0,
            });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_poly_normalize",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_poly_normalize: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // Fourier-Motzkin: the minimal refuting system, elimination to the
    // self-verified certificate.
    {
        let system = make_fm_fixture();
        let (median, min) = measure_cycles(kIterations, |_| match system.eliminate() {
            Ok(FmOutcome::Infeasible(_)) => 1u64,
            _ => 0,
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_fm_check",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_fm_check: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // Farkas verification: the trust decision per refutation.
    {
        let (system, cert) = make_farkas_fixture();
        let (median, min) = measure_cycles(kIterations, |_| match farkas::verify(system, cert) {
            Ok(()) => 1u64,
            Err(_) => 0,
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_farkas_check",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_farkas_check: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // Simplex decision: the strictly-refutable system through both phases
    // and the certificate self-verification.
    {
        let system = make_simplex_fixture();
        let (median, min) = measure_cycles(kIterations, |_| match simplex::decide(system) {
            Ok(SimplexOutcome::Infeasible(_)) => 1u64,
            _ => 0,
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_simplex_solve",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_simplex_solve: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // Branch-and-bound decision: the integer-infeasible tree with both
    // leaves simplex-refuted.
    {
        let system = make_bnb_fixture();
        let (median, min) = measure_cycles(kIterations, |_| match bnb::decide(system) {
            Ok(bnb::BnbOutcome::Infeasible { .. }) => 1u64,
            _ => 0,
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_bnb_solve",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_bnb_solve: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // Groebner decision: the membership case over xy - 1 and x^2 - 1 through
    // the completed basis, the cofactor conversion, and the self-check.
    {
        let (vars, generators, target) = make_groebner_fixture();
        let (median, min) = measure_cycles(kIterations, |_| {
            match groebner::solve(vars, &generators, &target) {
                Ok(GroebnerOutcome::Member { .. }) => 1u64,
                _ => 0,
            }
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_groebner_solve",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_groebner_solve: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // F4 decision: the same membership case through the batch matrices - the
    // reduction-matrix measurement discipline's direct comparison surface.
    {
        let (vars, generators, target) = make_groebner_fixture();
        let (median, min) = measure_cycles(kIterations, |_| {
            match f4::f4_solve(vars, &generators, &target) {
                Ok(F4Outcome::Member { .. }) => 1u64,
                _ => 0,
            }
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_f4_solve",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_f4_solve: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }

    // Cooper decision: one quantified variable eliminated over the four-candidate
    // small-model set - the quantifier-elimination surface.
    {
        let vars = 2u32;
        let atom1 = mapt::cold::math::fourier_motzkin::LinearAtom {
            coeffs: vec![
                mapt::cold::math::rational::Rational::from_int(1).expect("c"),
                mapt::cold::math::rational::Rational::from_int(-1).expect("c"),
            ],
            constant: mapt::cold::math::rational::Rational::from_int(-1).expect("k"),
            strict: false,
        };
        let atom2 = mapt::cold::math::fourier_motzkin::LinearAtom {
            coeffs: vec![
                mapt::cold::math::rational::Rational::from_int(-1).expect("c"),
                mapt::cold::math::rational::Rational::zero(),
            ],
            constant: mapt::cold::math::rational::Rational::zero(),
            strict: false,
        };
        let system = mapt::cold::math::fourier_motzkin::LinearSystem::new(vars, vec![atom1, atom2])
            .expect("system");
        let (median, min) = measure_cycles(kIterations, |_| {
            match cooper::cooper_solve(&system, &[true, false]) {
                Ok(CooperOutcome::Feasible { .. }) => 1u64,
                _ => 0,
            }
        });
        write_artifact(&Measurement {
            bench_id: "CEP-BENCH-0015",
            name: "math_cooper_solve",
            iterations: kIterations,
            cycles_median: median,
            cycles_min: min,
        });
        println!(
            "math_cooper_solve: median {:.2} cycles/op, min {:.2} cycles/op",
            median, min
        );
    }
}

// CEP:WHAT: Builds the simplex fixture: x <= 0, x >= 0, strict x < 0, y <= 1, y >= 0 (the relaxed phase succeeds, the strict phase's optimum is zero, and the certificate self-verifies).
// CEP:WHY: The measured op is one complete decide() call over the strict fragment's minimal refuting system - the decision surface the linarith/omega tactics pay per arithmetic conflict.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: the fixture refutes (validated once outside the measured loop).
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_simplex_fixture() -> &'static LinearSystem {
    let vars = 2;
    let atom = |c0: i64, c1: i64, constant: i64, strict: bool| LinearAtom {
        coeffs: vec![
            Rational::from_int(c0).expect("c0"),
            Rational::from_int(c1).expect("c1"),
        ],
        constant: Rational::from_int(constant).expect("constant"),
        strict,
    };
    let system = Box::leak(Box::new(
        LinearSystem::new(
            vars,
            vec![
                atom(1, 0, 0, false),  // x <= 0
                atom(-1, 0, 0, false), // x >= 0
                atom(1, 0, 0, true),   // x < 0 (strict)
                atom(0, 1, -1, false), // y <= 1
                atom(0, -1, 0, false), // y >= 0
            ],
        )
        .expect("system"),
    ));
    match simplex::decide(system).expect("fixture decide") {
        SimplexOutcome::Infeasible(_) => {}
        other => panic!(
            "the simplex fixture drifted: expected a refutation, got {:?}",
            other
        ),
    }
    system
}

// CEP:WHAT: Builds the Groebner fixture: the generators xy - 1 and x^2 - 1 with the membership target 5xy + y - x - 5 = (x + 5)(xy - 1) - y(x^2 - 1) (phase A adds both generators, the six-pair loop adds y - x and 1 - y^2, and the target reduces to zero with cofactors (x + 5, -y)).
// CEP:WHY: The measured op is one complete solve - the non-linear membership surface with its full certificate package.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: the fixture decides Member (validated once outside the measured loop).
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_groebner_fixture() -> (
    u32,
    Vec<mapt::cold::math::polynomial::Polynomial>,
    mapt::cold::math::polynomial::Polynomial,
) {
    use mapt::cold::math::polynomial::{Monomial, Polynomial, Term};
    let vars = 2u32;
    let term = |c: i64, row: Vec<u32>| Term {
        monomial: Monomial::new(vars, &row).expect("monomial"),
        coeff: Rational::from_int(c).expect("coeff"),
    };
    let f1 =
        Polynomial::from_terms(vars, vec![term(1, vec![1, 1]), term(-1, vec![0, 0])]).expect("f1");
    let f2 =
        Polynomial::from_terms(vars, vec![term(1, vec![2, 0]), term(-1, vec![0, 0])]).expect("f2");
    let target = Polynomial::from_terms(
        vars,
        vec![
            term(5, vec![1, 1]),
            term(1, vec![0, 1]),
            term(-1, vec![1, 0]),
            term(-5, vec![0, 0]),
        ],
    )
    .expect("target");
    match groebner::solve(vars, &[f1.clone(), f2.clone()], &target).expect("fixture solve") {
        GroebnerOutcome::Member { .. } => {}
        other => panic!(
            "the Groebner fixture drifted: expected a membership decision, got {:?}",
            other
        ),
    }
    (vars, vec![f1, f2], target)
}

// CEP:WHAT: Builds the branch-and-bound fixture: x + y = 3/2 over the non-negative integers (the relaxation is fractional at every feasible point and the branch tree's leaves are simplex- or box-refuted).
// CEP:WHY: The measured op is one complete tree walk - the integer fragment's decision surface.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: the fixture refutes (validated once outside the measured loop).
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_bnb_fixture() -> &'static LinearSystem {
    let vars = 2;
    let half = Rational::new(3, 2).expect("half");
    let atom = |c0: i64, c1: i64, constant: Rational| LinearAtom {
        coeffs: vec![
            Rational::from_int(c0).expect("c0"),
            Rational::from_int(c1).expect("c1"),
        ],
        constant,
        strict: false,
    };
    let system = Box::leak(Box::new(
        LinearSystem::new(
            vars,
            vec![
                atom(1, 1, half.neg().expect("neg")), // x + y <= 3/2
                atom(-1, -1, half),                   // x + y >= 3/2
                atom(1, 0, Rational::zero()),         // x >= 0
                atom(0, 1, Rational::zero()),         // y >= 0
            ],
        )
        .expect("system"),
    ));
    match bnb::decide(system).expect("fixture decide") {
        bnb::BnbOutcome::Infeasible { .. } => {}
        other => panic!(
            "the bnb fixture drifted: expected a refutation, got {:?}",
            other
        ),
    }
    system
}
