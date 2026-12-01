// CEP:FILE: cold/math/groebner.rs
// CEP:WHAT: The Groebner-basis engine of the cold crate (design 28.6, ticket CEP-1073 narrowed, Spec 22 section 8): Buchberger's algorithm over the delivered polynomial normalizer's canonical graded-lex form (cold/math/polynomial.rs) deciding ideal membership, with the full certificate package - every basis element witnessed into the ideal by its cofactor expansion, the generators' reduction to zero modulo the basis, the S-pair criterion replay proving the basis is a Groebner basis, and the membership cofactors whose expansion the checker recomputes from the certificate alone; this file also hosts the shared engine core both drivers use (the deterministic reduction, phase A's inter-reduction, the S-polynomial construction, the cofactor conversion, and the criterion self-check) and the F4 engine (cold/math/f4.rs) builds on it.
// CEP:WHY: Design 28.6 requires the non-linear polynomial engines to decide membership with checkable certificates and named bounds: the canonical form fixes the monomial order (the graded-lex order of the normalizer, leading term = the canonical vector's last term), Buchberger's loop completes the basis until every S-pair reduces to zero, the criterion self-check verifies the Groebner property in-engine before any outcome leaves, and both outcomes carry a replayable witness - Member carries the cofactor vector h with target = sum h_i f_i (expanded and compared before the outcome leaves; a mismatch is the loud WitnessInvalid), NotMember carries the nonzero normal form whose non-membership is a theorem of the verified basis (the checker replays the basis's three-part verification and the target's reduction). F5 and the other design 28.6 engines remain ticketed (CEP-1073, narrowed).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete (Buchberger; F4 delivered in cold/math/f4.rs; F5 stays ticketed under CEP-1073)
// CEP:FAILURE: MathError::GroebnerPairBudget past kMaxGroebnerPairs, GroebnerBasisCapacity past kMaxGroebnerBasisSize, GroebnerReductionBudget past kMaxGroebnerReductionSteps per reduction run, GroebnerCriterionBreach on a failed criterion self-check; PolyDegreeExceeded when an S-polynomial's lcm escapes the degree bound; PolyTermCapacity, RationalOverflow and PolyShapeUnsupported through the polynomial layer; CertificateShape on a malformed certificate; WitnessInvalid on a failed self-check; no panic path exists on bounded input.
// CEP:ASSUMES: variable counts are below kMaxPolynomialVars; monomial total degrees below kMaxPolynomialDegree; nonzero-term counts below kMaxPolynomialTerms; the coefficient domain satisfies the Rational canonical-form invariant; every basis element is nonzero (zero generators are dropped at the door with all-zero cofactors).
// CEP:COST: one reduction step is one basis scan plus one scaled subtraction (O(B x T log T) over the basis size B and the term bound T); one build is phase A (one inter-reduction per generator) plus the pair loop (kMaxGroebnerPairs S-polynomial reductions); one verification is the basis-size x generator-count expansions plus the S-pair criterion replay; measured as bench CEP-BENCH-0015's math_groebner_solve.
// CEP:EVIDENCE: unit/cold/math_test.rs::{groebner_decides_ideal_membership, groebner_refutes_nonmembership, groebner_pair_loop_adds_basis_elements, groebner_certificate_replay_paths, groebner_zero_generators_edge, groebner_solve_is_deterministic}; property/math_property_test.rs::groebner_verdicts_replay_through_certificates; security/phase6_bounds_test.rs::{groebner_pair_budget_loud, groebner_basis_capacity_loud, groebner_reduction_budget_loud}.
// CEP:SECURITY: every loop is bounded by the named limits (kMaxGroebnerPairs, kMaxGroebnerBasisSize, kMaxGroebnerReductionSteps and the polynomial family); the pair explosion and the basis growth are loud honest failures, never unbounded work.
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; the basis order, the FIFO pair queue, the first-divisor reduction scan and the canonical term vectors are fixed total orders over exact values, so a solve replays identically (CEP&CC 38.10).

use mapt_config::limits::{kMaxGroebnerBasisSize, kMaxGroebnerPairs, kMaxGroebnerReductionSteps};

use super::polynomial::{Monomial, Polynomial, Term};
use super::rational::Rational;
use super::MathError;

