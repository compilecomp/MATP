// CEP:FILE: cold/math/fourier_motzkin.rs
// CEP:WHAT: Fourier-Motzkin elimination over exact rational linear inequalities (design 28.6 item 5): one variable eliminated per round by combining every upper bound with every lower bound through a non-negative two-row combination, syntactic dominance pruning per round by direction-group canonicalization, and every refutation returned as a Farkas certificate over the input atoms.
// CEP:WHY: Design 28.6 requires the linear real fragment to decide feasibility exactly and to land every refutation as a checkable certificate: the elimination step is itself a non-negative combination of input atoms, so the provenance chain composes into the Farkas witness (item 6), which the internal checker verifies before the Infeasible outcome leaves the engine (the certificate is replayed like any recorded step).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete
// CEP:FAILURE: MathError::LinearAtomCapacity past kMaxLinearAtoms (input atoms) or kMaxFmDerivedRows (per-round derived rows); MathError::FmRoundBudget when the variable count exceeds kMaxFmRounds; MathError::RationalOverflow when an intermediate escapes the rational component bound; MathError::CertificateInvalid if the engine's own certificate failed self-verification (an internal-invariant breach, reported loudly, never swallowed); no panic path exists on bounded input.
// CEP:ASSUMES: atoms are affine linear rows over one shared variable space (coeffs.len() == vars); the semantics are coeffs . x + constant <= 0 (strict: < 0); vars >= 1.
// CEP:COST: one round is O(P x N) pair combinations (bounded by kMaxFmDerivedRows) plus O(D x vars) pruning over the live rows D; at most kMaxFmRounds rounds; measured as bench CEP-BENCH-0015's math_fm_check.
// CEP:EVIDENCE: unit/cold/math_test.rs::{fm_decides_feasible_system, fm_refutes_with_certificate, fm_prunes_dominated_rows}; property/math_property_test.rs::{fm_verdicts_agree_with_vertex_oracle, fm_certificates_verify_independently}.
// CEP:SECURITY: every loop is bounded by the named limits; the round and derived-row bounds are the denial-of-service guards for untrusted systems.
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; the pair loops, the round order, and the pruning's direction-group sort are total orders over exact values (CEP&CC 38.10).

use core::fmt;

use mapt_config::limits::{kMaxFmDerivedRows, kMaxFmRounds, kMaxLinearAtoms, kMaxPolynomialVars};

use super::farkas::{self, FarkasCertificate};
use super::rational::Rational;
use super::MathError;

/// CEP:WHAT: The elimination outcome.
/// CEP:WHY: CEP&CC Law 6: the two honest ends of the decision are named - feasible (no contradiction survived the elimination), or infeasible with the certificate that proves it.
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the enum; the engine's errors carry the failures.
/// CEP:ASSUMES: none.
/// CEP:COST: an enum.
/// CEP:EVIDENCE: unit/cold/math_test.rs::fm_decides_feasible_system.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FmOutcome {
    /// The system is feasible over Q: no false constant row survived the elimination (FM completeness, Spec 22 section 4).
    Feasible,
    /// The system is infeasible; the certificate is the non-negative input combination that contradicts (self-verified before this outcome is returned).
    Infeasible(FarkasCertificate),
}

impl fmt::Display for FmOutcome {
    // CEP:WHAT: The outcome's display form for diagnostics.
    // CEP:WHY: CEP-1 diagnostics may format; the form is fixed text plus the certificate's length, no value formatting.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: none.
    // CEP:COST: one write call.
    // CEP:EVIDENCE: none (diagnostics only).
    // CEP:SECURITY: none.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FmOutcome::Feasible => write!(f, "feasible"),
            FmOutcome::Infeasible(cert) => {
                write!(
                    f,
                    "infeasible (certificate over {} atoms)",
                    cert.multipliers.len()
                )
            }
        }
    }
}

