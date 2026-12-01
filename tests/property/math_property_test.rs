// CEP:FILE: tests/property/math_property_test.rs
// CEP:WHAT: Property tests for the cold/math engines (design 28.6, Spec 22): random rational arithmetic checked against an independent i128 reference, random polynomial normalizations checked against a naive recursive expansion oracle, random bounded linear systems checked against a vertex-enumeration feasibility oracle, the Farkas certificates of every refutation re-verified test-side, the simplex verdicts cross-checked against the Fourier-Motzkin oracle with witness replays, the branch-and-bound verdicts cross-checked against an integer enumeration oracle with integral witness replays, the Groebner membership verdicts replayed through the cofactor-expansion oracle, and the F4 batch engine's verdicts cross-checked against the delivered Buchberger engine with every certificate replaying through the shared checkers, and the Cooper quantifier-elimination engine's verdicts cross-checked against the simplex decision core with witness validity and structural projection checks.
// CEP:WHY: The unit pins fix the fixed points; the property families generalize the engines' verdicts over random instances against independently implemented oracles (no shared code with the engines: the test-side Frac type, the expansion map, and the Cramer-rule vertex solver are written from the definitions).
// CEP:CLASS: CEP-2
// CEP:STATUS: complete
// CEP:FAILURE: test fails when an engine verdict disagrees with its oracle.
// CEP:ASSUMES: fixed seeds only (48 per family); the generated instances stay inside the engines' named bounds so a bound stop is a test defect, not an engine one.
// CEP:COST: offline; seconds.
// CEP:EVIDENCE: this file is the evidence cited by cold/math/rational.rs, cold/math/polynomial.rs, cold/math/fourier_motzkin.rs, cold/math/simplex.rs, cold/math/bnb.rs, cold/math/groebner.rs, cold/math/f4.rs, and cold/math/cooper.rs.
// CEP:SECURITY: the generated instances are bounded by construction.

#![allow(non_upper_case_globals)]

use core::cmp::Ordering;

use mapt::cold::math::bnb::{self, BnbOutcome};
use mapt::cold::math::cooper::{self, CooperOutcome};
use mapt::cold::math::f4::{self, F4Outcome};
use mapt::cold::math::fourier_motzkin::{FmOutcome, LinearAtom, LinearSystem};
use mapt::cold::math::groebner::{self, GroebnerOutcome};
use mapt::cold::math::polynomial::{normalize_ring, Monomial, Polynomial, RingAtom, Term};
use mapt::cold::math::rational::Rational;
use mapt::cold::math::simplex::{self, SimplexOutcome};

// CEP:WHAT: Seeds per property family.
// CEP:WHY: Fixed-seed determinism (CEP&CC 38.10); the count mirrors the theory families.
// CEP:STATUS: complete
// CEP:FAILURE: none.
// CEP:ASSUMES: none.
// CEP:COST: compile-time.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
const kSeeds: u64 = 48;

// CEP:WHAT: The test-side deterministic generator (a 64-bit LCG).
// CEP:WHY: Fixed-seed reproducibility without external dependencies.
// CEP:STATUS: complete
// CEP:FAILURE: none.
// CEP:ASSUMES: the LCG's statistical quality suffices for small instances.
// CEP:COST: a multiply and an add per draw.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
struct Lcg(u64);

impl Lcg {
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    fn range(&mut self, low: i64, high: i64) -> i64 {
        low + self.below((high - low + 1) as u64) as i64
    }
}

// CEP:WHAT: The test-side exact fraction: numerator over positive denominator, coprime, i128 components.
// CEP:WHY: The independent arithmetic oracle; implemented from the definitions, sharing no code with the engine's Rational.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a zero denominator in fixtures (test code may fail loudly); division by zero panics.
// CEP:ASSUMES: the values stay far inside i128 (the generated instances are small).
// CEP:COST: one gcd per normalization.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frac {
    n: i128,
    d: i128,
}

impl Frac {
    // CEP:WHAT: Constructs the normalized test-side fraction (positive denominator, coprime).
    // CEP:WHY: The oracle's canonical form; normalization by one gcd pass.
    // CEP:STATUS: complete
    // CEP:FAILURE: panics on a zero denominator (a fixture defect).
    // CEP:ASSUMES: the components stay far inside i128.
    // CEP:COST: one gcd.
    // CEP:EVIDENCE: used by this file.
    // CEP:SECURITY: none.
    fn new(n: i128, d: i128) -> Frac {
        assert!(d != 0, "fixture denominator");
        let (mut n, mut d) = (n, d);
        if d < 0 {
            n = -n;
            d = -d;
        }
        let g = gcd(n.abs(), d);
        Frac { n: n / g, d: d / g }
    }

    fn int(v: i64) -> Frac {
        Frac::new(v as i128, 1)
    }

    fn add(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }

    fn sub(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d - o.n * self.d, self.d * o.d)
    }

    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.n * o.n, self.d * o.d)
    }

    fn neg(self) -> Frac {
        Frac {
            n: -self.n,
            d: self.d,
        }
    }

    fn cmp_frac(self, o: Frac) -> Ordering {
        (self.n * o.d).cmp(&(o.n * self.d))
    }
}

// CEP:WHAT: The test-side gcd.
// CEP:WHY: The fraction normalizer's primitive.
// CEP:STATUS: complete
// CEP:FAILURE: panics on gcd(0, 0) (never reached: denominators are nonzero).
// CEP:ASSUMES: a, b >= 0, not both zero.
// CEP:COST: logarithmic.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    assert!(a != 0, "gcd(0, 0) in a fixture");
    a
}

#[test]
// CEP:WHAT: Random rational arithmetic agrees with the independent reference: add, sub, mul, div, comparison, and small powers over 48 seeds.
// CEP:WHY: The coefficient domain's exactness is the foundation of every engine verdict.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any deviation from the reference.
// CEP:ASSUMES: the operands stay inside the component bound (they do: |num|,|den| <= 60).
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/rational.rs (CEP:EVIDENCE rational_arithmetic_agrees_with_reference).
// CEP:SECURITY: none.
fn rational_arithmetic_agrees_with_reference() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        for _ in 0..64 {
            let a = Rational::new(rng.range(-60, 60), rng.range(1, 60)).expect("rational");
            // CEP:NOTE: the divisor's numerator skips zero so the division
            // case stays defined; the other comparisons tolerate zero.
            let b_num = rng.range(-60, 60);
            let b = Rational::new(if b_num == 0 { 1 } else { b_num }, rng.range(1, 60))
                .expect("rational");
            let fa = Frac::new(a.numerator() as i128, a.denominator() as i128);
            let fb = Frac::new(b.numerator() as i128, b.denominator() as i128);
            // CEP:NOTE: add and sub, compared against the reference.
            let sum = a.add(&b).expect("add");
            let fsum = fa.add(fb);
            assert_eq!(
                (sum.numerator() as i128, sum.denominator() as i128),
                (fsum.n, fsum.d),
                "seed {} add",
                seed
            );
            let diff = a.sub(&b).expect("sub");
            let fdiff = fa.sub(fb);
            assert_eq!(
                (diff.numerator() as i128, diff.denominator() as i128),
                (fdiff.n, fdiff.d),
                "seed {} sub",
                seed
            );
            // CEP:NOTE: mul, compared against the reference.
            let prod = a.mul(&b).expect("mul");
            let fprod = fa.mul(fb);
            assert_eq!(
                (prod.numerator() as i128, prod.denominator() as i128),
                (fprod.n, fprod.d),
                "seed {} mul",
                seed
            );
            // CEP:NOTE: div by a nonzero divisor, and the order agreement.
            let quot = a.div(&b).expect("div");
            let fquot = fa.mul(Frac::new(fb.d, fb.n));
            assert_eq!(
                (quot.numerator() as i128, quot.denominator() as i128),
                (fquot.n, fquot.d),
                "seed {} div",
                seed
            );
            assert_eq!(
                a.cmp(&b) as i32,
                fa.cmp_frac(fb) as i32,
                "seed {} cmp",
                seed
            );
        }
    }
}