/// CEP:WHAT: The computed Groebner basis with its containment witnesses: the basis elements and, per element, the cofactor vector over the ORIGINAL generators whose expansion reproduces the element.
/// CEP:WHY: Basis containment (basis subset of the ideal) is a theorem only with witnesses; the vectors make it replayable by expansion, and the non-membership checker requires them (Spec 22 section 8, Theorem 8.2).
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the representation; the engine self-checks every vector by expansion before the basis leaves.
/// CEP:ASSUMES: elements[i] is nonzero and generator_cofactors[i] has one entry per original generator; elements[i] == the expansion of generator_cofactors[i].
/// CEP:COST: basis-size x generator-count polynomials.
/// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_certificate_replay_paths.
/// CEP:SECURITY: the sizes are bounded by kMaxGroebnerBasisSize and the generator count.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroebnerBasis {
    /// CEP:WHAT: The basis elements in delivery order (phase A's inter-reduced generators, then the pair loop's additions).
    /// CEP:WHY: The reduction scan and the S-pair enumeration run in this fixed order, so the basis order is part of the deterministic replay.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: every element is nonzero; leading monomials are pairwise non-dividing (each survived reduction).
    /// CEP:COST: basis-size polynomials.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_pair_loop_adds_basis_elements.
    /// CEP:SECURITY: length <= kMaxGroebnerBasisSize.
    pub elements: Vec<Polynomial>,
    /// CEP:WHAT: Per basis element, the cofactor vector over the original generators (one polynomial per generator) whose expansion equals the element.
    /// CEP:WHY: The containment witness; the checker recomputes the expansion from the certificate alone (Spec 19's replay discipline).
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: generator_cofactors[j].len() == the original generator count; the expansion identity holds (self-checked at build time).
    /// CEP:COST: basis-size x generator-count polynomials.
    /// CEP:EVIDENCE: property/math_property_test.rs::groebner_verdicts_replay_through_certificates.
    /// CEP:SECURITY: none.
    pub generator_cofactors: Vec<Vec<Polynomial>>,
}

/// CEP:WHAT: The ideal-membership outcome for one target: Member with the cofactor vector (target = sum h_i f_i, self-checked) or NotMember with the nonzero normal form modulo the verified basis.
/// CEP:WHY: Both arms carry their replayable evidence: the Member arm's cofactors are the membership certificate (the checker expands them), the NotMember arm's normal form is the canonical counter-witness whose non-membership rests on the delivered basis (the checker replays the basis's verification and the target's reduction).
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the representation.
/// CEP:ASSUMES: the basis is a Groebner basis of the presented ideal (proven at build time, replayed by the checker).
/// CEP:COST: the cofactors or the normal form, plus the basis.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{groebner_decides_ideal_membership, groebner_refutes_nonmembership}.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GroebnerOutcome {
    /// CEP:WHAT: The target lies in the ideal: cofactors[i] satisfies target == sum_i cofactors[i] * generators[i] (expanded and compared before the outcome leaves).
    /// CEP:WHY: The membership witness in the strongest form: the checker recomputes the expansion from the cofactors alone and accepts exactly the honest claims.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: cofactors.len() == the generator count.
    /// CEP:COST: one polynomial per generator plus the basis.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_decides_ideal_membership.
    /// CEP:SECURITY: none.
    Member {
        /// CEP:WHAT: The cofactor vector over the original generators.
        /// CEP:WHY: The expansion is the membership proof.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: the expansion identity (self-checked at build time).
        /// CEP:COST: one polynomial per generator.
        /// CEP:EVIDENCE: property/math_property_test.rs::groebner_verdicts_replay_through_certificates.
        /// CEP:SECURITY: none.
        cofactors: Vec<Polynomial>,
        /// CEP:WHAT: The Groebner basis the decision ran against.
        /// CEP:WHY: The NotMember arm's evidence needs it, so both arms deliver it for uniform caller handling.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: the basis invariant.
        /// CEP:COST: the basis.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_solve_is_deterministic.
        /// CEP:SECURITY: none.
        basis: GroebnerBasis,
    },
    /// CEP:WHAT: The target lies outside the ideal: its normal form modulo the verified basis is nonzero (non-membership is a theorem of the basis, Theorem 8.2).
    /// CEP:WHY: The canonical counter-witness: the checker replays the basis's three-part verification and the target's reduction and accepts exactly the honest claims.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: normal_form is nonzero.
    /// CEP:COST: the normal form plus the basis.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_refutes_nonmembership.
    /// CEP:SECURITY: none.
    NotMember {
        /// CEP:WHAT: The nonzero normal form of the target modulo the basis.
        /// CEP:WHY: The canonical non-membership witness.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: nonzero.
        /// CEP:COST: one polynomial.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_refutes_nonmembership.
        /// CEP:SECURITY: none.
        normal_form: Polynomial,
        /// CEP:WHAT: The Groebner basis the decision ran against.
        /// CEP:WHY: The checker replays the basis verification from it.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: the basis invariant.
        /// CEP:COST: the basis.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_certificate_replay_paths.
        /// CEP:SECURITY: none.
        basis: GroebnerBasis,
    },
}

// CEP:WHAT: Whether monomial d divides monomial m (every exponent slot of d at most m's).
// CEP:WHY: The divisibility test drives both the reduction scan and the S-polynomial's lcm split.
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: both monomials carry the row invariant (equal lengths).
// CEP:COST: one row scan (short-circuiting).
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_decides_ideal_membership.
// CEP:SECURITY: none.
pub(crate) fn monomial_divides(d: &Monomial, m: &Monomial) -> bool {
    debug_assert_eq!(d.degrees().len(), m.degrees().len());
    d.degrees()
        .iter()
        .zip(m.degrees().iter())
        .all(|(a, b)| a <= b)
}