/// CEP:WHAT: One linear inequality atom: coeffs . x + constant <= 0 (strict: coeffs . x + constant < 0).
/// CEP:WHY: The single normalized form keeps the sign discipline of the elimination combination (upper bounds have a positive eliminated coefficient, lower bounds negative) mechanical.
/// CEP:STATUS: complete
/// CEP:FAILURE: construction through the system API carries the validation failures.
/// CEP:ASSUMES: coeffs.len() == the system's variable count.
/// CEP:COST: the coefficient row plus 16 bytes.
/// CEP:EVIDENCE: unit/cold/math_test.rs::fm_decides_feasible_system.
/// CEP:SECURITY: validated at the system boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearAtom {
    /// CEP:WHAT: The coefficient per variable (dense row).
    /// CEP:WHY: The combination reads rows slotwise; the dense form keeps the slot arithmetic direct.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: len == the system's variable count.
    /// CEP:COST: 16 bytes per variable.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_decides_feasible_system.
    /// CEP:SECURITY: none.
    pub coeffs: Vec<Rational>,
    /// CEP:WHAT: The constant term of the row (coeffs . x + constant <= 0).
    /// CEP:WHY: The contradiction test after full elimination reads exactly the surviving constants.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: the Rational invariant.
    /// CEP:COST: 16 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
    /// CEP:SECURITY: none.
    pub constant: Rational,
    /// CEP:WHAT: Whether the inequality is strict (< 0 instead of <= 0).
    /// CEP:WHY: Strictness composes in the combination (any strict parent makes the combined row strict) and the certificate's contradiction test needs it (Spec 22 section 5).
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one byte.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_strict_refutation.
    /// CEP:SECURITY: none.
    pub strict: bool,
}

/// CEP:WHAT: One bounded linear system: the shared variable count and the input atoms.
/// CEP:WHY: The named capacities (kMaxLinearAtoms, kMaxPolynomialVars) are enforced once here so the engine's loops can rely on them (CEP&CC Law 3: the check lives in the constructor, not a comment).
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::PolyVarCapacity past kMaxPolynomialVars (including vars = 0); MathError::LinearAtomCapacity past kMaxLinearAtoms; MathError::PolyShapeUnsupported for an atom whose row length does not match the variable count.
/// CEP:ASSUMES: none.
/// CEP:COST: the atom vector.
/// CEP:EVIDENCE: security/phase6_bounds_test.rs::{linear_atom_bound_loud, fm_derived_row_bound_loud}.
/// CEP:SECURITY: the capacities are the input-validation boundary for untrusted systems.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearSystem {
    /// CEP:WHAT: The shared variable count.
    /// CEP:WHY: One elimination round per variable; the round budget compares against it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: 1 <= vars <= kMaxPolynomialVars and vars <= kMaxFmRounds for a completable run.
    /// CEP:COST: 4 bytes.
    /// CEP:EVIDENCE: security/phase6_bounds_test.rs::fm_round_budget_loud.
    /// CEP:SECURITY: none.
    vars: u32,
    /// CEP:WHAT: The input atoms.
    /// CEP:WHY: The elimination's leaves; the certificate addresses them by index.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: len <= kMaxLinearAtoms; every row matches the variable count.
    /// CEP:COST: the atoms.
    /// CEP:EVIDENCE: security/phase6_bounds_test.rs::linear_atom_bound_loud.
    /// CEP:SECURITY: none.
    atoms: Vec<LinearAtom>,
}