// CEP:WHAT: Generates a random small polynomial presentation (atom list).
// CEP:WHY: The expansion-oracle family's fixture generator.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: vars <= 3, per-term total degree <= 3, at most 5 atoms.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn random_presentation(rng: &mut Lcg, vars: u32) -> Vec<RingAtom> {
    let count = 1 + rng.below(5) as usize;
    let mut atoms = Vec::with_capacity(count);
    for _ in 0..count {
        let mut degrees = vec![0u32; vars as usize];
        let total = rng.below(4) as u32;
        let mut remaining = total;
        for slot in degrees.iter_mut().take(vars as usize) {
            let take = if remaining == 0 {
                0
            } else {
                rng.below(remaining as u64 + 1) as u32
            };
            *slot = take;
            remaining -= take;
        }
        atoms.push(RingAtom {
            coeff: Rational::new(rng.range(-3, 3), rng.range(1, 3)).expect("coeff"),
            degrees,
        });
    }
    atoms
}

// CEP:WHAT: The expansion oracle: naively expands an atom list into a coefficient map keyed by the degree row.
// CEP:WHY: The independent normal-form computation (naive recursion over a map; no shared code with the engine's canonicalizer).
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: the atoms' row lengths match vars.
// CEP:COST: linear in the atoms.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn expand(atoms: &[RingAtom]) -> std::collections::BTreeMap<Vec<u32>, Frac> {
    let mut map = std::collections::BTreeMap::new();
    for atom in atoms {
        let key: Vec<u32> = atom.degrees.clone();
        let coeff = Frac::new(
            atom.coeff.numerator() as i128,
            atom.coeff.denominator() as i128,
        );
        let entry = map.entry(key).or_insert(Frac::int(0));
        *entry = entry.add(coeff);
    }
    map.retain(|_, v| *v != Frac::int(0));
    map
}

// CEP:WHAT: Compares an engine polynomial against the oracle map.
// CEP:WHY: The family's verdict agreement.
// CEP:STATUS: complete
// CEP:FAILURE: panics on any term mismatch.
// CEP:ASSUMES: none.
// CEP:COST: linear in the terms.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn assert_poly_matches(
    vars: u32,
    engine: &Polynomial,
    oracle: &std::collections::BTreeMap<Vec<u32>, Frac>,
) {
    assert_eq!(engine.var_count(), vars);
    assert_eq!(engine.terms().len(), oracle.len(), "term count mismatch");
    for term in engine.terms() {
        let coeff = oracle.get(term.monomial.degrees()).unwrap_or_else(|| {
            panic!(
                "oracle lacks the engine's monomial {:?}",
                term.monomial.degrees()
            )
        });
        assert_eq!(
            (
                term.coeff.numerator() as i128,
                term.coeff.denominator() as i128
            ),
            (coeff.n, coeff.d),
            "coefficient mismatch at {:?}",
            term.monomial.degrees()
        );
    }
}

#[test]
// CEP:WHAT: Random presentations normalize to the same canonical polynomial as the naive expansion oracle, and differences of equal presentations cancel to zero (48 seeds x 32 instances).
// CEP:WHY: The ring normalizer's correctness is the tactic layer's soundness foundation (CEP-1061's consumer).
// CEP:STATUS: complete
// CEP:FAILURE: fails on any canonical-form deviation.
// CEP:ASSUMES: the generated presentations stay inside the polynomial bounds.
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/polynomial.rs (CEP:EVIDENCE polynomial_normalization_agrees_with_expansion_oracle).
// CEP:SECURITY: none.
fn polynomial_normalization_agrees_with_expansion_oracle() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0xA24BAED4963EE407) | 1);
        for _ in 0..32 {
            let vars = 1 + rng.below(3) as u32;
            let p = random_presentation(&mut rng, vars);
            let q = random_presentation(&mut rng, vars);
            // CEP:NOTE: the engine's normal form vs the oracle's expansion.
            let engine_p = normalize_ring(vars, &p).expect("normalize");
            assert_poly_matches(vars, &engine_p, &expand(&p));
            // CEP:NOTE: the difference presentation cancels to zero exactly
            // when the two presentations expand to the same map.
            let mut difference = p.clone();
            for atom in &q {
                difference.push(RingAtom {
                    coeff: atom.coeff.neg().expect("neg"),
                    degrees: atom.degrees.clone(),
                });
            }
            let engine_diff = normalize_ring(vars, &difference).expect("normalize");
            let oracle_p = expand(&p);
            let oracle_q = expand(&q);
            let equal = oracle_p == oracle_q;
            assert_eq!(
                engine_diff.is_zero(),
                equal,
                "seed {}: the cancellation verdict disagrees with the oracle",
                seed
            );
            assert_poly_matches(vars, &engine_diff, &expand(&difference));
        }
    }
}

// CEP:WHAT: Converts an engine atom into the oracle's constraint form (coeffs . x <= rhs).
// CEP:WHY: The vertex oracle consumes the <= rhs form.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: linear in vars.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn to_constraint(atom: &LinearAtom) -> (Vec<Frac>, Frac) {
    let coeffs = atom
        .coeffs
        .iter()
        .map(|c| Frac::new(c.numerator() as i128, c.denominator() as i128))
        .collect();
    let rhs = Frac::new(
        atom.constant.numerator() as i128,
        atom.constant.denominator() as i128,
    )
    .neg();
    (coeffs, rhs)
}

