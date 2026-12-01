// CEP:FILE: cold/math/cooper.rs
// CEP:WHAT: The Cooper quantifier-elimination engine of the cold crate (design 28.6, ticket CEP-1073 narrowed three times, Spec 22 section 9): small-model elimination for the quantified dense-real fragment - a conjunction of strict/non-strict linear atoms over exact rationals with a caller-marked existential mask - deciding the quantified system and projecting it to the disjunctive normal form over the remaining variables through the Ferrante-Rackoff-complete candidate set (every upper bound shifted down by one, every lower bound shifted up by one, every lower-upper midpoint, and zero), each candidate's substituted system decided and certified by the delivered simplex core (cold/math/simplex.rs), the surviving candidates widening the disjunctive form, and the Feasible outcome carrying a full self-checked witness back-substituted through the elimination chains.
// CEP:WHY: Design 28.6 requires the quantifier-elimination layer to decide existentially quantified linear systems with the same checkable-certificate discipline as the rest of the stack: the small-model theorem (Theorem 9.1) makes the finite candidate set complete, so every infeasible candidate's Farkas certificate is a sound refutation leaf and the surviving projections are the quantifier-free equivalent of the input (Theorem 9.2), the witness replays through the original system before the outcome leaves (a mismatch is the loud WitnessInvalid), and the measured counters (eliminations, candidates, feasible candidates, substitutions, final disjuncts) are the run's record. The integer dark-and-pale-shadow machinery belongs to the ticketed Omega test (CEP-1073, narrowed three times); the delivered engine is the dense-real fragment.
// CEP:CLASS: CEP-1
// CEP:STATUS: complete (dense-real Cooper QE; the Omega test stays ticketed under CEP-1073)
// CEP:FAILURE: MathError::CooperCoefficientBound when a normalized atom's coefficients escape kMaxCooperCoefficients; CooperCandidateCapacity past kMaxCooperCandidates per (disjunct, variable) round; CooperDisjunctCapacity past kMaxCooperDisjuncts across the elimination; PolyShapeUnsupported on a mask length mismatch; RationalOverflow, SimplexPivotBudget and the polynomial bound family through the simplex core; CertificateInvalid if the simplex core's own certificate failed self-verification; WitnessInvalid on a failed witness self-check; no panic path exists on bounded input.
// CEP:ASSUMES: the system's variable count equals the mask length; the atoms satisfy the LinearSystem validation contract; the eliminated variables' coefficient columns are the partition keys.
// CEP:COST: one elimination round per quantified variable, each round enumerating at most kMaxCooperCandidates candidate substitutions per disjunct with one simplex decision per candidate; measured as bench CEP-BENCH-0015's math_cooper_solve.
// CEP:EVIDENCE: unit/cold/math_test.rs::{cooper_decides_feasible_with_projections, cooper_refutes_with_certificates, cooper_eliminates_two_variables, cooper_needs_the_midpoint_candidate, cooper_free_fragment_passthrough, cooper_solve_is_deterministic}; property/math_property_test.rs::cooper_verdicts_agree_with_simplex_core; security/phase6_bounds_test.rs::{cooper_coefficient_bound_loud, cooper_candidate_capacity_loud, cooper_disjunct_capacity_loud}.
// CEP:SECURITY: every loop is bounded by the named limits (kMaxCooperCoefficients, kMaxCooperCandidates, kMaxCooperDisjuncts and the simplex family); the candidate and disjunct explosions are loud honest failures, never unbounded work.
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; the candidate enumeration order (upper shifts in atom order, lower shifts in atom order, the midpoints in lower-by-upper atom order, zero last), the substitution arithmetic, and the simplex core's fixed pivot rules are total orders over exact values, so a solve replays identically (CEP&CC 38.10).

use mapt_config::limits::{kMaxCooperCandidates, kMaxCooperCoefficients, kMaxCooperDisjuncts};

use super::farkas::FarkasCertificate;
use super::fourier_motzkin::{LinearAtom, LinearSystem};
use super::rational::Rational;
use super::simplex::{self, SimplexOutcome};
use super::MathError;