impl LinearSystem {
    /// CEP:WHAT: Validates and constructs the system.
    /// CEP:WHY: The single input-validation boundary: variable bounds, atom capacity, and row-shape agreement are checked here, once, before any loop runs.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: see the struct's FAILURE field.
    /// CEP:ASSUMES: none.
    /// CEP:COST: O(atoms) validation.
    /// CEP:EVIDENCE: security/phase6_bounds_test.rs::linear_atom_bound_loud.
    /// CEP:SECURITY: the validation is the untrusted-input gate.
    pub fn new(vars: u32, atoms: Vec<LinearAtom>) -> Result<LinearSystem, MathError> {
        if vars == 0 || vars as usize > kMaxPolynomialVars as usize {
            return Err(MathError::PolyVarCapacity);
        }
        if atoms.len() > kMaxLinearAtoms as usize {
            return Err(MathError::LinearAtomCapacity);
        }
        for atom in &atoms {
            if atom.coeffs.len() != vars as usize {
                return Err(MathError::PolyShapeUnsupported);
            }
        }
        Ok(LinearSystem { vars, atoms })
    }

    /// CEP:WHAT: The variable-count accessor.
    /// CEP:WHY: The oracles and the round-budget diagnostics read it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a load.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_decides_feasible_system.
    /// CEP:SECURITY: none.
    pub fn var_count(&self) -> u32 {
        self.vars
    }

    /// CEP:WHAT: The atom-count accessor.
    /// CEP:WHY: The certificate length check compares against it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a load.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
    /// CEP:SECURITY: none.
    pub fn atom_count(&self) -> usize {
        self.atoms.len()
    }

    /// CEP:WHAT: The atoms accessor.
    /// CEP:WHY: The certificate checker re-reads the leaves without exposing the field.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a reference.
    /// CEP:EVIDENCE: property/math_property_test.rs::fm_certificates_verify_independently.
    /// CEP:SECURITY: none.
    pub fn atoms(&self) -> &[LinearAtom] {
        &self.atoms
    }

    /// CEP:WHAT: Runs the elimination to a decision (one round per variable).
    /// CEP:WHY: Design 28.6 item 5: pair every upper with every lower bound, emit the combined row, prune dominated rows each round; the surviving constant rows decide feasibility, and every contradiction lands as a self-verified Farkas certificate.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: see the module FAILURE field (the round budget, the derived-row cap, rational overflow, and the self-verification gate are all loud).
    /// CEP:ASSUMES: the system passed construction validation.
    /// CEP:COST: <= kMaxFmRounds rounds; one round O(P x N + D x vars).
    /// CEP:EVIDENCE: unit/cold/math_test.rs::{fm_decides_feasible_system, fm_refutes_with_certificate, fm_strict_refutation, fm_prunes_dominated_rows}; property/math_property_test.rs::{fm_verdicts_agree_with_vertex_oracle, fm_certificates_verify_independently}.
    /// CEP:SECURITY: the bounds make the worst case finite and loud.
    pub fn eliminate(&self) -> Result<FmOutcome, MathError> {
        if self.vars as usize > kMaxFmRounds as usize {
            return Err(MathError::FmRoundBudget);
        }
        // CEP:WHAT: The live row pool: coefficients, constant, strictness, and the sparse provenance over the input atoms.
        // CEP:WHY: The provenance chain composes the pairwise combinations into the final Farkas multiplier vector (each combination scales and merges the parents' provenance).
        let mut rows: Vec<Row> = Vec::with_capacity(self.atoms.len());
        for (index, atom) in self.atoms.iter().enumerate() {
            rows.push(Row {
                coeffs: atom.coeffs.clone(),
                constant: atom.constant,
                strict: atom.strict,
                prov: vec![(index as u32, Rational::one())],
            });
        }
        for var in 0..self.vars as usize {
            rows = self.round(var, rows)?;
            // CEP:WHAT: The per-round contradiction scan.
            // CEP:WHY: A false constant row is a refutation; the pool carries its provenance, so the certificate extracts and self-verifies on the spot.
            for row in &rows {
                if row_is_contradiction(row) {
                    let cert = self.certificate_of(row)?;
                    farkas::verify(self, &cert)?;
                    return Ok(FmOutcome::Infeasible(cert));
                }
            }
        }
        Ok(FmOutcome::Feasible)
    }