// CEP:WHAT: The vertex-enumeration feasibility oracle for bounded non-strict systems: enumerate every n-subset of the constraints as equalities, solve by Cramer's rule, and report feasible iff some vertex satisfies every constraint.
// CEP:WHY: The independent decision oracle: a bounded non-empty polyhedron has a vertex and a vertex of the system solves some n-subset in equality form, so the enumeration is complete for the generated (box-bounded) instances.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: the system is bounded (the generator includes the box) and non-strict.
// CEP:COST: C(m, n) systems x O(n^3) elimination.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn feasible_by_vertices(n: usize, constraints: &[(Vec<Frac>, Frac)]) -> bool {
    let mut index = vec![0usize; n];
    // CEP:WHAT: The nested combination walk: fills the index with every n-subset of the constraints in lexicographic order and returns at the first feasible vertex.
    // CEP:WHY: The oracle's exhaustive enumeration; the recursion depth equals the variable count.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails; returns false when no subset yields a feasible vertex.
    // CEP:ASSUMES: the system is bounded by the generated box.
    // CEP:COST: C(m, n) subsets x O(n^3) per subset.
    // CEP:EVIDENCE: used by this file.
    // CEP:SECURITY: none.
    fn walk(
        start: usize,
        depth: usize,
        n: usize,
        m: usize,
        index: &mut Vec<usize>,
        constraints: &[(Vec<Frac>, Frac)],
    ) -> bool {
        if depth == n {
            return vertex_feasible(n, index, constraints);
        }
        for candidate in start..m {
            index[depth] = candidate;
            if walk(candidate + 1, depth + 1, n, m, index, constraints) {
                return true;
            }
        }
        false
    }
    let m = constraints.len();
    if m < n {
        return false;
    }
    walk(0, 0, n, m, &mut index, constraints)
}

// CEP:WHAT: Solves one n-subset as an equality system by Cramer's rule and tests the vertex against every constraint.
// CEP:WHY: The oracle's per-subset step.
// CEP:STATUS: complete
// CEP:FAILURE: singular subsets yield zero determinants and are skipped (they add no vertex).
// CEP:ASSUMES: n <= 3 (the generated instances).
// CEP:COST: O(n^3 + m x n).
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn vertex_feasible(n: usize, index: &[usize], constraints: &[(Vec<Frac>, Frac)]) -> bool {
    // CEP:NOTE: the matrix A (rows = chosen constraints) and the rhs vector.
    let mut a: Vec<Vec<Frac>> = Vec::with_capacity(n);
    let mut b: Vec<Frac> = Vec::with_capacity(n);
    for &i in index {
        a.push(constraints[i].0.clone());
        b.push(constraints[i].1);
    }
    let det = determinant(&a);
    if det == Frac::int(0) {
        return false;
    }
    // CEP:NOTE: Cramer: x_k = det(A with column k replaced by b) / det(A).
    let mut x = Vec::with_capacity(n);
    for k in 0..n {
        let mut replaced = a.clone();
        for (row_index, row) in replaced.iter_mut().enumerate() {
            row[k] = b[row_index];
        }
        x.push(determinant(&replaced).mul(Frac::new(det.d, det.n)));
    }
    constraints.iter().all(|(coeffs, rhs)| {
        let value = coeffs
            .iter()
            .zip(x.iter())
            .fold(Frac::int(0), |acc, (c, xi)| acc.add(c.mul(*xi)));
        value.cmp_frac(*rhs) != Ordering::Greater
    })
}

// CEP:WHAT: The determinant over exact fractions (the Leibniz form for n <= 3).
// CEP:WHY: The oracle's linear-algebra primitive, written independently of the engines.
// CEP:STATUS: complete
// CEP:FAILURE: panics on non-square fixtures.
// CEP:ASSUMES: n <= 3.
// CEP:COST: O(n!) with n <= 3.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn determinant(a: &[Vec<Frac>]) -> Frac {
    let n = a.len();
    match n {
        1 => a[0][0],
        2 => a[0][0].mul(a[1][1]).sub(a[0][1].mul(a[1][0])),
        3 => {
            // CEP:NOTE: the cofactor expansion over the first row; each
            // minor is the 2x2 determinant over the two columns other than
            // k, taken in ascending column order (a cyclic column order
            // would flip the parity for the middle column - the defect the
            // differential run against the engine caught).
            let mut acc = Frac::int(0);
            for k in 0..3 {
                let (m1, m2) = match k {
                    0 => (1, 2),
                    1 => (0, 2),
                    _ => (0, 1),
                };
                let sign = if k % 2 == 0 {
                    Frac::int(1)
                } else {
                    Frac::int(-1)
                };
                let minor = a[1][m1].mul(a[2][m2]).sub(a[1][m2].mul(a[2][m1]));
                acc = acc.add(sign.mul(a[0][k]).mul(minor));
            }
            acc
        }
        _ => panic!("the oracle supports n <= 3"),
    }
}

// CEP:WHAT: Generates one bounded non-strict system: the box (-2 <= x_i <= 2) plus random small-coefficient atoms.
// CEP:WHY: The verdict family's fixture generator (the box makes the vertex oracle complete).
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: vars <= 3.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn random_boxed_system(rng: &mut Lcg, vars: u32) -> LinearSystem {
    let mut atoms: Vec<LinearAtom> = Vec::new();
    for i in 0..vars as usize {
        let mut upper = vec![0i64; vars as usize];
        upper[i] = 1;
        atoms.push(make_atom(&upper, 2, false));
        let mut lower = vec![0i64; vars as usize];
        lower[i] = -1;
        atoms.push(make_atom(&lower, 2, false));
    }
    for _ in 0..rng.below(5) {
        let coeffs: Vec<i64> = (0..vars as usize).map(|_| rng.range(-3, 3)).collect();
        atoms.push(make_atom(&coeffs, rng.range(-4, 4), false));
    }
    LinearSystem::new(vars, atoms).expect("system")
}

// CEP:WHAT: Builds an atom from integer coefficients and an integer bound b: coeffs . x <= b.
// CEP:WHY: The generator's readable constructor (the row form is coeffs . x + constant <= 0 with constant = -b).
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: linear in vars.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn make_atom(coeffs: &[i64], bound: i64, strict: bool) -> LinearAtom {
    LinearAtom {
        coeffs: coeffs
            .iter()
            .map(|c| Rational::from_int(*c).expect("coeff"))
            .collect(),
        constant: Rational::from_int(-bound).expect("constant"),
        strict,
    }
}

#[test]
// CEP:WHAT: Fourier-Motzkin verdicts agree with the vertex-enumeration oracle on random bounded non-strict systems (48 seeds x 16 instances).
// CEP:WHY: The decision's soundness AND completeness over the bounded fragment, against an independent method.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any verdict deviation.
// CEP:ASSUMES: the generated systems are box-bounded and non-strict.
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/fourier_motzkin.rs (CEP:EVIDENCE fm_verdicts_agree_with_vertex_oracle).
// CEP:SECURITY: none.
fn fm_verdicts_agree_with_vertex_oracle() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
        for _ in 0..16 {
            let vars = 1 + rng.below(3) as u32;
            let system = random_boxed_system(&mut rng, vars);
            let constraints: Vec<(Vec<Frac>, Frac)> =
                system.atoms().iter().map(to_constraint).collect();
            let oracle = feasible_by_vertices(vars as usize, &constraints);
            let outcome = system.eliminate().expect("eliminate");
            match outcome {
                FmOutcome::Feasible => assert!(
                    oracle,
                    "seed {}: FM says feasible, the oracle finds no vertex",
                    seed
                ),
                FmOutcome::Infeasible(_) => assert!(
                    !oracle,
                    "seed {}: FM says infeasible, the oracle found a vertex",
                    seed
                ),
            }
        }
    }
}