/// CEP:WHAT: The measured record of one Cooper run: the elimination rounds, the enumerated candidates, the feasible candidates that widened the disjunctive form, the atom substitutions performed, and the final disjunct count.
/// CEP:WHY: The measurement discipline (CEP&CC Law 4): the elimination's work is counted, not asserted - the stats travel with every outcome so the quantifier-elimination cost is visible per run and pinnable in the unit evidence.
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the representation; the counters stay far below the u64 bounds the caps enforce.
/// CEP:ASSUMES: the counters accumulate over at most the quantified variable count rounds of at most kMaxCooperCandidates x kMaxCooperDisjuncts decisions.
/// CEP:COST: a handful of integer accumulators.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{cooper_decides_feasible_with_projections, cooper_solve_is_deterministic}.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CooperStats {
    /// CEP:WHAT: The number of elimination rounds (the quantified variables actually eliminated).
    /// CEP:WHY: The rounds are the run's structure.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= the system's variable count.
    /// CEP:COST: one u32.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
    /// CEP:SECURITY: none.
    pub eliminations: u32,
    /// CEP:WHAT: The total witness candidates enumerated across all rounds and disjuncts.
    /// CEP:WHY: The measured enumeration work.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: accumulated over the run.
    /// CEP:COST: one u64.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
    /// CEP:SECURITY: none.
    pub candidates: u64,
    /// CEP:WHAT: The total candidates whose substituted system was feasible (the disjunct widenings).
    /// CEP:WHY: The measured branching factor.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= candidates.
    /// CEP:COST: one u64.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
    /// CEP:SECURITY: none.
    pub feasible_candidates: u64,
    /// CEP:WHAT: The total atom substitutions performed.
    /// CEP:WHY: The measured arithmetic work.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: accumulated over the run.
    /// CEP:COST: one u64.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
    /// CEP:SECURITY: none.
    pub substitutions: u64,
    /// CEP:WHAT: The final disjunct count (the projected formula's width).
    /// CEP:WHY: The measured DNF width the caps bound.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= kMaxCooperDisjuncts.
    /// CEP:COST: one u32.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_eliminates_two_variables.
    /// CEP:SECURITY: none.
    pub disjuncts_final: u32,
}

/// CEP:WHAT: The quantifier-elimination outcome for one system and mask: Feasible with the self-checked full witness and the projected disjunctive normal form, or Refuted with the per-candidate refutation leaves (each leaf's Farkas certificate self-verified by the simplex core against the leaf system).
/// CEP:WHY: The certificate-shaped QE deliverable (Theorem 9.2): the projections are the quantifier-free equivalent over the free variables, the witness replays through the original system, and every refutation leaf is independently replayable through farkas::verify.
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the representation.
/// CEP:ASSUMES: the witness satisfies the original system; every refutation leaf's certificate verifies.
/// CEP:COST: the witness, the projections or the refutation leaves, and the stats.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{cooper_decides_feasible_with_projections, cooper_refutes_with_certificates}.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CooperOutcome {
    /// CEP:WHAT: The quantified system is satisfiable: the witness assigns every variable (quantified ones back-substituted through the elimination chains, free ones from a surviving projection's simplex model) and the projections are the surviving disjuncts over the free variables.
    /// CEP:WHY: The witness plus the projected form is the full QE deliverable on the satisfiable side.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: the witness satisfies every original atom (self-checked before return).
    /// CEP:COST: the witness, the projections, the stats.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
    /// CEP:SECURITY: none.
    Feasible {
        /// CEP:WHAT: The full assignment of every variable satisfying the original system.
        /// CEP:WHY: The replayable satisfiability witness.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: the self-check (the witness replays through every original atom).
        /// CEP:COST: one rational per variable.
        /// CEP:EVIDENCE: property/math_property_test.rs::cooper_verdicts_agree_with_simplex_core.
        /// CEP:SECURITY: none.
        witness: Vec<Rational>,
        /// CEP:WHAT: The surviving disjuncts (quantifier-free systems over the free variables; the quantified columns are zero).
        /// CEP:WHY: The projected equivalent formula, one system per disjunct.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: every disjunct's quantified columns are zero (the substitution contract).
        /// CEP:COST: one system per disjunct.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
        /// CEP:SECURITY: none.
        projections: Vec<LinearSystem>,
        /// CEP:WHAT: The run's measurement stats.
        /// CEP:WHY: The measurement discipline.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: none.
        /// CEP:COST: the stats.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_solve_is_deterministic.
        /// CEP:SECURITY: none.
        stats: CooperStats,
    },
    /// CEP:WHAT: The quantified system is unsatisfiable: one refutation leaf per infeasible candidate of the final elimination, each carrying the substituted system and its Farkas certificate.
    /// CEP:WHY: The small-model theorem makes the leaves' conjunction of refutations a complete refutation (Theorem 9.1's contrapositive); each leaf is replayable through farkas::verify independently.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: every leaf's certificate verifies against its leaf system.
    /// CEP:COST: one leaf per infeasible candidate of the final round.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_refutes_with_certificates.
    /// CEP:SECURITY: none.
    Refuted {
        /// CEP:WHAT: The refutation leaves: the substituted system and its verified Farkas certificate, one pair per infeasible candidate of the last elimination.
        /// CEP:WHY: The replayable refutation evidence.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: farkas::verify accepts every pair.
        /// CEP:COST: the leaves.
        /// CEP:EVIDENCE: property/math_property_test.rs::cooper_verdicts_agree_with_simplex_core.
        /// CEP:SECURITY: none.
        refutations: Vec<(LinearSystem, FarkasCertificate)>,
        /// CEP:WHAT: The run's measurement stats.
        /// CEP:WHY: The measurement discipline.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: none.
        /// CEP:COST: the stats.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_refutes_with_certificates.
        /// CEP:SECURITY: none.
        stats: CooperStats,
    },
}