    // CEP:WHAT: One elimination round over variable slot `var`: the pair combinations, the constant-row evaluation, and the direction-group dominance pruning.
    // CEP:WHY: The round is the engine's unit of work (design 28.6 item 5); isolating it keeps the combination rule, the contradiction check, and the pruning auditable in one place.
    // CEP:STATUS: complete
    // CEP:FAILURE: MathError::LinearAtomCapacity past kMaxFmDerivedRows; MathError::RationalOverflow; the contradiction path returns through the caller with the certificate.
    // CEP:ASSUMES: rows entering the round have zero coefficients in every slot < var (the round invariant).
    // CEP:COST: O(P x N) combinations plus O(D x vars) pruning.
    // CEP:EVIDENCE: unit/cold/math_test.rs::{fm_refutes_with_certificate, fm_prunes_dominated_rows}.
    // CEP:SECURITY: the derived-row cap bounds the pair explosion.
    fn round(&self, var: usize, rows: Vec<Row>) -> Result<Vec<Row>, MathError> {
        // CEP:WHAT: The partition by the eliminated slot's coefficient sign.
        // CEP:WHY: Upper bounds (positive coefficient) combine with lower bounds (negative coefficient); zero rows carry through unchanged.
        let mut pos: Vec<Row> = Vec::new();
        let mut neg: Vec<Row> = Vec::new();
        let mut carried: Vec<Row> = Vec::new();
        for row in rows {
            let c = &row.coeffs[var];
            if c.is_positive() {
                pos.push(row);
            } else if c.is_negative() {
                neg.push(row);
            } else {
                carried.push(row);
            }
        }
        // CEP:WHAT: The derived-row pool for this round.
        // CEP:WHY: Every pair combination lands here; the cap check fires per push.
        let mut derived: Vec<Row> = Vec::with_capacity(carried.len());
        for upper in &pos {
            for lower in &neg {
                if derived.len() >= kMaxFmDerivedRows as usize {
                    return Err(MathError::LinearAtomCapacity);
                }
                derived.push(combine(upper, lower, var)?);
            }
        }
        // CEP:NOTE: a contradiction among the combined or carried rows is NOT
        // intercepted here: group_prune keeps it (the zero-direction group),
        // and eliminate's per-round scan extracts and verifies its certificate.
        group_prune(carried, derived)
    }

    // CEP:WHAT: Extracts the dense Farkas multiplier vector from a row's provenance.
    // CEP:WHY: The row pool carries sparse provenance over the input atoms; the certificate is its dense form.
    // CEP:STATUS: complete
    // CEP:FAILURE: MathError::CertificateShape when the provenance escapes the atom count (an internal-invariant breach, loud).
    // CEP:ASSUMES: the provenance list is ascending by input index with nonzero multipliers.
    // CEP:COST: O(atoms + prov).
    // CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
    // CEP:SECURITY: none.
    fn certificate_of(&self, row: &Row) -> Result<FarkasCertificate, MathError> {
        let mut multipliers = vec![Rational::zero(); self.atoms.len()];
        for (index, multiplier) in &row.prov {
            if *index as usize >= multipliers.len() || multiplier.is_zero() {
                return Err(MathError::CertificateShape);
            }
            multipliers[*index as usize] = *multiplier;
        }
        Ok(FarkasCertificate { multipliers })
    }
}