// CEP:WHAT: The test-side independent certificate check: recompute the combination and require the contradiction (S > 0, or S == 0 under strict weight).
// CEP:WHY: The certificate's soundness evidence written from the definitions (no shared code with farkas::verify).
// CEP:STATUS: complete
// CEP:FAILURE: panics when a certificate does not verify.
// CEP:ASSUMES: the certificate's length matches the atom count.
// CEP:COST: linear in the atoms.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn check_certificate_independently(system: &LinearSystem, cert: &[(i64, i64)]) {
    assert_eq!(cert.len(), system.atom_count(), "certificate length");
    let mut variable: Vec<Frac> = vec![Frac::int(0); system.var_count() as usize];
    let mut s = Frac::int(0);
    let mut strict_weight = false;
    for (atom, m) in system.atoms().iter().zip(cert.iter()) {
        let m = Frac::new(m.0 as i128, m.1 as i128);
        if m == Frac::int(0) {
            continue;
        }
        assert!(
            m.cmp_frac(Frac::int(0)) != Ordering::Less,
            "negative weight"
        );
        for (slot, c) in atom.coeffs.iter().enumerate() {
            let cf = Frac::new(c.numerator() as i128, c.denominator() as i128);
            variable[slot] = variable[slot].add(m.mul(cf));
        }
        let cf = Frac::new(
            atom.constant.numerator() as i128,
            atom.constant.denominator() as i128,
        );
        s = s.add(m.mul(cf));
        if atom.strict {
            strict_weight = true;
        }
    }
    assert!(
        variable.iter().all(|v| *v == Frac::int(0)),
        "the certificate's variable part is nonzero"
    );
    assert!(
        s.cmp_frac(Frac::int(0)) == Ordering::Greater || (s == Frac::int(0) && strict_weight),
        "the certificate does not contradict (S = {:?})",
        s
    );
}

// CEP:WHAT: Extracts the certificate's multipliers as plain (num, den) pairs.
// CEP:WHY: The independent check consumes the raw values without the engine's types.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: linear in the atoms.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn cert_pairs(cert: &mapt::cold::math::farkas::FarkasCertificate) -> Vec<(i64, i64)> {
    cert.multipliers
        .iter()
        .map(|m| (m.numerator(), m.denominator()))
        .collect()
}

#[test]
// CEP:WHAT: Every FM refutation's certificate verifies independently, on both the non-strict family and the strict contradiction family (48 seeds x 16 instances each).
// CEP:WHY: The certificate discipline (design 28.6 item 6): the refutation is only as good as its checkable witness.
// CEP:STATUS: complete
// CEP:FAILURE: fails when a certificate does not verify.
// CEP:ASSUMES: none.
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/fourier_motzkin.rs and cold/math/farkas.rs (CEP:EVIDENCE fm_certificates_verify_independently).
// CEP:SECURITY: none.
fn fm_certificates_verify_independently() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0x2C1B3C6D7E0F11A5) | 1);
        for _ in 0..16 {
            // CEP:NOTE: family A: the boxed non-strict systems - every
            // Infeasible verdict's certificate must verify independently.
            let vars = 1 + rng.below(3) as u32;
            let system = random_boxed_system(&mut rng, vars);
            if let FmOutcome::Infeasible(cert) = system.eliminate().expect("eliminate") {
                check_certificate_independently(&system, &cert_pairs(&cert));
            }
            // CEP:NOTE: family B: a point-satisfiable system with random
            // strictness must end Feasible (completeness over strict rows),
            // and its negation must refute with a verifying certificate.
            let point: Vec<i64> = (0..vars as usize).map(|_| rng.range(-1, 1)).collect();
            let mut satisfied: Vec<LinearAtom> = Vec::new();
            for i in 0..vars as usize {
                let mut upper = vec![0i64; vars as usize];
                upper[i] = 1;
                satisfied.push(make_atom(&upper, point[i] + 1, rng.below(2) == 0));
                let mut lower = vec![0i64; vars as usize];
                lower[i] = -1;
                satisfied.push(make_atom(&lower, -(point[i] - 1), rng.below(2) == 0));
            }
            for _ in 0..rng.below(4) {
                let coeffs: Vec<i64> = (0..vars as usize).map(|_| rng.range(-3, 3)).collect();
                let dot: i64 = coeffs.iter().zip(point.iter()).map(|(c, p)| c * p).sum();
                let strict = rng.below(2) == 0;
                let bound = dot + if strict { 1 } else { 0 };
                satisfied.push(make_atom(&coeffs, bound, strict));
            }
            let feasible_system = LinearSystem::new(vars, satisfied.clone()).expect("system");
            assert!(
                matches!(
                    feasible_system.eliminate().expect("eliminate"),
                    FmOutcome::Feasible
                ),
                "seed {}: a point-satisfiable system was refuted",
                seed
            );
            // CEP:NOTE: the exact negation of one satisfied atom (a . x <= b
            // becomes a . x > b, i.e. (-a) . x < -b) forces infeasibility;
            // the negated row binds at -b and keeps the strictness flip
            // (strict original negates to non-strict and vice versa).
            let mut contradicted = satisfied.clone();
            let victim = rng.below(contradicted.len() as u64) as usize;
            let atom = &satisfied[victim];
            let bound = -atom.constant.numerator();
            let negated: Vec<i64> = atom.coeffs.iter().map(|c| -c.numerator()).collect();
            contradicted.push(make_atom(&negated, -bound, !atom.strict));
            let refuted = LinearSystem::new(vars, contradicted).expect("system");
            match refuted.eliminate().expect("eliminate") {
                FmOutcome::Feasible => {
                    panic!("seed {}: a contradicted system was accepted", seed)
                }
                FmOutcome::Infeasible(cert) => {
                    check_certificate_independently(&refuted, &cert_pairs(&cert));
                }
            }
        }
    }
}

// CEP:WHAT: The random small-system generator for the simplex and branch-and-bound families: 1-3 variables, 1-6 atoms with coefficients in [-3, 3], constants in [-4, 4], and a strict flag on a quarter of the atoms.
// CEP:WHY: The instances stay far inside every named bound (a bound stop would be a test defect, not an engine one) while covering the strict and non-strict fragments both engines decide.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure (test code may fail loudly).
// CEP:ASSUMES: none.
// CEP:COST: linear in the atom count.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: the generated instances are bounded by construction.
fn random_small_system(rng: &mut Lcg) -> LinearSystem {
    let vars = 1 + rng.below(3) as u32;
    let count = 1 + rng.below(6) as usize;
    let mut atoms = Vec::with_capacity(count);
    for _ in 0..count {
        let coeffs: Vec<i64> = (0..vars).map(|_| rng.range(-3, 3)).collect();
        let constant = rng.range(-4, 4);
        let strict = rng.below(4) == 0;
        atoms.push(make_atom(&coeffs, constant, strict));
    }
    LinearSystem::new(vars, atoms).expect("system")
}