// CEP:WHAT: One elimination disjunct's working record: the current substituted atom set, the back-substitution chain (the candidate linear forms substituted so far, in elimination order), and the count of atoms carried.
// CEP:WHY: The DNF's working element: the chain is what turns a final projection's free-variable model into the full witness.
// CEP:STATUS: complete
// CEP:FAILURE: none in the representation.
// CEP:ASSUMES: every atom's row matches the shared variable count.
// CEP:COST: the atoms plus one form per elimination.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: the disjunct cap bounds the count.
struct Disjunct {
    atoms: Vec<LinearAtom>,
    chain: Vec<(Vec<Rational>, Rational)>,
}

// CEP:WHAT: A candidate's linear form: coefficients over the shared variable space (zero on every already-eliminated variable) plus the constant.
// CEP:WHY: The substitution target x := form; the zero-column contract keeps the substitution chain replayable.
// CEP:STATUS: complete
// CEP:FAILURE: none in the representation.
// CEP:ASSUMES: coeffs.len() == the variable count.
// CEP:COST: one dense row.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
struct LinearForm {
    coeffs: Vec<Rational>,
    constant: Rational,
}

// CEP:WHAT: Evaluates one linear form at an assignment.
// CEP:WHY: The witness back-substitution computes each eliminated variable's value from the chain forms.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per arithmetic step.
// CEP:ASSUMES: form.coeffs.len() == assignment.len().
// CEP:COST: one dot product.
// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
// CEP:SECURITY: none.
fn eval_form(form: &LinearForm, assignment: &[Rational]) -> Result<Rational, MathError> {
    let mut acc = form.constant;
    for (c, v) in form.coeffs.iter().zip(assignment.iter()) {
        acc = acc.add(&c.mul(v)?)?;
    }
    Ok(acc)
}