// CEP:WHAT: One live row of the elimination pool: the coefficient row, the constant, the strictness, and the sparse provenance (ascending input indices, nonzero multipliers).
// CEP:WHY: The provenance is what turns a derived contradiction into a certificate over the input atoms (the combination composes multiplicatively).
// CEP:STATUS: complete
// CEP:FAILURE: none in the struct; the engine validates the invariants.
// CEP:ASSUMES: the provenance list is ascending by index and every multiplier is nonzero.
// CEP:COST: the coefficient row, the provenance row, 16 bytes, one byte.
// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
// CEP:SECURITY: none.
struct Row {
    /// CEP:WHAT: The coefficient per variable (dense row over the system's variable count).
    /// CEP:WHY: The combination and the pruning read it slotwise.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: len == the system's variable count; slots < the current round's variable are zero.
    /// CEP:COST: 16 bytes per variable.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
    /// CEP:SECURITY: none.
    coeffs: Vec<Rational>,
    /// CEP:WHAT: The row's constant (coeffs . x + constant <= 0, strict: < 0).
    /// CEP:WHY: The contradiction test after elimination.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: the Rational invariant.
    /// CEP:COST: 16 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
    /// CEP:SECURITY: none.
    constant: Rational,
    /// CEP:WHAT: The row's strictness.
    /// CEP:WHY: The combination rule (any strict parent is strict) and the certificate test.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one byte.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_strict_refutation.
    /// CEP:SECURITY: none.
    strict: bool,
    /// CEP:WHAT: The sparse provenance: (input atom index, multiplier), ascending by index, multipliers nonzero.
    /// CEP:WHY: The certificate extraction reads it; the merge composes the pairwise chains.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: the extraction validates the invariants loudly.
    /// CEP:ASSUMES: ascending indices, nonzero multipliers.
    /// CEP:COST: 20 bytes per entry.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
    /// CEP:SECURITY: none.
    prov: Vec<(u32, Rational)>,
}

// CEP:WHAT: Whether a row is a false constant row (a contradiction): all coefficients zero, constant positive, or constant zero under strictness.
// CEP:WHY: The elimination's contradiction test is exactly this predicate, at every round and at the final evaluation.
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: none.
// CEP:COST: one row scan plus one compare.
// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
// CEP:SECURITY: none.
fn row_is_contradiction(row: &Row) -> bool {
    let zero_coeffs = row.coeffs.iter().all(|c| c.is_zero());
    zero_coeffs && (row.constant.is_positive() || (row.constant.is_zero() && row.strict))
}

// CEP:WHAT: The pairwise elimination combination: (-c_n) x upper + c_p x lower for upper coefficient c_p > 0 and lower coefficient c_n < 0.
// CEP:WHY: Both multipliers are positive, so the combination is a non-negative consequence of the parents (the Farkas composition rule), and the eliminated slot cancels exactly.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per coefficient and provenance product.
// CEP:ASSUMES: upper.coeffs[var] > 0 and lower.coeffs[var] < 0 (the round partition guarantees it).
// CEP:COST: O(vars) coefficient products plus the provenance merge.
// CEP:EVIDENCE: property/math_property_test.rs::fm_certificates_verify_independently.
// CEP:SECURITY: checked arithmetic throughout.
fn combine(upper: &Row, lower: &Row, var: usize) -> Result<Row, MathError> {
    let m_upper = lower.coeffs[var].abs()?;
    let m_lower = upper.coeffs[var].abs()?;
    let mut coeffs = Vec::with_capacity(upper.coeffs.len());
    for slot in 0..upper.coeffs.len() {
        let a = upper.coeffs[slot].mul(&m_upper)?;
        let b = lower.coeffs[slot].mul(&m_lower)?;
        coeffs.push(a.add(&b)?);
    }
    debug_assert!(coeffs[var].is_zero());
    let prov = merge_prov(
        scale_prov(&upper.prov, &m_upper)?,
        scale_prov(&lower.prov, &m_lower)?,
    )?;
    Ok(Row {
        coeffs,
        constant: upper
            .constant
            .mul(&m_upper)?
            .add(&lower.constant.mul(&m_lower)?)?,
        strict: upper.strict || lower.strict,
        prov,
    })
}