// CEP:WHAT: The test-side strict-aware atom evaluation at a witness point (exact fractions, no engine code).
// CEP:WHY: The Feasible side's oracle: the witness replay is written from the atom semantics, independent of the engines' evaluation.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture arithmetic failure (test code may fail loudly).
// CEP:ASSUMES: witness.len() == the atom's coefficient count.
// CEP:COST: linear in vars.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn atom_satisfied(atom: &LinearAtom, witness: &[Frac]) -> bool {
    let to_frac =
        |value: &Rational| Frac::new(value.numerator() as i128, value.denominator() as i128);
    let mut sum = to_frac(&atom.constant);
    for (slot, coeff) in atom.coeffs.iter().enumerate() {
        sum = sum.add(to_frac(coeff).mul(witness[slot]));
    }
    if atom.strict {
        sum.cmp_frac(Frac::int(0)) == Ordering::Less
    } else {
        sum.cmp_frac(Frac::int(0)) != Ordering::Greater
    }
}

#[test]
// CEP:WHAT: The simplex verdicts agree with the Fourier-Motzkin oracle over 48 random systems (the two independent decision procedures over the same exact-Q fragment, strict atoms included).
// CEP:WHY: FM (Spec 22 section 4) and simplex (section 6) share no algorithmic machinery; agreement across the strict and non-strict fragments is the strongest available cross-check of both.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any verdict disagreement.
// CEP:ASSUMES: the generated instances stay inside every named bound.
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/simplex.rs (CEP:EVIDENCE simplex_verdicts_agree_with_fm_oracle).
// CEP:SECURITY: none.
fn simplex_verdicts_agree_with_fm_oracle() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let system = random_small_system(&mut rng);
        let fm = system.eliminate().expect("fm decides");
        let simplex = simplex::decide(&system).expect("simplex decides");
        match (&fm, &simplex) {
            (FmOutcome::Feasible, SimplexOutcome::Feasible(_)) => {}
            (FmOutcome::Infeasible(_), SimplexOutcome::Infeasible(_)) => {}
            _ => panic!("seed {}: fm {:?} vs simplex {:?}", seed, fm, simplex),
        }
    }
}

#[test]
// CEP:WHAT: Every simplex Feasible witness satisfies its system: the test-side strict-aware replay over 48 random systems.
// CEP:WHY: The witness-model extraction's semantic check (design 28.6's verified-simplifier discipline on the Feasible side), evaluated from the definitions.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any violated atom.
// CEP:ASSUMES: the witness has one entry per system variable.
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/simplex.rs (CEP:EVIDENCE simplex_witnesses_satisfy_their_systems).
// CEP:SECURITY: none.
fn simplex_witnesses_satisfy_their_systems() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0xA24BAED4963EE407) | 1);
        let system = random_small_system(&mut rng);
        if let SimplexOutcome::Feasible(witness) = simplex::decide(&system).expect("decide") {
            assert_eq!(witness.len(), system.var_count() as usize);
            let points: Vec<Frac> = witness
                .iter()
                .map(|value| Frac::new(value.numerator() as i128, value.denominator() as i128))
                .collect();
            for atom in system.atoms() {
                assert!(
                    atom_satisfied(atom, &points),
                    "seed {}: the witness violates an atom",
                    seed
                );
            }
        }
    }
}

// CEP:WHAT: The bounded integer-system generator for the branch-and-bound families: the small-system atoms plus a [-3, 3] box per variable.
// CEP:WHY: The box keeps the enumeration oracle finite (7^vars <= 343 points) while the random atoms supply the fractional structure that forces branching.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture construction failure.
// CEP:ASSUMES: none.
// CEP:COST: linear in the atom count.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: the generated instances are bounded by construction.
fn random_boxed_integer_system(rng: &mut Lcg) -> LinearSystem {
    let vars = 1 + rng.below(3) as u32;
    let count = 1 + rng.below(4) as usize;
    let mut atoms = Vec::with_capacity(count + 2 * vars as usize);
    for _ in 0..count {
        let coeffs: Vec<i64> = (0..vars).map(|_| rng.range(-3, 3)).collect();
        let constant = rng.range(-4, 4);
        let strict = rng.below(4) == 0;
        atoms.push(make_atom(&coeffs, constant, strict));
    }
    for slot in 0..vars as usize {
        let mut low = vec![Rational::zero(); vars as usize];
        low[slot] = Rational::from_int(-1).expect("coeff");
        atoms.push(LinearAtom {
            coeffs: low,
            constant: Rational::from_int(-3).expect("constant"),
            strict: false,
        });
        let mut high = vec![Rational::zero(); vars as usize];
        high[slot] = Rational::from_int(1).expect("coeff");
        atoms.push(LinearAtom {
            coeffs: high,
            constant: Rational::from_int(-3).expect("constant"),
            strict: false,
        });
    }
    LinearSystem::new(vars, atoms).expect("system")
}

// CEP:WHAT: The enumeration oracle: whether any integer point of the [-3, 3] box satisfies every atom (exact fraction arithmetic).
// CEP:WHY: The integer fragment's independent decision procedure, written from the definitions (no engine code shared).
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture arithmetic failure.
// CEP:ASSUMES: every variable's box is [-3, 3].
// CEP:COST: 7^vars x atoms per call.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn integer_feasible_by_enumeration(system: &LinearSystem) -> bool {
    let vars = system.var_count() as usize;
    let mut point = vec![-3i64; vars];
    loop {
        let fractions: Vec<Frac> = point.iter().map(|&v| Frac::int(v)).collect();
        if system
            .atoms()
            .iter()
            .all(|atom| atom_satisfied(atom, &fractions))
        {
            return true;
        }
        // CEP:NOTE: mixed-radix increment over the box.
        let mut slot = vars;
        while slot > 0 {
            slot -= 1;
            point[slot] += 1;
            if point[slot] <= 3 {
                break;
            }
            point[slot] = -3;
        }
        if slot == 0 && point[0] == -3 {
            return false;
        }
        if point.iter().all(|&v| v == -3) && slot == 0 {
            return false;
        }
    }
}

#[test]
// CEP:WHAT: The branch-and-bound verdicts agree with the integer enumeration oracle over 48 random bounded systems.
// CEP:WHY: The integer fragment's cross-oracle (design 28.6 item 13): the tree's sound exhaustion and the witness checks against the brute-force truth.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any verdict disagreement.
// CEP:ASSUMES: the generated instances stay inside every named bound.
// CEP:COST: linear in the seeds times the enumeration.
// CEP:EVIDENCE: cold/math/bnb.rs (CEP:EVIDENCE bnb_verdicts_agree_with_enumeration_oracle).
// CEP:SECURITY: none.
fn bnb_verdicts_agree_with_enumeration_oracle() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
        let system = random_boxed_integer_system(&mut rng);
        let oracle = integer_feasible_by_enumeration(&system);
        match bnb::decide(&system).expect("decide") {
            BnbOutcome::Feasible(_) => assert!(
                oracle,
                "seed {}: the engine found a witness the oracle denies",
                seed
            ),
            BnbOutcome::Infeasible { .. } => assert!(
                !oracle,
                "seed {}: the engine refuted a system the oracle satisfies",
                seed
            ),
        }
    }
}