// CEP:WHAT: The least common multiple monomial (slotwise exponent maximum).
// CEP:WHY: The S-polynomial's cancellation scalars are the lcm's quotients by the two leading monomials.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::PolyDegreeExceeded when the lcm's total degree escapes kMaxPolynomialDegree (the fragment bound: such S-polynomials are outside the bounded fragment, the loud honest stop).
// CEP:ASSUMES: both monomials carry the row invariant.
// CEP:COST: one row scan plus one validation.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_pair_loop_adds_basis_elements.
// CEP:SECURITY: the degree bound is the blowup guard.
pub(crate) fn monomial_lcm(a: &Monomial, b: &Monomial) -> Result<Monomial, MathError> {
    let mut degrees = Vec::with_capacity(a.degrees().len());
    for (x, y) in a.degrees().iter().zip(b.degrees().iter()) {
        degrees.push(*x.max(y));
    }
    Monomial::new(a.var_count(), &degrees)
}

// CEP:WHAT: The monomial quotient a / b (slotwise exponent difference; the caller guarantees divisibility).
// CEP:WHY: The reduction quotient and the S-polynomial's split scalars.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::PolyShapeUnsupported when divisibility fails (the caller's contract; the loud guard against an impossible internal state).
// CEP:ASSUMES: b divides a slotwise.
// CEP:COST: one row scan.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_decides_ideal_membership.
// CEP:SECURITY: none.
pub(crate) fn monomial_divide(a: &Monomial, b: &Monomial) -> Result<Monomial, MathError> {
    let mut degrees = Vec::with_capacity(a.degrees().len());
    for (x, y) in a.degrees().iter().zip(b.degrees().iter()) {
        if y > x {
            return Err(MathError::PolyShapeUnsupported);
        }
        degrees.push(x - y);
    }
    Monomial::new(a.var_count(), &degrees)
}

// CEP:WHAT: Builds the single-term polynomial for one (monomial, coefficient) pair.
// CEP:WHY: The reduction quotient enters the cofactor accumulation as a polynomial.
// CEP:STATUS: complete
// CEP:FAILURE: the from_terms bound family (the monomial validation).
// CEP:ASSUMES: none.
// CEP:COST: constant.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_decides_ideal_membership.
// CEP:SECURITY: none.
pub(crate) fn single_term(
    vars: u32,
    monomial: &Monomial,
    coeff: &Rational,
) -> Result<Polynomial, MathError> {
    Polynomial::from_terms(
        vars,
        vec![Term {
            monomial: monomial.clone(),
            coeff: *coeff,
        }],
    )
}

// CEP:WHAT: Scales one polynomial by a monomial and a rational (every term's monomial multiplied, every coefficient multiplied), re-canonicalized.
// CEP:WHY: The reduction's subtracted product q * g and the S-polynomial's two scaled summands.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::PolyDegreeExceeded when a product monomial escapes the degree bound; PolyTermCapacity past the term bound; RationalOverflow per coefficient product; PolyShapeUnsupported on a variable-space mismatch.
// CEP:ASSUMES: none.
// CEP:COST: O(T) monomial products plus the canonical sort.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_pair_loop_adds_basis_elements.
// CEP:SECURITY: the degree and term bounds are the blowup guards.
pub(crate) fn scale_by_monomial(
    vars: u32,
    poly: &Polynomial,
    t: &Monomial,
    c: &Rational,
) -> Result<Polynomial, MathError> {
    if poly.var_count() != vars {
        return Err(MathError::PolyShapeUnsupported);
    }
    let mut terms = Vec::with_capacity(poly.terms().len());
    for term in poly.terms() {
        let monomial = term.monomial.mul(t)?;
        let coeff = term.coeff.mul(c)?;
        if !coeff.is_zero() {
            terms.push(Term { monomial, coeff });
        }
    }
    Polynomial::from_terms(vars, terms)
}

// CEP:WHAT: The leading term of a canonical polynomial (its last term: the graded-lex maximum).
// CEP:WHY: The normalizer's ascending canonical sort makes the vector's last term the leading term, so the monomial order is the delivered one - no second order exists to drift.
// CEP:STATUS: complete
// CEP:FAILURE: none.
// CEP:ASSUMES: the canonical invariant (ascending sort).
// CEP:COST: a reference.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_pair_loop_adds_basis_elements.
// CEP:SECURITY: none.
pub(crate) fn leading(poly: &Polynomial) -> Option<&Term> {
    poly.terms().last()
}