// CEP:WHAT: Substitutes x := form into one atom: the eliminated column folds into the form's columns and constant.
// CEP:WHY: The elimination's elementary operation; exact rational arithmetic keeps the substitution semantics exact (the atom's solution set transforms pointwise).
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per arithmetic step; CooperCoefficientBound when the substituted row's coefficients or constant escape the cap.
// CEP:ASSUMES: atom.coeffs.len() == form.coeffs.len(); the form's column on x is zero.
// CEP:COST: one row update.
// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
// CEP:SECURITY: the coefficient cap bounds the row growth.
fn substitute_atom(
    atom: &LinearAtom,
    x: usize,
    form: &LinearForm,
    coefficient_cap: u32,
) -> Result<LinearAtom, MathError> {
    let ax = &atom.coeffs[x];
    let mut coeffs = Vec::with_capacity(atom.coeffs.len());
    for (v, a) in atom.coeffs.iter().enumerate() {
        if v == x {
            coeffs.push(Rational::zero());
        } else {
            let scaled = form.coeffs[v].mul(ax)?;
            coeffs.push(scaled.add(a)?);
        }
    }
    let constant = form.constant.mul(ax)?.add(&atom.constant)?;
    check_row(&coeffs, &constant, coefficient_cap)?;
    Ok(LinearAtom {
        coeffs,
        constant,
        strict: atom.strict,
    })
}

// CEP:WHAT: The coefficient-cap check for one row: every coefficient's numerator and denominator magnitude bounded by the named cap.
// CEP:WHY: The normalization's anti-blowup guard: the cap is the named kMaxCooperCoefficients (or the test's injected value), and the escape is the loud CooperCoefficientBound; the rational component bound is enforced separately at every Rational construction.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::CooperCoefficientBound past the cap.
// CEP:ASSUMES: none.
// CEP:COST: one scan.
// CEP:EVIDENCE: security/phase6_bounds_test.rs::cooper_coefficient_bound_loud.
// CEP:SECURITY: the cap is the guard.
fn check_row(coeffs: &[Rational], constant: &Rational, cap: u32) -> Result<(), MathError> {
    let cap64 = u64::from(cap);
    let within = |r: &Rational| -> bool {
        (r.numerator().unsigned_abs() <= cap64) && (r.denominator() as u64) <= cap64
    };
    if !within(constant) || coeffs.iter().any(|c| !within(c)) {
        return Err(MathError::CooperCoefficientBound);
    }
    Ok(())
}

// CEP:WHAT: Normalizes one bound atom to a unit coefficient on the eliminated variable: divides the row by |coeffs[x]| and reads off the bound form (upper when the coefficient is positive, lower when negative).
// CEP:WHY: The partition's unit-coefficient contract: after division the bound's value is exactly -constant/coeffs[x] as a linear form, with strictness preserved by the positive divisor.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::CooperCoefficientBound past the cap; RationalOverflow per arithmetic step; PolyShapeUnsupported when the atom's row length does not match the form space (an internal contract breach).
// CEP:ASSUMES: coeffs[x] != 0.
// CEP:COST: one row division.
// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_decides_feasible_with_projections.
// CEP:SECURITY: the cap bounds the normalized row.
fn normalize_bound(
    atom: &LinearAtom,
    x: usize,
    vars: usize,
    coefficient_cap: u32,
) -> Result<(bool, LinearForm), MathError> {
    let ax = atom.coeffs[x];
    if ax.is_zero() {
        return Err(MathError::PolyShapeUnsupported);
    }
    let mut form_coeffs = Vec::with_capacity(vars);
    for v in 0..vars {
        if v == x {
            form_coeffs.push(Rational::zero());
        } else {
            let scaled = atom.coeffs[v].div(&ax)?;
            form_coeffs.push(scaled.neg()?);
        }
    }
    let constant = atom.constant.div(&ax)?.neg()?;
    check_row(&form_coeffs, &constant, coefficient_cap)?;
    Ok((
        ax.numerator() > 0,
        LinearForm {
            coeffs: form_coeffs,
            constant,
        },
    ))
}