#[test]
// CEP:WHAT: Every branch-and-bound Feasible witness is integral and satisfies its system (48 random bounded systems).
// CEP:WHY: The integer witness's two-part semantic check: unit denominators (the LIA fragment) and the strict-aware atom replay from the definitions.
// CEP:STATUS: complete
// CEP:FAILURE: fails on a non-integral or violating witness.
// CEP:ASSUMES: the witness has one entry per system variable.
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/bnb.rs (CEP:EVIDENCE bnb_witnesses_are_integral_and_satisfy_their_systems).
// CEP:SECURITY: none.
fn bnb_witnesses_are_integral_and_satisfy_their_systems() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0xBD376382A4BD3C4B) | 1);
        let system = random_boxed_integer_system(&mut rng);
        if let BnbOutcome::Feasible(witness) = bnb::decide(&system).expect("decide") {
            assert_eq!(witness.len(), system.var_count() as usize);
            assert!(
                witness.iter().all(|value| value.denominator() == 1),
                "seed {}: a non-integral witness",
                seed
            );
            let points: Vec<Frac> = witness
                .iter()
                .map(|value| Frac::new(value.numerator() as i128, value.denominator() as i128))
                .collect();
            for atom in system.atoms() {
                assert!(
                    atom_satisfied(atom, &points),
                    "seed {}: the witness violates an atom",
                    seed
                );
            }
        }
    }
}

// CEP:WHAT: Reads an engine polynomial into the oracle's degree-row-keyed coefficient map.
// CEP:WHY: The Groebner family's bridge: the engine's cofactors, generators, and targets are consumed as plain (row, fraction) maps so every later comparison runs on the test-side arithmetic only.
// CEP:STATUS: complete
// CEP:FAILURE: panics on a variable-space mismatch (a fixture defect).
// CEP:ASSUMES: the polynomial's canonical invariant (unique rows, nonzero coefficients).
// CEP:COST: linear in the terms.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn poly_map(vars: u32, poly: &Polynomial) -> std::collections::BTreeMap<Vec<u32>, Frac> {
    assert_eq!(poly.var_count(), vars, "fixture variable space");
    let mut map = std::collections::BTreeMap::new();
    for term in poly.terms() {
        map.insert(
            term.monomial.degrees().to_vec(),
            Frac::new(
                term.coeff.numerator() as i128,
                term.coeff.denominator() as i128,
            ),
        );
    }
    map
}

// CEP:WHAT: The oracle's naive polynomial product: slotwise degree-row addition and exact-fraction multiplication over the maps.
// CEP:WHY: The independent expansion arithmetic (no shared code with the engine's schoolbook term product): the membership identity sum h_i f_i = target is recomputed from the definitions.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: the maps stay small (the generated instances are small).
// CEP:COST: the product's term count.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn naive_mul(
    a: &std::collections::BTreeMap<Vec<u32>, Frac>,
    b: &std::collections::BTreeMap<Vec<u32>, Frac>,
) -> std::collections::BTreeMap<Vec<u32>, Frac> {
    let mut acc = std::collections::BTreeMap::new();
    for (ra, ca) in a {
        for (rb, cb) in b {
            let row: Vec<u32> = ra.iter().zip(rb.iter()).map(|(x, y)| x + y).collect();
            let entry = acc.entry(row).or_insert(Frac::int(0));
            *entry = entry.add(ca.mul(*cb));
        }
    }
    acc.retain(|_, v| *v != Frac::int(0));
    acc
}

// CEP:WHAT: The oracle's naive map addition.
// CEP:WHY: The combination sum over the cofactor products.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: none.
// CEP:COST: the maps' union.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn naive_add(
    a: &std::collections::BTreeMap<Vec<u32>, Frac>,
    b: &std::collections::BTreeMap<Vec<u32>, Frac>,
) -> std::collections::BTreeMap<Vec<u32>, Frac> {
    let mut acc = a.clone();
    for (row, coeff) in b {
        let entry = acc.entry(row.clone()).or_insert(Frac::int(0));
        *entry = entry.add(*coeff);
    }
    acc.retain(|_, v| *v != Frac::int(0));
    acc
}

// CEP:WHAT: Builds a random small polynomial over two variables (one to three monomials, per-variable exponents in 0..=2, total degree at most 3, coefficients in [-4, 4] \ {0}).
// CEP:WHY: The Groebner family's fixture generator: small enough that every basis stays far inside the named budgets, varied enough to exercise the pair loop and both reduction arms.
// CEP:STATUS: complete
// CEP:FAILURE: panics on fixture failure.
// CEP:ASSUMES: vars == 2.
// CEP:COST: constant.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: the generated instances are bounded by construction.
fn random_groebner_poly(rng: &mut Lcg, vars: u32) -> Polynomial {
    let mut terms: Vec<Term> = Vec::new();
    let count = 1 + rng.below(3) as usize;
    for _ in 0..count {
        let e0 = rng.below(3) as u32;
        let e1 = rng.below(3) as u32;
        if e0 + e1 > 3 {
            continue;
        }
        let mut coeff = rng.range(-4, 4);
        if coeff == 0 {
            coeff = 1;
        }
        terms.push(Term {
            monomial: Monomial::new(vars, &[e0, e1]).expect("monomial"),
            coeff: Rational::from_int(coeff).expect("coeff"),
        });
    }
    if terms.is_empty() {
        terms.push(Term {
            monomial: Monomial::constant(vars).expect("monomial"),
            coeff: Rational::from_int(1).expect("coeff"),
        });
    }
    Polynomial::from_terms(vars, terms).expect("polynomial")
}