// CEP:WHAT: The deterministic multivariate reduction of one polynomial modulo a fixed basis, with cofactor tracking: returns the normal form and, per basis element, the accumulated quotient polynomial h_j with normal_form == poly - sum_j h_j * basis_j.
// CEP:WHY: The engine's and the checker's shared primitive: every reduction (phase A, the pair loop, the target decision, the criterion replay) runs through it, deterministically - the first basis element (in delivery order) whose leading monomial divides the current leading term reduces, the leading monomial strictly descends (the subtracted product cancels it and adds only smaller monomials), so the loop terminates in a well-founded order and the step budget bounds it loudly past kMaxGroebnerReductionSteps.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::GroebnerReductionBudget past the step budget; PolyShapeUnsupported on a variable-space mismatch between the polynomial and the basis; the polynomial bound family per step; PolyShapeUnsupported from an impossible monomial division (the internal-state guard).
// CEP:ASSUMES: every basis element is nonzero and shares the polynomial's variable space.
// CEP:COST: O(steps x B) leading-monomial divisibility tests plus one scaled subtraction per step.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_decides_ideal_membership; security/phase6_bounds_test.rs::groebner_reduction_budget_loud.
// CEP:SECURITY: the step budget is the denial-of-service guard on adversarial reduction chains.
pub(crate) fn reduce(
    poly: &Polynomial,
    basis: &[Polynomial],
    step_budget: u32,
) -> Result<(Polynomial, Vec<Polynomial>), MathError> {
    let vars = poly.var_count();
    let mut f = poly.clone();
    let zero = Polynomial::zero(vars)?;
    let mut h = vec![zero.clone(); basis.len()];
    let mut steps = 0u32;
    while let Some(lt) = leading(&f).cloned() {
        // CEP:WHAT: The current leading term (the canonical vector's last term).
        // CEP:WHY: The reduction target; an empty polynomial is fully reduced (the loop's primary exit).
        // CEP:WHAT: The first-divisor scan in basis delivery order.
        // CEP:WHY: The fixed scan order is what makes the normal form a deterministic function of (polynomial, basis) - the replay's foundation.
        let mut divisor: Option<usize> = None;
        for (j, g) in basis.iter().enumerate() {
            let Some(glt) = leading(g) else {
                return Err(MathError::PolyShapeUnsupported);
            };
            if monomial_divides(&glt.monomial, &lt.monomial) {
                divisor = Some(j);
                break;
            }
        }
        let Some(j) = divisor else {
            break;
        };
        if steps >= step_budget {
            return Err(MathError::GroebnerReductionBudget);
        }
        steps += 1;
        let g = &basis[j];
        let glt = leading(g).expect("basis element is nonzero").clone();
        let q_monomial = monomial_divide(&lt.monomial, &glt.monomial)?;
        let q_coeff = lt.coeff.div(&glt.coeff)?;
        // CEP:WHAT: The step's subtraction: f := f - q * g, and the cofactor h_j := h_j + q.
        // CEP:WHY: The leading pair cancels exactly (q's monomial times g's leading coefficient equals the leading term), so the leading monomial strictly descends; the cofactor accumulates the combination for the certificate.
        let scaled = scale_by_monomial(vars, g, &q_monomial, &q_coeff)?;
        f = f.sub(&scaled)?;
        let q = single_term(vars, &q_monomial, &q_coeff)?;
        h[j] = h[j].add(&q)?;
    }
    Ok((f, h))
}

// CEP:WHAT: Expands one cofactor vector against the original generators (sum_i cofactors[i] * generators[i]) through the delivered polynomial multiplication and addition.
// CEP:WHY: The expansion is both the engine's self-check and the checker's replay primitive - the membership proof is an identity over delivered, independently evidenced arithmetic (Spec 22 section 3).
// CEP:STATUS: complete
// CEP:FAILURE: the polynomial bound family (PolyDegreeExceeded, PolyTermCapacity, RationalOverflow, PolyShapeUnsupported).
// CEP:ASSUMES: cofactors.len() == generators.len() (the callers enforce it).
// CEP:COST: one product and one addition per generator.
// CEP:EVIDENCE: property/math_property_test.rs::groebner_verdicts_replay_through_certificates.
// CEP:SECURITY: the bounds apply to untrusted cofactor vectors.
pub(crate) fn expand_combination(
    vars: u32,
    cofactors: &[Polynomial],
    generators: &[Polynomial],
) -> Result<Polynomial, MathError> {
    let mut acc = Polynomial::zero(vars)?;
    for (h, f) in cofactors.iter().zip(generators.iter()) {
        acc = acc.add(&h.mul(f)?)?;
    }
    Ok(acc)
}

// CEP:WHAT: Converts basis-relative cofactors into original-generator cofactors: result[i] = sum_j h_j * generator_cofactors[j][i].
// CEP:WHY: Reductions accumulate quotients against the basis; the membership certificate is stated over the original generators, so the conversion runs once per witness (bounded by the basis size times the generator count).
// CEP:STATUS: complete
// CEP:FAILURE: the polynomial bound family.
// CEP:ASSUMES: generator_cofactors[j].len() == the output length (the callers enforce it).
// CEP:COST: one product and one addition per (basis element, generator) pair.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_decides_ideal_membership.
// CEP:SECURITY: none.
pub(crate) fn convert_cofactors(
    vars: u32,
    h: &[Polynomial],
    basis_gen_cofactors: &[Vec<Polynomial>],
) -> Result<Vec<Polynomial>, MathError> {
    let out_len = basis_gen_cofactors.first().map(|c| c.len()).unwrap_or(0);
    let mut out = vec![Polynomial::zero(vars)?; out_len];
    for (hj, cj) in h.iter().zip(basis_gen_cofactors.iter()) {
        for (i, cji) in cj.iter().enumerate() {
            let product = hj.mul(cji)?;
            out[i] = out[i].add(&product)?;
        }
    }
    Ok(out)
}