// CEP:WHAT: Adds two linear forms with scalar weights (the midpoint and shift constructions).
// CEP:WHY: The candidate set's arithmetic: u - 1, l + 1, (l + u)/2 are all two-form combinations.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per arithmetic step; CooperCoefficientBound past the cap.
// CEP:ASSUMES: both forms share the row length.
// CEP:COST: one row combination.
// CEP:EVIDENCE: unit/cold/math_test.rs::cooper_needs_the_midpoint_candidate.
// CEP:SECURITY: the cap bounds the candidate rows.
fn combine(
    a: &LinearForm,
    b: &LinearForm,
    ka: &Rational,
    kb: &Rational,
    vars: usize,
    coefficient_cap: u32,
) -> Result<LinearForm, MathError> {
    let mut coeffs = Vec::with_capacity(vars);
    for v in 0..vars {
        coeffs.push(a.coeffs[v].mul(ka)?.add(&b.coeffs[v].mul(kb)?)?);
    }
    let constant = a.constant.mul(ka)?.add(&b.constant.mul(kb)?)?;
    check_row(&coeffs, &constant, coefficient_cap)?;
    Ok(LinearForm { coeffs, constant })
}

/// CEP:WHAT: The Cooper quantifier-elimination decision: eliminates every masked variable in ascending order (each round enumerating the Ferrante-Rackoff-complete candidate set per disjunct, substituting, and deciding the substituted system through the simplex core), then returns the Feasible arm with the self-checked full witness and the projected disjunctive normal form, or the Refuted arm with the final round's per-candidate Farkas leaves.
/// CEP:WHY: The quantifier-elimination entry for the dense-real fragment (Theorems 9.1 and 9.2): the decisions agree with the delivered simplex core on the fully-existential reading (the property family's oracle), the witness replays through the original system before the outcome leaves, and the stats are the run's measured record.
/// CEP:STATUS: complete
/// CEP:FAILURE: the Cooper failure family (the three named caps, PolyShapeUnsupported on a mask mismatch, WitnessInvalid) plus the simplex core's own failure family per candidate decision.
/// CEP:ASSUMES: quantified.len() == system.var_count(); the mask marks at least the fragment the caller intends (an all-false mask is the free-fragment passthrough).
/// CEP:COST: one elimination round per quantified variable; measured as bench CEP-BENCH-0015's math_cooper_solve.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{cooper_decides_feasible_with_projections, cooper_refutes_with_certificates}.
/// CEP:SECURITY: the named caps bound the run loudly.
pub fn cooper_solve(
    system: &LinearSystem,
    quantified: &[bool],
) -> Result<CooperOutcome, MathError> {
    cooper_solve_with_budgets(
        system,
        quantified,
        kMaxCooperCoefficients,
        kMaxCooperCandidates,
        kMaxCooperDisjuncts,
    )
}