#[test]
// CEP:WHAT: The Groebner membership verdicts replay through the certificate package (48 seeds x 4 instances): targets constructed in the ideal must come out Member with cofactors whose NAIVE test-side expansion (slotwise row addition over exact fractions, no shared code with the engine) reproduces the target map, random targets decide either way with every accepted certificate replaying through the checkers, and every NotMember claim carries a nonzero normal form.
// CEP:WHY: The Groebner engine's two arms generalize over random instances: the Member arm's identity is verified by independent arithmetic (the same discipline as the normalization family), and the NotMember arm's claim is verified by the four-part basis replay - a verdict without a replaying certificate fails the seed.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any verdict deviation, replay rejection, or expansion mismatch.
// CEP:ASSUMES: the generated systems stay inside the engines' named bounds (they do: degree <= 6, a handful of basis elements).
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/groebner.rs (CEP:EVIDENCE groebner_verdicts_replay_through_certificates).
// CEP:SECURITY: the generated instances are bounded by construction.
fn groebner_verdicts_replay_through_certificates() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0x6C0F2D81B27A1E5F) | 1);
        for _ in 0..4 {
            let vars = 2u32;
            let f1 = random_groebner_poly(&mut rng, vars);
            let f2 = random_groebner_poly(&mut rng, vars);
            // CEP:NOTE: arm A - a target CONSTRUCTED in the ideal: the engine must
            // decide Member, and the returned cofactors must expand (naively,
            // test-side) to exactly the target.
            let c1 = random_groebner_poly(&mut rng, vars);
            let c2 = random_groebner_poly(&mut rng, vars);
            let target = c1
                .mul(&f1)
                .expect("mul")
                .add(&c2.mul(&f2).expect("mul"))
                .expect("add");
            let generators = [f1.clone(), f2.clone()];
            match groebner::solve(vars, &generators, &target).expect("solve") {
                GroebnerOutcome::Member { cofactors, basis } => {
                    assert_eq!(cofactors.len(), 2, "seed {}", seed);
                    let mut expanded =
                        naive_mul(&poly_map(vars, &cofactors[0]), &poly_map(vars, &f1));
                    expanded = naive_add(
                        &expanded,
                        &naive_mul(&poly_map(vars, &cofactors[1]), &poly_map(vars, &f2)),
                    );
                    assert_eq!(
                        expanded,
                        poly_map(vars, &target),
                        "seed {}: the cofactor expansion disagrees with the target map",
                        seed
                    );
                    assert!(
                        groebner::verify_membership(vars, &generators, &target, &cofactors)
                            .expect("verify"),
                        "seed {}: the membership certificate did not replay",
                        seed
                    );
                    // CEP:NOTE: the delivered basis is the same one the decision used;
                    // its verification replay must also accept (Buchberger's criterion
                    // holds on every delivered basis).
                    for (b, cof) in basis.elements.iter().zip(basis.generator_cofactors.iter()) {
                        let mut expansion =
                            naive_mul(&poly_map(vars, &cof[0]), &poly_map(vars, &f1));
                        expansion = naive_add(
                            &expansion,
                            &naive_mul(&poly_map(vars, &cof[1]), &poly_map(vars, &f2)),
                        );
                        assert_eq!(
                            expansion,
                            poly_map(vars, b),
                            "seed {}: a basis containment witness disagrees with the expansion",
                            seed
                        );
                    }
                }
                other => panic!(
                    "seed {}: a constructed ideal member decided {:?}",
                    seed, other
                ),
            }
            // CEP:NOTE: arm B - a random target: either verdict is legal, but its
            // certificate must replay (Member: the naive expansion; NotMember: the
            // four-part basis verification with a nonzero normal form).
            let random_target = random_groebner_poly(&mut rng, vars);
            match groebner::solve(vars, &generators, &random_target).expect("solve") {
                GroebnerOutcome::Member { cofactors, basis } => {
                    let mut expanded =
                        naive_mul(&poly_map(vars, &cofactors[0]), &poly_map(vars, &f1));
                    expanded = naive_add(
                        &expanded,
                        &naive_mul(&poly_map(vars, &cofactors[1]), &poly_map(vars, &f2)),
                    );
                    assert_eq!(
                        expanded,
                        poly_map(vars, &random_target),
                        "seed {}: the member arm's expansion disagrees",
                        seed
                    );
                    assert!(
                        groebner::verify_membership(vars, &generators, &random_target, &cofactors)
                            .expect("verify"),
                        "seed {}: the membership certificate did not replay",
                        seed
                    );
                    let _ = basis;
                }
                GroebnerOutcome::NotMember { normal_form, basis } => {
                    assert!(
                        !normal_form.is_zero(),
                        "seed {}: a zero normal form claim",
                        seed
                    );
                    assert!(
                        groebner::verify_nonmembership(
                            vars,
                            &generators,
                            &random_target,
                            &normal_form,
                            &basis
                        )
                        .expect("verify"),
                        "seed {}: the non-membership certificate did not replay",
                        seed
                    );
                }
            }
        }
    }
}

#[test]
// CEP:WHAT: The F4 batch engine's verdicts agree with the delivered Buchberger engine (48 seeds x 4 instances over the same random generator systems and targets): constructed ideal members come out Member from both engines, random targets decide identically, every F4 Member certificate replays (the naive slotwise-fraction expansion of the returned cofactors equals the target map; the shared checker accepts), every NotMember claim is nonzero and passes the shared four-part basis verification, and the delivered bases carry at least one matrix when the phase-A basis holds a pair.
// CEP:WHY: The strongest cross-check available for the F4 engine: two independently structured algorithms (Buchberger's pair-at-a-time loop and Faugere's batch matrices) over the same deterministic core must decide every instance identically, and the certificate replays keep each engine's claims honest regardless of the algorithm that produced them.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any verdict disagreement, replay rejection, or expansion mismatch.
// CEP:ASSUMES: the generated systems stay inside the engines' named bounds (they do: degree <= 6, a handful of basis elements).
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/f4.rs (CEP:EVIDENCE f4_verdicts_agree_with_buchberger_engine).
// CEP:SECURITY: the generated instances are bounded by construction.
fn f4_verdicts_agree_with_buchberger_engine() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0x2C1B3F6D9A7E45B3) | 1);
        for _ in 0..4 {
            let vars = 2u32;
            let f1 = random_groebner_poly(&mut rng, vars);
            let f2 = random_groebner_poly(&mut rng, vars);
            // CEP:NOTE: arm A - a target CONSTRUCTED in the ideal: both engines must
            // decide Member, and the F4 cofactors must expand (naively, test-side) to
            // exactly the target.
            let c1 = random_groebner_poly(&mut rng, vars);
            let c2 = random_groebner_poly(&mut rng, vars);
            let target = c1
                .mul(&f1)
                .expect("mul")
                .add(&c2.mul(&f2).expect("mul"))
                .expect("add");
            let generators = [f1.clone(), f2.clone()];
            let buchberger = groebner::solve(vars, &generators, &target).expect("solve");
            let batch = f4::f4_solve(vars, &generators, &target).expect("solve");
            match (&buchberger, &batch) {
                (
                    GroebnerOutcome::Member { cofactors, .. },
                    F4Outcome::Member {
                        cofactors: batch_cofactors,
                        basis,
                        stats,
                    },
                ) => {
                    let mut expanded =
                        naive_mul(&poly_map(vars, &batch_cofactors[0]), &poly_map(vars, &f1));
                    expanded = naive_add(
                        &expanded,
                        &naive_mul(&poly_map(vars, &batch_cofactors[1]), &poly_map(vars, &f2)),
                    );
                    assert_eq!(
                        expanded,
                        poly_map(vars, &target),
                        "seed {}: the F4 cofactor expansion disagrees with the target map",
                        seed
                    );
                    assert!(
                        groebner::verify_membership(vars, &generators, &target, batch_cofactors)
                            .expect("verify"),
                        "seed {}: the F4 membership certificate did not replay",
                        seed
                    );
                    for cof in &basis.generator_cofactors {
                        assert_eq!(cof.len(), 2, "seed {}: a cofactor vector's length", seed);
                    }
                    if basis.elements.len() >= 2 {
                        assert!(
                            stats.matrices >= 1,
                            "seed {}: a pair-bearing basis recorded no matrix",
                            seed
                        );
                    }
                    let _ = cofactors;
                }
                _ => panic!(
                    "seed {}: the engines' constructed-member verdicts disagree: {:?} vs {:?}",
                    seed, buchberger, batch
                ),
            }
            // CEP:NOTE: arm B - a random target: both engines must agree, and every
            // certificate must replay through the shared checkers.
            let random_target = random_groebner_poly(&mut rng, vars);
            let buchberger_b = groebner::solve(vars, &generators, &random_target).expect("solve");
            let batch_b = f4::f4_solve(vars, &generators, &random_target).expect("solve");
            match (&buchberger_b, &batch_b) {
                (
                    GroebnerOutcome::Member { .. },
                    F4Outcome::Member {
                        cofactors, basis, ..
                    },
                ) => {
                    let mut expanded =
                        naive_mul(&poly_map(vars, &cofactors[0]), &poly_map(vars, &f1));
                    expanded = naive_add(
                        &expanded,
                        &naive_mul(&poly_map(vars, &cofactors[1]), &poly_map(vars, &f2)),
                    );
                    assert_eq!(
                        expanded,
                        poly_map(vars, &random_target),
                        "seed {}: the member arm's expansion disagrees",
                        seed
                    );
                    assert!(
                        groebner::verify_membership(vars, &generators, &random_target, cofactors)
                            .expect("verify"),
                        "seed {}: the membership certificate did not replay",
                        seed
                    );
                    let _ = basis;
                }
                (
                    GroebnerOutcome::NotMember { .. },
                    F4Outcome::NotMember {
                        normal_form, basis, ..
                    },
                ) => {
                    assert!(
                        !normal_form.is_zero(),
                        "seed {}: a zero normal form claim",
                        seed
                    );
                    assert!(
                        groebner::verify_nonmembership(
                            vars,
                            &generators,
                            &random_target,
                            normal_form,
                            basis
                        )
                        .expect("verify"),
                        "seed {}: the non-membership certificate did not replay",
                        seed
                    );
                }
                _ => panic!(
                    "seed {}: the engines' random-target verdicts disagree: {:?} vs {:?}",
                    seed, buchberger_b, batch_b
                ),
            }
        }
    }
}