// CEP:WHAT: The S-polynomial of two nonzero basis elements with its split scalars: s = a * f - b * g where a = lcm(lm f, lm g) / lm f and b = lcm / lm g.
// CEP:WHY: Buchberger's loop's input; the leading terms cancel by construction, and the scalars carry into the new element's containment cofactors (a * C_f - b * C_g).
// CEP:STATUS: complete
// CEP:FAILURE: PolyDegreeExceeded when the lcm escapes the degree bound; the polynomial bound family through the scaled subtraction; PolyShapeUnsupported on a variable-space mismatch.
// CEP:ASSUMES: f and g are nonzero and share the variable space.
// CEP:COST: two monomial quotients plus two scaled polynomials and one subtraction.
// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_pair_loop_adds_basis_elements.
// CEP:SECURITY: the bounds apply.
pub(crate) fn s_polynomial(
    f: &Polynomial,
    g: &Polynomial,
) -> Result<(Polynomial, Monomial, Monomial), MathError> {
    let Some(lt_f) = leading(f) else {
        return Err(MathError::PolyShapeUnsupported);
    };
    let Some(lt_g) = leading(g) else {
        return Err(MathError::PolyShapeUnsupported);
    };
    let l = monomial_lcm(&lt_f.monomial, &lt_g.monomial)?;
    let a = monomial_divide(&l, &lt_f.monomial)?;
    let b = monomial_divide(&l, &lt_g.monomial)?;
    let one = Rational::one();
    let left = scale_by_monomial(f.var_count(), f, &a, &one)?;
    let right = scale_by_monomial(f.var_count(), g, &b, &one)?;
    Ok((left.sub(&right)?, a, b))
}

/// CEP:WHAT: Phase A of both Groebner drivers: inter-reduces the input generators in input order, each addition carrying its containment cofactor vector (self-checked by expansion) - shared by the Buchberger engine and the F4 engine.
/// CEP:WHY: Every generator is either witnessed into the span so far (dropped, its cofactor vector implied by the basis's own witnesses) or added in reduced form; zero generators are the zero polynomial's members and add nothing; one extraction keeps the two drivers' opening spans identical (the F4 verdict-agreement oracle's foundation).
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::GroebnerBasisCapacity past the basis cap; GroebnerReductionBudget per inter-reduction; the polynomial bound family; WitnessInvalid on a failed cofactor self-check.
/// CEP:ASSUMES: the generators share one variable space equal to vars.
/// CEP:COST: one inter-reduction per nonzero generator plus one expansion self-check per addition.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{groebner_decides_ideal_membership, groebner_zero_generators_edge}; property/math_property_test.rs::f4_verdicts_agree_with_buchberger_engine.
/// CEP:SECURITY: the basis cap is the growth guard.
pub(crate) fn phase_a_basis(
    vars: u32,
    generators: &[Polynomial],
    basis_cap: u32,
    reduction_budget: u32,
) -> Result<(Vec<Polynomial>, Vec<Vec<Polynomial>>), MathError> {
    let mut elements: Vec<Polynomial> = Vec::new();
    let mut gen_cofactors: Vec<Vec<Polynomial>> = Vec::new();
    for (t, f) in generators.iter().enumerate() {
        if f.is_zero() {
            continue;
        }
        let (r, h) = reduce(f, &elements, reduction_budget)?;
        if r.is_zero() {
            continue;
        }
        if elements.len() as u32 >= basis_cap {
            return Err(MathError::GroebnerBasisCapacity);
        }
        // CEP:WHAT: The containment cofactors of the new element r: e_t - sum_j h_j * C_j (r = f_t - sum h_j b_j, and each b_j expands through its own cofactors).
        // CEP:WHY: The witness makes basis containment replayable; the sign is the subtraction's.
        let converted = convert_cofactors(vars, &h, &gen_cofactors)?;
        let mut cofactors = vec![Polynomial::zero(vars)?; generators.len()];
        cofactors[t] = single_term(vars, &Monomial::constant(vars)?, &Rational::one())?;
        for (i, c) in converted.iter().enumerate() {
            cofactors[i] = cofactors[i].sub(c)?;
        }
        // CEP:WHAT: The containment self-check: the expansion must reproduce the element exactly.
        // CEP:WHY: The witness discipline (Spec 22 invariant 4): a bookkeeping defect is the loud WitnessInvalid, never a returned lie.
        let expanded = expand_combination(vars, &cofactors, generators)?;
        if expanded != r {
            return Err(MathError::WitnessInvalid);
        }
        elements.push(r);
        gen_cofactors.push(cofactors);
    }
    Ok((elements, gen_cofactors))
}

/// CEP:WHAT: The S-pair criterion self-check: every S-polynomial of the delivered basis reduces to zero modulo the full basis, recomputed in-engine before any outcome leaves.
/// CEP:WHY: The engine-side guarantee of Theorem 8.2's hypothesis: no basis leaves either driver without its Groebner property verified by the same computation the checker's part-3 replay recomputes - a breach is the loud GroebnerCriterionBreach, never a delivered non-membership claim resting on an unverified basis.
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::GroebnerCriterionBreach when any S-pair fails to reduce to zero (the internal-invariant breach); GroebnerReductionBudget per pair reduction; the polynomial bound family.
/// CEP:ASSUMES: the elements share one variable space and are pairwise distinct nonzero polynomials.
/// CEP:COST: one S-polynomial and one reduction per basis pair (quadratic in the basis size, bounded by the named budgets).
/// CEP:EVIDENCE: unit/cold/math_test.rs::{groebner_refutes_nonmembership, f4_decides_membership_exactly}; property/math_property_test.rs::{groebner_verdicts_replay_through_certificates, f4_verdicts_agree_with_buchberger_engine}.
/// CEP:SECURITY: the reduction budget bounds the check loudly.
pub(crate) fn verify_basis_criterion(vars: u32, elements: &[Polynomial]) -> Result<(), MathError> {
    let _ = vars;
    for i in 0..elements.len() {
        for j in (i + 1)..elements.len() {
            let (s, _, _) = s_polynomial(&elements[i], &elements[j])?;
            let (r, _) = reduce(&s, elements, kMaxGroebnerReductionSteps)?;
            if !r.is_zero() {
                return Err(MathError::GroebnerCriterionBreach);
            }
        }
    }
    Ok(())
}