/// CEP:WHAT: The injectable-for-tests Cooper decision entry: identical to cooper_solve with the three caps supplied by the caller.
/// CEP:WHY: The cap pins prove the named limits are enforced on the production path (design 20.2): a tiny injected cap stops the run with the exact named error instead of succeeding around it.
/// CEP:STATUS: complete
/// CEP:FAILURE: cooper_solve's failure family with the caller's caps.
/// CEP:ASSUMES: the same mask contract as cooper_solve.
/// CEP:COST: cooper_solve's cost scaled by the injected caps.
/// CEP:EVIDENCE: security/phase6_bounds_test.rs::{cooper_coefficient_bound_loud, cooper_candidate_capacity_loud, cooper_disjunct_capacity_loud}.
/// CEP:SECURITY: the injected caps are the test surface of the production guards.
#[allow(clippy::too_many_arguments)]
pub fn cooper_solve_with_budgets(
    system: &LinearSystem,
    quantified: &[bool],
    coefficient_cap: u32,
    candidate_cap: u32,
    disjunct_cap: u32,
) -> Result<CooperOutcome, MathError> {
    let vars = system.var_count() as usize;
    if quantified.len() != vars {
        return Err(MathError::PolyShapeUnsupported);
    }
    let mut stats = CooperStats {
        eliminations: 0,
        candidates: 0,
        feasible_candidates: 0,
        substitutions: 0,
        disjuncts_final: 0,
    };
    let mut disjuncts: Vec<Disjunct> = vec![Disjunct {
        atoms: system.atoms().to_vec(),
        chain: Vec::new(),
    }];
    let mut eliminated_order: Vec<usize> = Vec::new();
    // CEP:WHAT: The elimination rounds: one per masked variable, ascending; each round expands every disjunct through the candidate set and keeps the feasible substitutions as the widened DNF.
    // CEP:WHY: The DNF elimination (Theorem 9.2): a candidate's substitution is feasible iff the original disjunct has a witness in that candidate's equivalence class, so the union of the survivors is the projected equivalent.
    // CEP:WHAT: The shift form (zero coefficients, constant one): u - 1 and l + 1 are the bound form combined with it at weights (1, -1) and (1, 1).
    // CEP:WHY: The candidates' unit shifts are constant shifts; carrying them through the same combine arithmetic keeps one exact construction for every candidate.
    let one_form = LinearForm {
        coeffs: vec![Rational::zero(); vars],
        constant: Rational::one(),
    };
    let one = Rational::one();
    let minus_one = Rational::one().neg()?;
    let half = Rational::new(1, 2)?;
    for (x, &masked) in quantified.iter().enumerate() {
        if !masked {
            continue;
        }
        stats.eliminations += 1;
        eliminated_order.push(x);
        let mut next: Vec<Disjunct> = Vec::new();
        let mut leaves: Vec<(LinearSystem, FarkasCertificate)> = Vec::new();
        for disjunct in &disjuncts {
            // CEP:WHAT: The round's partition: upper bounds (positive eliminated coefficient), lower bounds (negative), and the x-free atoms carried unchanged.
            // CEP:WHY: The candidate set reads its shifts off the bound forms; the free atoms ride through every substitution.
            let mut uppers: Vec<LinearForm> = Vec::new();
            let mut lowers: Vec<LinearForm> = Vec::new();
            for atom in &disjunct.atoms {
                let a = &atom.coeffs[x];
                if a.is_zero() {
                    continue;
                }
                let (is_upper, form) = normalize_bound(atom, x, vars, coefficient_cap)?;
                if is_upper {
                    uppers.push(form);
                } else {
                    lowers.push(form);
                }
            }
            // CEP:WHAT: The candidate count pre-check: uppers + lowers + midpoints + zero against the cap, computed before any enumeration.
            // CEP:WHY: The pair term is quadratic in the bound counts (each already capped by kMaxLinearAtoms, but the product needs its own named guard); checking first keeps the escape loud and early.
            let up = uppers.len() as u64;
            let lo = lowers.len() as u64;
            let count = up + lo + up.saturating_mul(lo) + 1;
            if count > u64::from(candidate_cap) {
                return Err(MathError::CooperCandidateCapacity);
            }
            // CEP:WHAT: The Ferrante-Rackoff-complete candidate set in the fixed order: every upper shifted down by one (atom order), every lower shifted up by one (atom order), every lower-upper midpoint (lower-by-upper atom order), and zero last.
            // CEP:WHY: Theorem 9.1: whenever the disjunct has a witness in the eliminated variable, some candidate carries one - so the infeasible candidates' refutations are exhaustive and the feasible candidates' substitutions are the projection.
            let mut candidates: Vec<LinearForm> = Vec::with_capacity(count as usize);
            for u in &uppers {
                candidates.push(combine(
                    u,
                    &one_form,
                    &one,
                    &minus_one,
                    vars,
                    coefficient_cap,
                )?);
            }
            for l in &lowers {
                candidates.push(combine(l, &one_form, &one, &one, vars, coefficient_cap)?);
            }
            for l in &lowers {
                for u in &uppers {
                    candidates.push(combine(l, u, &half, &half, vars, coefficient_cap)?);
                }
            }
            let mut zero_candidates = vec![LinearForm {
                coeffs: vec![Rational::zero(); vars],
                constant: Rational::zero(),
            }];
            candidates.append(&mut zero_candidates);
            // CEP:WHAT: The candidate decisions: substitute, decide through the simplex core, keep the feasible substitutions and record the infeasible ones' refutation leaves.
            // CEP:WHY: The simplex core delivers both sides with self-verified evidence (the witness model on Feasible, the Farkas certificate on Infeasible), so each leaf is independently replayable and each survivor is constructively justified.
            for form in &candidates {
                stats.candidates += 1;
                let mut sub_atoms = Vec::with_capacity(disjunct.atoms.len());
                for atom in &disjunct.atoms {
                    sub_atoms.push(substitute_atom(atom, x, form, coefficient_cap)?);
                }
                stats.substitutions += sub_atoms.len() as u64;
                let sub_system = LinearSystem::new(system.var_count(), sub_atoms.clone())?;
                match simplex::decide(&sub_system)? {
                    SimplexOutcome::Feasible(_) => {
                        stats.feasible_candidates += 1;
                        let mut chain = disjunct.chain.clone();
                        chain.push((form.coeffs.clone(), form.constant));
                        if next.len() as u32 >= disjunct_cap {
                            return Err(MathError::CooperDisjunctCapacity);
                        }
                        next.push(Disjunct {
                            atoms: sub_atoms,
                            chain,
                        });
                    }
                    SimplexOutcome::Infeasible(cert) => {
                        leaves.push((sub_system, cert));
                    }
                }
            }
        }
        // CEP:WHAT: The round's verdict: every candidate of every disjunct refuted means the eliminated system is unsatisfiable (the completeness direction of Theorem 9.1); the leaves are the final round's evidence.
        // CEP:WHY: The Refuted arm's certificates are exactly the per-candidate Farkas leaves of the last elimination - the replayable record of the exhaustive refutation.
        if next.is_empty() {
            stats.disjuncts_final = 0;
            return Ok(CooperOutcome::Refuted {
                refutations: leaves,
                stats,
            });
        }
        disjuncts = next;
    }
    stats.disjuncts_final = disjuncts.len() as u32;
    // CEP:WHAT: The Feasible arm: one surviving disjunct's final system decided through the simplex core for the free-variable model, then the elimination chains back-substituted in reverse round order - each back-substituted value written into its variable's slot so later (earlier-eliminated) forms read the actual values.
    // CEP:WHY: The chains record each eliminated variable's candidate form in terms of the not-yet-eliminated variables, so the reverse walk fills the quantified slots in the opposite order of their elimination and every form evaluates at an assignment complete for its columns.
    let witness = {
        let last = disjuncts.last().ok_or(MathError::PolyShapeUnsupported)?;
        let final_system = LinearSystem::new(system.var_count(), last.atoms.clone())?;
        let model = match simplex::decide(&final_system)? {
            SimplexOutcome::Feasible(model) => model,
            // CEP:WHAT: The vacuous elimination's refutation: with no quantified variables the final system is the input itself, and its simplex certificate is the single refutation leaf.
            // CEP:WHY: The free-fragment passthrough must deliver the Refuted outcome through the same certificate channel, not an error - the leaf is replayable exactly like an elimination round's.
            SimplexOutcome::Infeasible(cert) => {
                stats.disjuncts_final = 0;
                return Ok(CooperOutcome::Refuted {
                    refutations: vec![(final_system, cert)],
                    stats,
                });
            }
        };
        let mut assignment = model;
        let chain_rev = eliminated_order.iter().rev().zip(last.chain.iter().rev());
        for (&x, (form_coeffs, form_const)) in chain_rev {
            let form = LinearForm {
                coeffs: form_coeffs.clone(),
                constant: *form_const,
            };
            assignment[x] = eval_form(&form, &assignment)?;
        }
        assignment
    };
    // CEP:WHAT: The witness self-check: every original atom evaluated at the full assignment must be satisfied (non-strict rows at or below zero, strict rows strictly below).
    // CEP:WHY: The witness discipline: the satisfiability claim replays through the delivered arithmetic before the outcome leaves; a bookkeeping defect is the loud WitnessInvalid, never a returned lie.
    for atom in system.atoms() {
        let mut value = atom.constant;
        for (c, v) in atom.coeffs.iter().zip(witness.iter()) {
            value = value.add(&c.mul(v)?)?;
        }
        if atom.strict {
            if !(value.numerator() < 0) {
                return Err(MathError::WitnessInvalid);
            }
        } else if value.numerator() > 0 {
            return Err(MathError::WitnessInvalid);
        }
    }
    let projections = disjuncts
        .into_iter()
        .map(|d| LinearSystem::new(system.var_count(), d.atoms))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CooperOutcome::Feasible {
        witness,
        projections,
        stats,
    })
}