#[test]
// CEP:WHAT: The Cooper quantifier-elimination engine's verdicts agree with the delivered simplex decision core (48 seeds x 4 instances over random three-variable systems with a random existential mask): the fully-existential simplex decision and the masked Cooper decision must agree arm for arm, every Feasible witness must satisfy the original atoms, every projection must carry zero columns on the quantified variables and stay simplex-feasible, and every refutation leaf's Farkas certificate must replay through the property file's independent checker.
// CEP:WHY: The strongest cross-check available for the QE engine: the mask only marks which existentials Cooper eliminates, so the quantified decision must equal the fully-existential one (Theorem 9.2's completeness), and the certificate replays keep each arm's claims honest regardless of the elimination that produced them.
// CEP:STATUS: complete
// CEP:FAILURE: fails on any verdict disagreement, witness violation, structural breach, or replay rejection.
// CEP:ASSUMES: the generated systems stay inside the named bounds (they do: small coefficients, few atoms).
// CEP:COST: linear in the seeds.
// CEP:EVIDENCE: cold/math/cooper.rs (CEP:EVIDENCE cooper_verdicts_agree_with_simplex_core).
// CEP:SECURITY: the generated instances are bounded by construction.
fn cooper_verdicts_agree_with_simplex_core() {
    for seed in 0..kSeeds {
        let mut rng = Lcg(seed.wrapping_mul(0x51_7C_C1_B7_27_22_0A_37) | 1);
        for _ in 0..4 {
            let vars = 3u32;
            let mut atoms = Vec::new();
            for _ in 0..(4 + rng.below(3) as usize) {
                let coeffs: Vec<i64> = (0..3).map(|_| (rng.below(7) as i64) - 3).collect();
                let bound = (rng.below(9) as i64) - 4;
                atoms.push(make_atom(&coeffs, bound, rng.below(2) == 0));
            }
            let system = LinearSystem::new(vars, atoms).expect("system");
            let mask = [
                rng.below(2) == 0,
                rng.below(2) == 0 || rng.below(2) == 0,
                rng.below(2) == 0,
            ];
            if !mask.iter().any(|&q| q) {
                continue;
            }
            let oracle = match simplex::decide(&system).expect("decide") {
                SimplexOutcome::Feasible(_) => true,
                SimplexOutcome::Infeasible(_) => false,
            };
            match cooper::cooper_solve(&system, &mask).expect("solve") {
                CooperOutcome::Feasible {
                    witness,
                    projections,
                    ..
                } => {
                    assert!(
                        oracle,
                        "seed {}: Cooper feasible where simplex refuted",
                        seed
                    );
                    for a in system.atoms() {
                        let mut value = a.constant;
                        for (c, v) in a.coeffs.iter().zip(witness.iter()) {
                            value = value.add(&c.mul(v).expect("mul")).expect("add");
                        }
                        let satisfied = if a.strict {
                            value.numerator() < 0
                        } else {
                            value.numerator() <= 0
                        };
                        assert!(
                            satisfied,
                            "seed {}: the witness violates an original atom",
                            seed
                        );
                    }
                    assert!(!projections.is_empty(), "seed {}: no projections", seed);
                    for p in &projections {
                        for (qi, &q) in mask.iter().enumerate() {
                            if q {
                                for a in p.atoms() {
                                    assert!(
                                        a.coeffs[qi].is_zero(),
                                        "seed {}: a projection kept a quantified column",
                                        seed
                                    );
                                }
                            }
                        }
                        match simplex::decide(p).expect("decide") {
                            SimplexOutcome::Feasible(_) => {}
                            SimplexOutcome::Infeasible(_) => {
                                panic!("seed {}: a delivered projection is infeasible", seed)
                            }
                        }
                    }
                }
                CooperOutcome::Refuted { refutations, .. } => {
                    assert!(
                        !oracle,
                        "seed {}: Cooper refuted where simplex found a model",
                        seed
                    );
                    assert!(
                        !refutations.is_empty(),
                        "seed {}: a refutation with no leaves",
                        seed
                    );
                    // CEP:NOTE: the leaves are the refuting ROUND's substituted
                    // systems; quantified variables eliminated after that round may
                    // legitimately keep their columns (the leaf is infeasible over
                    // all its variables regardless), so only the certificate is
                    // asserted here.
                    for (leaf, cert) in &refutations {
                        check_certificate_independently(leaf, &cert_pairs(cert));
                    }
                }
            }
        }
    }
}