// CEP:WHAT: The Buchberger driver: phase A inter-reduces the input generators in input order (each addition carries its containment cofactors, self-checked by expansion), then the FIFO pair loop processes every pair exactly once, adding each surviving S-polynomial reduction with its cofactors until every pair reduces to zero; the delivered basis passes the S-pair criterion self-check before it leaves.
// CEP:WHY: The classical algorithm over the delivered canonical form: the final basis spans the presented ideal (every dropped generator and every pair reduction was witnessed into it), and the criterion self-check verifies the Groebner property in-engine (Theorem 8.2) - the budgets bound the loop loudly (kMaxGroebnerPairs, kMaxGroebnerBasisSize) per run.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::GroebnerPairBudget past the pair budget; GroebnerBasisCapacity past the basis cap; GroebnerReductionBudget per reduction; GroebnerCriterionBreach on a failed criterion self-check; the polynomial bound family; WitnessInvalid on a failed cofactor self-check (the loud internal-invariant breach).
// CEP:ASSUMES: the generators share one variable space equal to vars (the caller validates; a mismatch surfaces as PolyShapeUnsupported).
// CEP:COST: phase A's inter-reductions plus at most pair_budget S-polynomial reductions plus one expansion self-check per addition plus the criterion self-check over the final pairs.
// CEP:EVIDENCE: unit/cold/math_test.rs::{groebner_pair_loop_adds_basis_elements, groebner_zero_generators_edge}; security/phase6_bounds_test.rs::{groebner_pair_budget_loud, groebner_basis_capacity_loud}.
// CEP:SECURITY: the pair and basis budgets are the denial-of-service guards on adversarial generator systems.
fn build_basis(
    vars: u32,
    generators: &[Polynomial],
    pair_budget: u32,
    basis_cap: u32,
    reduction_budget: u32,
) -> Result<GroebnerBasis, MathError> {
    let (mut elements, mut gen_cofactors) =
        phase_a_basis(vars, generators, basis_cap, reduction_budget)?;

    // CEP:WHAT: The FIFO pair queue: every pair of the current basis, then every pair each addition creates.
    // CEP:WHY: Each pair of the final basis is enqueued exactly once (when its larger index was added), so the loop's exit means every pair was processed; the criterion self-check then verifies the Groebner property in-engine.
    let mut queue: std::collections::VecDeque<(usize, usize)> = std::collections::VecDeque::new();
    for i in 0..elements.len() {
        for j in (i + 1)..elements.len() {
            queue.push_back((i, j));
        }
    }
    let mut pairs_done = 0u32;
    while let Some((i, j)) = queue.pop_front() {
        if pairs_done >= pair_budget {
            return Err(MathError::GroebnerPairBudget);
        }
        pairs_done += 1;
        let (s, a, b) = s_polynomial(&elements[i], &elements[j])?;
        let (r, h) = reduce(&s, &elements, reduction_budget)?;
        if r.is_zero() {
            continue;
        }
        if elements.len() as u32 >= basis_cap {
            return Err(MathError::GroebnerBasisCapacity);
        }
        // CEP:WHAT: The new element's containment cofactors: a * C_i - b * C_j - sum_k h_k * C_k, per original generator.
        // CEP:WHY: The S-polynomial is the witnessed combination a * b_i - b * b_j, the reduction subtracted h_k * b_k, and every basis element expands through its cofactors; the vector arithmetic runs per generator.
        let converted = convert_cofactors(vars, &h, &gen_cofactors)?;
        let mut cofactors: Vec<Polynomial> = Vec::with_capacity(generators.len());
        for idx in 0..generators.len() {
            let a_scaled = scale_by_monomial(vars, &gen_cofactors[i][idx], &a, &Rational::one())?;
            let b_scaled = scale_by_monomial(vars, &gen_cofactors[j][idx], &b, &Rational::one())?;
            cofactors.push(a_scaled.sub(&b_scaled)?.sub(&converted[idx])?);
        }
        let expanded = expand_combination(vars, &cofactors, generators)?;
        if expanded != r {
            return Err(MathError::WitnessInvalid);
        }
        elements.push(r);
        gen_cofactors.push(cofactors);
        let new_index = elements.len() - 1;
        for k in 0..new_index {
            queue.push_back((k, new_index));
        }
    }
    verify_basis_criterion(vars, &elements)?;
    Ok(GroebnerBasis {
        elements,
        generator_cofactors: gen_cofactors,
    })
}