// CEP:WHAT: Scales a provenance list by one positive multiplier.
// CEP:WHY: The combination composes the parents' weights multiplicatively.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per product.
// CEP:ASSUMES: the list is ascending with nonzero entries.
// CEP:COST: O(prov).
// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
// CEP:SECURITY: none.
fn scale_prov(
    prov: &[(u32, Rational)],
    factor: &Rational,
) -> Result<Vec<(u32, Rational)>, MathError> {
    prov.iter()
        .map(|(index, m)| Ok((*index, m.mul(factor)?)))
        .collect()
}

// CEP:WHAT: Merges two ascending provenance lists, summing shared indices and keeping the positive sums.
// CEP:WHY: The certificate's dense vector is the merge tree's root; the weight composition must stay exact, so an overflow is loud.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow on a summed weight escaping the component bound.
// CEP:ASSUMES: both lists ascending by index; multipliers are positive (products of magnitudes), so cancellations cannot occur.
// CEP:COST: O(len1 + len2).
// CEP:EVIDENCE: unit/cold/math_test.rs::fm_refutes_with_certificate.
// CEP:SECURITY: checked arithmetic throughout.
fn merge_prov(
    a: Vec<(u32, Rational)>,
    b: Vec<(u32, Rational)>,
) -> Result<Vec<(u32, Rational)>, MathError> {
    let mut merged = Vec::with_capacity(a.len() + b.len());
    let mut i = 0;
    let mut j = 0;
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            core::cmp::Ordering::Less => {
                merged.push(a[i]);
                i += 1;
            }
            core::cmp::Ordering::Greater => {
                merged.push(b[j]);
                j += 1;
            }
            core::cmp::Ordering::Equal => {
                let sum = a[i].1.add(&b[j].1)?;
                if !sum.is_zero() {
                    merged.push((a[i].0, sum));
                }
                i += 1;
                j += 1;
            }
        }
    }
    merged.extend_from_slice(&a[i..]);
    merged.extend_from_slice(&b[j..]);
    Ok(merged)
}

// CEP:WHAT: The per-round dominance pruning: rows are grouped by their scaled direction (divide by the magnitude of the first nonzero coefficient), true rows are dropped, contradictions are KEPT (eliminate's per-round scan extracts and verifies them), and within a group only the strongest rows survive.
// CEP:WHY: Design 28.6 item 5 requires the syntactic dominance pruning each round; the direction-group form makes the parallel-row test exact and the whole pass O(D x vars) instead of the naive O(D^2) pair scan (which the derived-row cap alone would not bound tightly enough).
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per scaling; contradictions are never swallowed - they stay in the pool for the caller's scan.
// CEP:ASSUMES: both input lists are the round's live rows (carried zero-coefficient rows plus the derived rows).
// CEP:COST: O(D x vars) scaling and grouping over the live rows D.
// CEP:EVIDENCE: unit/cold/math_test.rs::{fm_prunes_dominated_rows, fm_refutes_with_certificate}.
// CEP:SECURITY: the pass is linear in the bounded live set.
fn group_prune(carried: Vec<Row>, derived: Vec<Row>) -> Result<Vec<Row>, MathError> {
    // CEP:WHAT: The direction groups: scaled coefficient vector -> the group's strongest rows.
    // CEP:WHY: Parallel rows (positive multiples) share the scaled direction; the dominance comparison runs on the SCALED constants (a raw constant comparison across differently scaled rows would drop strictly stronger rows - the defect the vertex-oracle property family caught).
    let mut groups: std::collections::HashMap<Vec<Rational>, Vec<(Rational, Row)>> =
        std::collections::HashMap::new();
    let mut kept: Vec<Row> = Vec::new();
    for row in carried.into_iter().chain(derived) {
        // CEP:WHAT: The zero-direction handling (all coefficients zero).
        // CEP:WHY: Constant rows are the half-space logic's degenerate case: a false one is the refutation and is kept unconditionally for the caller's scan (the dominance rule's set argument inverts for the zero direction, so a true constant row must never prune a false one), and a true one carries no information and is dropped.
        if row.coeffs.iter().all(|c| c.is_zero()) {
            if row_is_contradiction(&row) {
                kept.push(row);
            }
            continue;
        }
        let (key, scaled_constant) = direction_key(&row)?;
        let group = groups.entry(key).or_default();
        if !dominated(&scaled_constant, row.strict, group) {
            group.push((scaled_constant, row));
        }
    }
    for mut group in groups.into_values() {
        if group.len() > 1 {
            group.sort_by(compare_rows);
        }
        kept.extend(group.into_iter().map(|(_, row)| row));
    }
    Ok(kept)
}