/// CEP:WHAT: The ideal-membership decision: builds the Groebner basis of the presented generators (Buchberger, the named budgets), reduces the target modulo it, and returns the Member arm with self-checked cofactors or the NotMember arm with the nonzero normal form.
/// CEP:WHY: The engine entry the tactic layer's non-linear path calls: the decision is complete on the bounded fragment (Theorem 8.2), and both outcomes carry their replayable certificate - the caller hands them to the verify functions, or trusts the engine's self-checks (every certificate was already replayed inside the engine before the outcome left).
/// CEP:STATUS: complete
/// CEP:FAILURE: the build_basis failure family (the budgets, the polynomial bounds, WitnessInvalid); PolyShapeUnsupported on variable-space mismatches among the generators and the target.
/// CEP:ASSUMES: every polynomial shares the variable space vars.
/// CEP:COST: the basis build plus one target reduction plus one expansion self-check on the Member arm; measured as bench CEP-BENCH-0015's math_groebner_solve.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{groebner_decides_ideal_membership, groebner_refutes_nonmembership, groebner_solve_is_deterministic}.
/// CEP:SECURITY: the named budgets bound the run loudly.
pub fn solve(
    vars: u32,
    generators: &[Polynomial],
    target: &Polynomial,
) -> Result<GroebnerOutcome, MathError> {
    solve_with_budgets(
        vars,
        generators,
        target,
        kMaxGroebnerPairs,
        kMaxGroebnerBasisSize,
        kMaxGroebnerReductionSteps,
    )
}

/// CEP:WHAT: The injectable-for-tests decision entry: identical to solve with all three budgets supplied by the caller.
/// CEP:WHY: The budget pins prove the named limits are enforced on the production path (design 20.2): a tiny injected budget stops the run with the exact named error instead of succeeding around it.
/// CEP:STATUS: complete
/// CEP:FAILURE: solve's failure family with the caller's budgets.
/// CEP:ASSUMES: the same variable-space agreement as solve.
/// CEP:COST: solve's cost scaled by the injected budgets.
/// CEP:EVIDENCE: security/phase6_bounds_test.rs::{groebner_pair_budget_loud, groebner_basis_capacity_loud, groebner_reduction_budget_loud}.
/// CEP:SECURITY: the injected budgets are the test surface of the production guards.
pub fn solve_with_budgets(
    vars: u32,
    generators: &[Polynomial],
    target: &Polynomial,
    pair_budget: u32,
    basis_cap: u32,
    reduction_budget: u32,
) -> Result<GroebnerOutcome, MathError> {
    // CEP:WHAT: The variable-space agreement check across the generators and the target.
    // CEP:WHY: One ideal lives in one polynomial ring; a mismatch is the loud fragment rejection, never a silent coercion.
    for f in generators {
        if f.var_count() != vars {
            return Err(MathError::PolyShapeUnsupported);
        }
    }
    if target.var_count() != vars {
        return Err(MathError::PolyShapeUnsupported);
    }
    let basis = build_basis(vars, generators, pair_budget, basis_cap, reduction_budget)?;
    let (r, h) = reduce(target, &basis.elements, reduction_budget)?;
    if r.is_zero() {
        // CEP:WHAT: The Member arm: the cofactor conversion and the expansion self-check.
        // CEP:WHY: The certificate is stated over the original generators; the self-check (the identity recomputed through the delivered arithmetic) is what keeps a bookkeeping defect from leaving as a witness.
        let mut cofactors = convert_cofactors(vars, &h, &basis.generator_cofactors)?;
        if basis.generator_cofactors.is_empty() {
            cofactors = vec![Polynomial::zero(vars)?; generators.len()];
        }
        let expanded = expand_combination(vars, &cofactors, generators)?;
        if expanded != *target {
            return Err(MathError::WitnessInvalid);
        }
        Ok(GroebnerOutcome::Member { cofactors, basis })
    } else {
        Ok(GroebnerOutcome::NotMember {
            normal_form: r,
            basis,
        })
    }
}

/// CEP:WHAT: The membership-certificate checker: recomputes the expansion sum_i cofactors[i] * generators[i] from the certificate alone and accepts exactly when it equals the target.
/// CEP:WHY: Spec 19's replay discipline on the Groebner Member arm: the expansion runs on the delivered, independently evidenced polynomial arithmetic, so acceptance means the identity holds - the claim IS a membership proof (Theorem 8.3).
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::CertificateShape when the cofactor count does not match the generator count; the polynomial bound family through the expansion; Ok(false) on a mismatch (the rejection).
/// CEP:ASSUMES: every polynomial shares the variable space vars (a mismatch surfaces as PolyShapeUnsupported).
/// CEP:COST: one product and one addition per generator.
/// CEP:EVIDENCE: unit/cold/math_test.rs::groebner_certificate_replay_paths.
/// CEP:SECURITY: the checker is the trust boundary of the membership claims (design 28.6).
pub fn verify_membership(
    vars: u32,
    generators: &[Polynomial],
    target: &Polynomial,
    cofactors: &[Polynomial],
) -> Result<bool, MathError> {
    if cofactors.len() != generators.len() {
        return Err(MathError::CertificateShape);
    }
    let expanded = expand_combination(vars, cofactors, generators)?;
    Ok(expanded == *target)
}

/// CEP:WHAT: The non-membership-certificate checker: replays the basis's three-part verification (every basis element's cofactor expansion reproduces it; every generator reduces to zero modulo the basis; every S-pair of the basis reduces to zero - Buchberger's criterion), then the target's reduction, and accepts exactly when the replayed normal form equals the claimed one and is nonzero.
/// CEP:WHY: The NotMember arm's trust boundary: the three-part replay proves the basis is a Groebner basis of the presented ideal from the certificate alone (no trust in the search walk), and the deterministic reduction replay pins the claimed normal form - so a nonzero claim is a non-membership theorem (Theorems 8.2 and 8.3).
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::CertificateShape on a basis whose cofactor-vector lengths do not match (outer or inner); GroebnerReductionBudget and the polynomial bound family through the replays; Ok(false) on any replayed mismatch (the rejection).
/// CEP:ASSUMES: every polynomial shares the variable space vars.
/// CEP:COST: basis-size expansions, one reduction per generator, one reduction per basis pair, one target reduction.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{groebner_refutes_nonmembership, groebner_certificate_replay_paths}.
/// CEP:SECURITY: the checker is the trust boundary of the non-membership claims (design 28.6).
pub fn verify_nonmembership(
    vars: u32,
    generators: &[Polynomial],
    target: &Polynomial,
    claimed: &Polynomial,
    basis: &GroebnerBasis,
) -> Result<bool, MathError> {
    // CEP:WHAT: The certificate's shape: one cofactor vector per element, one entry per generator.
    // CEP:WHY: A malformed certificate is the loud shape rejection (the Farkas checker's discipline), never a silent pass.
    if basis.generator_cofactors.len() != basis.elements.len() {
        return Err(MathError::CertificateShape);
    }
    for cofactors in &basis.generator_cofactors {
        if cofactors.len() != generators.len() {
            return Err(MathError::CertificateShape);
        }
    }
    // CEP:WHAT: Part 1 - basis containment: every element's cofactor expansion reproduces it.
    // CEP:WHY: The ideal side of the equality <generators> == <basis>; a defective witness is a rejection.
    for (b, cofactors) in basis.elements.iter().zip(basis.generator_cofactors.iter()) {
        let expanded = expand_combination(vars, cofactors, generators)?;
        if expanded != *b {
            return Ok(false);
        }
    }
    // CEP:WHAT: Part 2 - generator containment: every generator reduces to zero modulo the basis.
    // CEP:WHY: The other side of the equality; the deterministic reduction replay is the containment proof.
    for f in generators {
        let (r, _) = reduce(f, &basis.elements, kMaxGroebnerReductionSteps)?;
        if !r.is_zero() {
            return Ok(false);
        }
    }
    // CEP:WHAT: Part 3 - Buchberger's criterion: every S-pair of the basis reduces to zero modulo the basis.
    // CEP:WHY: The criterion is what makes the basis a Groebner basis (Theorem 8.2's hypothesis); the checker recomputes every pair so the claim never rests on the engine's bookkeeping.
    for i in 0..basis.elements.len() {
        for j in (i + 1)..basis.elements.len() {
            let (s, _, _) = s_polynomial(&basis.elements[i], &basis.elements[j])?;
            let (r, _) = reduce(&s, &basis.elements, kMaxGroebnerReductionSteps)?;
            if !r.is_zero() {
                return Ok(false);
            }
        }
    }
    // CEP:WHAT: Part 4 - the target's reduction replay and the nonzero claim.
    // CEP:WHY: The deterministic reduction recomputes the normal form; equality with the claim plus nonzeroness is the non-membership theorem's conclusion.
    let (r, _) = reduce(target, &basis.elements, kMaxGroebnerReductionSteps)?;
    if r != *claimed {
        return Ok(false);
    }
    Ok(!claimed.is_zero())
}

/// CEP:WHAT: The public reduction replay: the deterministic normal form of one polynomial modulo a delivered basis's elements (the first-divisor scan in delivery order, the named reduction budget per run).
/// CEP:WHY: The reduction primitive behind Theorem 8.1 made available to the cross-engine evidence (two engines' bases of the same ideal reduce one another's elements to zero) and to future consumers of the delivered bases; the same primitive the checkers' replays run, so the replay's determinism contract applies unchanged.
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::GroebnerReductionBudget past kMaxGroebnerReductionSteps; PolyShapeUnsupported on a variable-space mismatch between the polynomial and any basis element; the polynomial bound family per step.
/// CEP:ASSUMES: every basis element is nonzero and shares the polynomial's variable space.
/// CEP:COST: O(steps x B) leading-monomial divisibility tests plus one scaled subtraction per step.
/// CEP:EVIDENCE: unit/cold/math_test.rs::f4_basis_matches_buchberger_ideal.
/// CEP:SECURITY: the step budget is the denial-of-service guard.
pub fn reduce_against(poly: &Polynomial, basis: &GroebnerBasis) -> Result<Polynomial, MathError> {
    let (r, _) = reduce(poly, &basis.elements, kMaxGroebnerReductionSteps)?;
    Ok(r)
}