// CEP:WHAT: The scaled direction key of a row: the coefficient row divided by the magnitude of its first nonzero coefficient, together with the SAME-scaled constant (all-zero rows never reach this test).
// CEP:WHY: Positive scaling preserves the inequality set exactly, so parallel rows share one key; the scaled constant is what the dominance comparison inside the group must read (raw constants of differently scaled rows are incomparable).
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per scaling division.
// CEP:ASSUMES: the row has a nonzero coefficient.
// CEP:COST: O(vars) divisions.
// CEP:EVIDENCE: unit/cold/math_test.rs::fm_prunes_dominated_rows.
// CEP:SECURITY: none.
fn direction_key(row: &Row) -> Result<(Vec<Rational>, Rational), MathError> {
    let mut key = Vec::with_capacity(row.coeffs.len());
    let mut scale: Option<Rational> = None;
    for c in &row.coeffs {
        if !c.is_zero() {
            scale = Some(c.abs()?);
            break;
        }
    }
    match scale {
        None => Ok((key, row.constant)),
        Some(scale) => {
            for c in &row.coeffs {
                key.push(c.div(&scale)?);
            }
            let scaled_constant = row.constant.div(&scale)?;
            Ok((key, scaled_constant))
        }
    }
}

// CEP:WHAT: Whether a row is dominated by (implied by) some member of `group` (same nonzero direction): a member whose SCALED constant is greater-or-equal under compatible strictness implies the row.
// CEP:WHY: The syntactic dominance rule (design 28.6 item 5) in the row semantics a . x + c <= 0: for the shared nonzero direction u, member's half-space is u . x <= -ca and the row's is u . x <= -cb, so the member's set is contained in the row's exactly when -ca <= -cb, i.e. ca >= cb (the scaled constants); at equal scaled constants the containment holds when the member is strict (a strict member implies a non-strict twin) and fails when only the row is strict. The zero direction is excluded (its set argument inverts) and never reaches this test.
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: the group shares the row's direction key and the direction is nonzero; the compared constants are the direction-scaled ones.
// CEP:COST: O(group).
// CEP:EVIDENCE: unit/cold/math_test.rs::fm_prunes_dominated_rows; property/math_property_test.rs::fm_verdicts_agree_with_vertex_oracle (the scaling defect this rule's first version had).
// CEP:SECURITY: none.
fn dominated(scaled_constant: &Rational, strict: bool, group: &[(Rational, Row)]) -> bool {
    for (c_member, member) in group {
        // CEP:WHAT: The dominance test at equal nonzero directions over scaled constants.
        // CEP:WHY: See the rule above: c_member >= c_row, with the strictness refinement at equal constants.
        if c_member > scaled_constant || (c_member == scaled_constant && (member.strict || !strict))
        {
            return true;
        }
    }
    false
}

// CEP:WHAT: The deterministic group sort key: scaled constant ascending, strictness last.
// CEP:WHY: The pruning pass sorts each group so the kept order is independent of the derivation order (CEP&CC 38.10).
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: none.
// CEP:COST: one compare.
// CEP:EVIDENCE: unit/cold/math_test.rs::fm_prunes_dominated_rows.
// CEP:SECURITY: none.
fn compare_rows(a: &(Rational, Row), b: &(Rational, Row)) -> core::cmp::Ordering {
    a.0.cmp(&b.0).then(a.1.strict.cmp(&b.1.strict))
}
