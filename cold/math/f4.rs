// CEP:FILE: cold/math/f4.rs
// CEP:WHAT: The F4 reduction-matrix engine of the cold crate (design 28.6, ticket CEP-1073 narrowed again, Spec 22 section 8): Faugere's batch S-polynomial reduction over the shared Groebner core (cold/math/groebner.rs) - per pair block (all queued pairs sharing the minimal lcm total degree), one dense reduction matrix whose rows are the block's S-polynomials plus the symbolic-closure rows (every divisor-scaled basis element the closure needs), row-reduced to the unique reduced row echelon form over exact rationals with full provenance tracking, each surviving row inter-reduced against the current basis and added with its containment cofactors - deciding ideal membership with the same certificate package as the Buchberger engine and the per-matrix measurement stats the ticket's reduction-matrix discipline demands.
// CEP:WHY: Design 28.6 requires the F4 engine to deliver the same checkable certificates as the Buchberger engine while batching the reduction work through matrices: the row space is preserved by the echelon reduction (Theorem 8.4), every row's provenance vector is the containment witness maintained through each row operation (expansion-checked before any element joins), the delivered basis passes the shared S-pair criterion self-check before any outcome leaves, and the stats surface (matrices, peak rows, peak columns, nonzeros, row operations) is the measured record the ticket's discipline requires - the bench artifact and the ticket text carry the measured numbers on the shared fixture. F5 and the other design 28.6 engines remain ticketed (CEP-1073, narrowed again).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete (F4; F5 stays ticketed under CEP-1073)
// CEP:FAILURE: MathError::GroebnerPairBudget past kMaxGroebnerPairs, GroebnerBasisCapacity past kMaxGroebnerBasisSize, GroebnerReductionBudget past kMaxGroebnerReductionSteps per reduction run, F4MatrixRowCapacity past kMaxF4MatrixRows, F4MatrixColumnCapacity past kMaxF4MatrixColumns, GroebnerCriterionBreach on a failed criterion self-check; PolyDegreeExceeded when a closure monomial or an S-polynomial's lcm escapes the degree bound; PolyTermCapacity, RationalOverflow and PolyShapeUnsupported through the polynomial layer; CertificateShape on a malformed certificate; WitnessInvalid on a failed self-check; no panic path exists on bounded input.
// CEP:ASSUMES: variable counts are below kMaxPolynomialVars; monomial total degrees below kMaxPolynomialDegree; nonzero-term counts below kMaxPolynomialTerms; the coefficient domain satisfies the Rational canonical-form invariant; every basis element is nonzero (zero generators are dropped at the door with all-zero cofactors).
// CEP:COST: one block is the S-polynomial construction, the closure fixpoint, and the echelon reduction (row_ops x row-length rational ops plus one provenance polynomial update per row operation) plus one inter-reduction per surviving row; measured as bench CEP-BENCH-0015's math_f4_solve.
// CEP:EVIDENCE: unit/cold/math_test.rs::{f4_decides_membership_exactly, f4_refutes_nonmembership_exactly, f4_basis_matches_buchberger_ideal, f4_stats_are_recorded_and_deterministic, f4_zero_generators_edge}; property/math_property_test.rs::f4_verdicts_agree_with_buchberger_engine; security/phase6_bounds_test.rs::{f4_pair_budget_loud, f4_matrix_row_capacity_loud, f4_matrix_column_capacity_loud}.
// CEP:SECURITY: every loop is bounded by the named limits (kMaxGroebnerPairs, kMaxGroebnerBasisSize, kMaxGroebnerReductionSteps, kMaxF4MatrixRows, kMaxF4MatrixColumns and the polynomial family); the matrix blowup is a loud honest failure, never unbounded work.
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; the block selection is the fixed lcm-degree rule over the FIFO queue, the closure fixpoint iterates the sorted monomial set, the column order is the fixed descending graded-lex sort, the echelon scan runs in the fixed row and column order, and the canonical term vectors are total orders over exact values, so a solve replays identically (CEP&CC 38.10).

use std::collections::{BTreeSet, HashMap, HashSet};

use mapt_config::limits::{
    kMaxF4MatrixColumns, kMaxF4MatrixRows, kMaxGroebnerBasisSize, kMaxGroebnerPairs,
    kMaxGroebnerReductionSteps,
};

use super::groebner::{
    convert_cofactors, expand_combination, monomial_divide, monomial_divides, phase_a_basis,
    reduce, s_polynomial, scale_by_monomial, verify_basis_criterion, GroebnerBasis,
};
use super::polynomial::{Monomial, Polynomial, Term};
use super::rational::Rational;
use super::MathError;

/// CEP:WHAT: The measured record of one F4 run: the number of reduction matrices built, the peak row and column counts, the total post-reduction nonzero coefficients, and the total echelon row operations.
/// CEP:WHY: The ticket's reduction-matrix measurement discipline: the F4 work is measured per matrix, not asserted - the stats travel with every outcome, the bench artifact records them on the shared fixture, and the ticket text carries the measured numbers (CEP&CC Law 4).
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the representation; the counters stay far below the u32/u64 bounds the matrix caps enforce.
/// CEP:ASSUMES: the counters accumulate over at most kMaxGroebnerPairs matrices of at most kMaxF4MatrixRows x kMaxF4MatrixColumns.
/// CEP:COST: a handful of integer accumulators.
/// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct F4Stats {
    /// CEP:WHAT: The number of reduction matrices built (one per processed pair block).
    /// CEP:WHY: The batch count is the F4-versus-Buchberger structural difference, made visible.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= kMaxGroebnerPairs.
    /// CEP:COST: one u32.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
    /// CEP:SECURITY: none.
    pub matrices: u32,
    /// CEP:WHAT: The peak row count over all matrices.
    /// CEP:WHY: The measured matrix height (bounded by kMaxF4MatrixRows).
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= kMaxF4MatrixRows.
    /// CEP:COST: one u32.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
    /// CEP:SECURITY: none.
    pub max_rows: u32,
    /// CEP:WHAT: The peak column count over all matrices (the symbolic closure's breadth).
    /// CEP:WHY: The measured matrix width (bounded by kMaxF4MatrixColumns).
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= kMaxF4MatrixColumns.
    /// CEP:COST: one u32.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
    /// CEP:SECURITY: none.
    pub max_columns: u32,
    /// CEP:WHAT: The total post-reduction nonzero coefficients over all matrices' delivered rows.
    /// CEP:WHY: The measured density record the reduction-matrix discipline demands.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: accumulated over the delivered pivot rows.
    /// CEP:COST: one u64.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
    /// CEP:SECURITY: none.
    pub total_nonzeros: u64,
    /// CEP:WHAT: The total echelon row operations (normalizations plus eliminations).
    /// CEP:WHY: The measured elimination work.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: accumulated over all matrices.
    /// CEP:COST: one u64.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
    /// CEP:SECURITY: none.
    pub total_row_ops: u64,
}

/// CEP:WHAT: The ideal-membership outcome for one target under the F4 engine: Member with the cofactor vector (target = sum h_i f_i, self-checked) or NotMember with the nonzero normal form modulo the verified basis, both carrying the delivered basis and the run's measurement stats.
/// CEP:WHY: The same certificate package as the Buchberger engine (the checkers are shared verbatim) plus the measurement record; the verdicts agree with the Buchberger engine on every decided instance (the property family's oracle).
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the representation.
/// CEP:ASSUMES: the basis passed the criterion self-check.
/// CEP:COST: the cofactors or the normal form, plus the basis and the stats.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{f4_decides_membership_exactly, f4_refutes_nonmembership_exactly}.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum F4Outcome {
    /// CEP:WHAT: The target lies in the ideal: cofactors[i] satisfies target == sum_i cofactors[i] * generators[i] (expanded and compared before the outcome leaves).
    /// CEP:WHY: The membership witness in the strongest form, replayable by the shared checker.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: cofactors.len() == the generator count.
    /// CEP:COST: one polynomial per generator plus the basis and the stats.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_decides_membership_exactly.
    /// CEP:SECURITY: none.
    Member {
        /// CEP:WHAT: The cofactor vector over the original generators.
        /// CEP:WHY: The expansion is the membership proof.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: the expansion identity (self-checked at build time).
        /// CEP:COST: one polynomial per generator.
        /// CEP:EVIDENCE: property/math_property_test.rs::f4_verdicts_agree_with_buchberger_engine.
        /// CEP:SECURITY: none.
        cofactors: Vec<Polynomial>,
        /// CEP:WHAT: The Groebner basis the decision ran against.
        /// CEP:WHY: Shared with the checker's replay and the cross-engine pin.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: the basis invariant.
        /// CEP:COST: the basis.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_basis_matches_buchberger_ideal.
        /// CEP:SECURITY: none.
        basis: GroebnerBasis,
        /// CEP:WHAT: The run's measurement stats.
        /// CEP:WHY: The ticket's reduction-matrix measurement discipline.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: none.
        /// CEP:COST: the stats.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
        /// CEP:SECURITY: none.
        stats: F4Stats,
    },
    /// CEP:WHAT: The target lies outside the ideal: its normal form modulo the verified basis is nonzero (non-membership is a theorem of the basis, Theorems 8.2 and 8.4).
    /// CEP:WHY: The canonical counter-witness, replayable by the shared checker.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: normal_form is nonzero.
    /// CEP:COST: the normal form plus the basis and the stats.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_refutes_nonmembership_exactly.
    /// CEP:SECURITY: none.
    NotMember {
        /// CEP:WHAT: The nonzero normal form of the target modulo the basis.
        /// CEP:WHY: The canonical non-membership witness.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: nonzero.
        /// CEP:COST: one polynomial.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_refutes_nonmembership_exactly.
        /// CEP:SECURITY: none.
        normal_form: Polynomial,
        /// CEP:WHAT: The Groebner basis the decision ran against.
        /// CEP:WHY: The checker replays the basis verification from it.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: the basis invariant.
        /// CEP:COST: the basis.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_refutes_nonmembership_exactly.
        /// CEP:SECURITY: none.
        basis: GroebnerBasis,
        /// CEP:WHAT: The run's measurement stats.
        /// CEP:WHY: The ticket's reduction-matrix measurement discipline.
        /// CEP:STATUS: complete
        /// CEP:FAILURE: none.
        /// CEP:ASSUMES: none.
        /// CEP:COST: the stats.
        /// CEP:EVIDENCE: unit/cold/math_test.rs::f4_stats_are_recorded_and_deterministic.
        /// CEP:SECURITY: none.
        stats: F4Stats,
    },
}

// CEP:WHAT: One dense matrix row: the coefficients over the block's sorted columns and the provenance cofactor vector over the original generators (the row equals the expansion of this vector, maintained through every row operation).
// CEP:WHY: The echelon reduction's working record; the provenance is what turns a surviving row into a witnessed basis element.
// CEP:STATUS: complete
// CEP:FAILURE: none in the representation.
// CEP:ASSUMES: coeffs.len() == the column count; provenance.len() == the generator count.
// CEP:COST: columns rationals plus one polynomial per generator.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: the caps bound the row count and the column count.
struct MatrixRow {
    coeffs: Vec<Rational>,
    provenance: Vec<Polynomial>,
}

// CEP:WHAT: The graded-lex sort key of one monomial exponent row (total degree, then the lexicographic row).
// CEP:WHY: The column order is the delivered monomial order, descending (pivot-first), expressed as one sortable key.
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: none.
// CEP:COST: one sum plus a tuple compare.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn mono_key(row: &[u32]) -> (u32, Vec<u32>) {
    (row.iter().sum(), row.to_vec())
}

// CEP:WHAT: The total degree of the lcm of two monomials (the slotwise exponent maximum, summed).
// CEP:WHY: The block-selection rule groups pairs by their lcm's total degree; the degree reads directly off the two rows without constructing the lcm (sum of slotwise maxima = the lcm's total degree).
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: both rows have equal length (the shared variable space).
// CEP:COST: one row scan.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn lcm_degree(li: &[u32], lj: &[u32]) -> u32 {
    li.iter().zip(lj.iter()).map(|(x, y)| *x.max(y)).sum()
}

// CEP:WHAT: Builds one block's reduction matrix from the selected pairs: the S-polynomial rows (each carrying the provenance a * C_i - b * C_j per generator), the symbolic-closure fixpoint (every divisor-scaled basis element the needed monomials reach, each carrying its scaled cofactor vector), and the columns (the closure's monomials, descending graded-lex).
// CEP:WHY: Faugere's symbolic preprocessing: the closure adds exactly the rows the S-polynomials' reduction can need, so the echelon reduction computes every S-polynomial's normal form and all their mutual cancellations in one pass - the batch mechanism that distinguishes F4 from Buchberger's pair-at-a-time loop.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::F4MatrixRowCapacity past the row cap (the S-polynomial rows and the closure rows both count); F4MatrixColumnCapacity past the column cap; PolyDegreeExceeded when a closure monomial or an S-polynomial's lcm escapes the degree bound; PolyTermCapacity, RationalOverflow, PolyShapeUnsupported through the polynomial layer.
// CEP:ASSUMES: every pair indexes a nonzero basis element sharing the variable space vars.
// CEP:COST: one S-polynomial per pair, the closure fixpoint (bounded by the caps), and one dense row per matrix row.
// CEP:EVIDENCE: unit/cold/math_test.rs::{f4_decides_membership_exactly, f4_stats_are_recorded_and_deterministic}.
// CEP:SECURITY: the row and column caps are the blowup guards.
fn build_block_matrix(
    vars: u32,
    elements: &[Polynomial],
    gen_cofactors: &[Vec<Polynomial>],
    pairs: &[(usize, usize)],
    row_cap: u32,
    column_cap: u32,
) -> Result<(Vec<MatrixRow>, Vec<Monomial>), MathError> {
    let one = Rational::one();
    // CEP:WHAT: The initial rows: one S-polynomial per selected pair, provenance a * C_i - b * C_j per generator, kept first in pair order.
    // CEP:WHY: The block's reduction targets; the provenance makes each row's ideal membership a carried identity, not a derived claim.
    let mut s_rows: Vec<(Polynomial, Vec<Polynomial>)> = Vec::new();
    let mut needed: BTreeSet<Vec<u32>> = BTreeSet::new();
    for (i, j) in pairs {
        if (s_rows.len() as u32) >= row_cap {
            return Err(MathError::F4MatrixRowCapacity);
        }
        let (s, a, b) = s_polynomial(&elements[*i], &elements[*j])?;
        let mut provenance = Vec::with_capacity(gen_cofactors[*i].len());
        for (ci, cj) in gen_cofactors[*i].iter().zip(gen_cofactors[*j].iter()) {
            let a_scaled = scale_by_monomial(vars, ci, &a, &one)?;
            let b_scaled = scale_by_monomial(vars, cj, &b, &one)?;
            provenance.push(a_scaled.sub(&b_scaled)?);
        }
        for term in s.terms() {
            needed.insert(term.monomial.degrees().to_vec());
        }
        s_rows.push((s, provenance));
    }
    if needed.len() as u32 > column_cap {
        return Err(MathError::F4MatrixColumnCapacity);
    }
    // CEP:WHAT: The symbolic-closure fixpoint: for every needed monomial divisible by a basis leading monomial, the scaled basis element joins as a row carrying its scaled cofactor vector, and its monomials join the needed set; rounds repeat until nothing new appears.
    // CEP:WHY: The fixpoint is what makes the echelon reduction compute the full normal forms; it terminates because every added row's monomials are bounded by the fragment (Dickson's lemma in theory, the caps in practice).
    let mut added: HashSet<(usize, Vec<u32>)> = HashSet::new();
    let mut closure_rows: Vec<(Polynomial, Vec<Polynomial>)> = Vec::new();
    let mut changed = true;
    while changed {
        changed = false;
        for m in needed.clone() {
            let monomial = Monomial::new(vars, &m)?;
            for (jdx, b) in elements.iter().enumerate() {
                let glt = b.terms().last().expect("basis element is nonzero");
                if !monomial_divides(&glt.monomial, &monomial) {
                    continue;
                }
                let multiplier = monomial_divide(&monomial, &glt.monomial)?;
                if !added.insert((jdx, multiplier.degrees().to_vec())) {
                    continue;
                }
                if (s_rows.len() + closure_rows.len()) as u32 >= row_cap {
                    return Err(MathError::F4MatrixRowCapacity);
                }
                let row_poly = scale_by_monomial(vars, b, &multiplier, &one)?;
                let mut provenance = Vec::with_capacity(gen_cofactors.len());
                for c in &gen_cofactors[jdx] {
                    provenance.push(scale_by_monomial(vars, c, &multiplier, &one)?);
                }
                for term in row_poly.terms() {
                    if needed.insert(term.monomial.degrees().to_vec())
                        && needed.len() as u32 > column_cap
                    {
                        return Err(MathError::F4MatrixColumnCapacity);
                    }
                }
                closure_rows.push((row_poly, provenance));
                changed = true;
            }
        }
    }
    // CEP:WHAT: The columns: the closure's monomials in descending graded-lex order (pivot-first).
    // CEP:WHY: The echelon scan runs down this fixed total order, so the reduced rows are the canonical RREF for the block (unique for this column order).
    let mut cols: Vec<Monomial> = Vec::with_capacity(needed.len());
    for m in &needed {
        cols.push(Monomial::new(vars, m)?);
    }
    cols.sort_by_key(|m| core::cmp::Reverse(mono_key(m.degrees())));
    let mut col_index: HashMap<Monomial, usize> = HashMap::new();
    for (k, m) in cols.iter().enumerate() {
        col_index.insert(m.clone(), k);
    }
    // CEP:WHAT: The dense coefficient rows: the S-polynomial rows first (pair order), then the closure rows.
    // CEP:WHY: The echelon input; the row order is part of the deterministic replay.
    let mut dense: Vec<MatrixRow> = Vec::with_capacity(s_rows.len() + closure_rows.len());
    for (poly, provenance) in s_rows.iter().chain(closure_rows.iter()) {
        let mut coeffs = vec![Rational::zero(); cols.len()];
        for term in poly.terms() {
            let k = col_index[&term.monomial];
            coeffs[k] = term.coeff;
        }
        dense.push(MatrixRow {
            coeffs,
            provenance: provenance.clone(),
        });
    }
    Ok((dense, cols))
}

// CEP:WHAT: The echelon reduction to the unique reduced row echelon form over exact rationals: per column in order, the first nonzero row at or after the scan pointer becomes the pivot (swapped into place), is normalized to one (skipped when already one - an exact no-op), and its column is eliminated from every other row, with the provenance vectors carried through each operation.
// CEP:WHY: The batch mechanism: the reduced rows span the same row space as the input (row operations are invertible), so every S-polynomial is an exact combination of the survivors and every survivor's provenance stays an exact containment witness; the fixed scan order and the exact arithmetic make the RREF the canonical one for the block (unique for the fixed column order).
// CEP:STATUS: complete
// CEP:FAILURE: RationalOverflow per arithmetic step (the loud escape); PolyShapeUnsupported through the provenance polynomial operations.
// CEP:ASSUMES: the columns are sorted descending graded-lex; every row's coefficients match the column count.
// CEP:COST: one normalize and one elimination per (pivot column, row) - the measured row_ops.
// CEP:EVIDENCE: unit/cold/math_test.rs::{f4_refutes_nonmembership_exactly, f4_stats_are_recorded_and_deterministic}.
// CEP:SECURITY: the caps bound the work.
fn echelon_reduce(rows: &mut [MatrixRow], col_count: usize) -> Result<(usize, u64), MathError> {
    let mut row_ops = 0u64;
    let mut r = 0usize;
    for c in 0..col_count {
        // CEP:WHAT: The pivot scan: the first row at or after the scan pointer with a nonzero entry in the column.
        // CEP:WHY: The fixed scan order is the determinism contract; the swap keeps the pivot rows contiguous at the front in pivot-column order.
        let mut pivot = None;
        for (k, row) in rows.iter().enumerate().skip(r) {
            if !row.coeffs[c].is_zero() {
                pivot = Some(k);
                break;
            }
        }
        let Some(k) = pivot else {
            continue;
        };
        rows.swap(r, k);
        // CEP:WHAT: The pivot's normalization to one.
        // CEP:WHY: The RREF's unit-pivot form; skipped when the entry is already one (an exact no-op, so the measured row_ops stay honest).
        let inv = Rational::one().div(&rows[r].coeffs[c])?;
        if inv != Rational::one() {
            for coeff in &mut rows[r].coeffs {
                *coeff = coeff.mul(&inv)?;
            }
            for p in &mut rows[r].provenance {
                *p = p.scale(&inv)?;
            }
            row_ops += 1;
        }
        // CEP:WHAT: The column's elimination from every other row, provenance carried along: row_k -= factor * row_r.
        // CEP:WHY: Full RREF (pivot columns vanish everywhere off the pivot); each operation preserves the row space and the provenance identity row == expansion(provenance).
        let pivot_coeffs: Vec<Rational> = rows[r].coeffs.clone();
        let pivot_prov: Vec<Polynomial> = rows[r].provenance.clone();
        for (k, row) in rows.iter_mut().enumerate() {
            if k == r || row.coeffs[c].is_zero() {
                continue;
            }
            let factor = row.coeffs[c];
            for (coeff, pivot_coeff) in row.coeffs.iter_mut().zip(pivot_coeffs.iter()) {
                *coeff = coeff.sub(&pivot_coeff.mul(&factor)?)?;
            }
            for (p, pivot_p) in row.provenance.iter_mut().zip(pivot_prov.iter()) {
                *p = p.sub(&pivot_p.scale(&factor)?)?;
            }
            row_ops += 1;
        }
        r += 1;
    }
    Ok((r, row_ops))
}

/// CEP:WHAT: The F4 ideal-membership decision: builds the Groebner basis of the presented generators through the block loop (each block's matrix reduced, its surviving rows inter-reduced and added with their cofactors), verifies the delivered basis's S-pair criterion in-engine, reduces the target modulo it, and returns the Member arm with self-checked cofactors or the NotMember arm with the nonzero normal form, both carrying the measurement stats.
/// CEP:WHY: The engine entry for the ticket's batch-reduction engine: the decisions agree with the Buchberger engine (the property family's oracle - two independent algorithms over the same core), both outcomes carry the same replayable certificates, and the stats are the measured record the reduction-matrix discipline demands.
/// CEP:STATUS: complete
/// CEP:FAILURE: the block and driver failure family (the budgets, the matrix caps, the polynomial bounds, WitnessInvalid, GroebnerCriterionBreach); PolyShapeUnsupported on variable-space mismatches among the generators and the target.
/// CEP:ASSUMES: every polynomial shares the variable space vars.
/// CEP:COST: the block loop (matrix caps bounded) plus the criterion self-check plus one target reduction plus one expansion self-check on the Member arm; measured as bench CEP-BENCH-0015's math_f4_solve.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{f4_decides_membership_exactly, f4_refutes_nonmembership_exactly, f4_basis_matches_buchberger_ideal}.
/// CEP:SECURITY: the named budgets bound the run loudly.
pub fn f4_solve(
    vars: u32,
    generators: &[Polynomial],
    target: &Polynomial,
) -> Result<F4Outcome, MathError> {
    f4_solve_with_budgets(
        vars,
        generators,
        target,
        kMaxGroebnerPairs,
        kMaxGroebnerBasisSize,
        kMaxGroebnerReductionSteps,
        kMaxF4MatrixRows,
        kMaxF4MatrixColumns,
    )
}

/// CEP:WHAT: The injectable-for-tests F4 decision entry: identical to f4_solve with all five budgets supplied by the caller.
/// CEP:WHY: The budget pins prove the named limits are enforced on the production path (design 20.2): a tiny injected budget stops the run with the exact named error instead of succeeding around it.
/// CEP:STATUS: complete
/// CEP:FAILURE: f4_solve's failure family with the caller's budgets.
/// CEP:ASSUMES: the same variable-space agreement as f4_solve.
/// CEP:COST: f4_solve's cost scaled by the injected budgets.
/// CEP:EVIDENCE: security/phase6_bounds_test.rs::{f4_pair_budget_loud, f4_matrix_row_capacity_loud, f4_matrix_column_capacity_loud}.
/// CEP:SECURITY: the injected budgets are the test surface of the production guards.
#[allow(clippy::too_many_arguments)]
pub fn f4_solve_with_budgets(
    vars: u32,
    generators: &[Polynomial],
    target: &Polynomial,
    pair_budget: u32,
    basis_cap: u32,
    reduction_budget: u32,
    row_cap: u32,
    column_cap: u32,
) -> Result<F4Outcome, MathError> {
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
    let (mut elements, mut gen_cofactors) =
        phase_a_basis(vars, generators, basis_cap, reduction_budget)?;
    let mut stats = F4Stats {
        matrices: 0,
        max_rows: 0,
        max_columns: 0,
        total_nonzeros: 0,
        total_row_ops: 0,
    };
    // CEP:WHAT: The block loop: the FIFO pair queue processed in lcm-degree blocks - each block pops every queued pair sharing the front pair's lcm total degree, builds one reduction matrix, and folds the reduced survivors into the basis.
    // CEP:WHY: Faugere's selection: batching the same-degree pairs is what the matrix mechanism is for; each pair of the final basis is still enqueued exactly once (when its larger index was added), so the loop's exit processes every pair.
    let mut queue: std::collections::VecDeque<(usize, usize)> = std::collections::VecDeque::new();
    for i in 0..elements.len() {
        for j in (i + 1)..elements.len() {
            queue.push_back((i, j));
        }
    }
    let mut pairs_done = 0u32;
    while !queue.is_empty() {
        // CEP:WHAT: The block selection: the front pair's lcm total degree, then every queued pair sharing it (front-to-back, order preserved).
        // CEP:WHY: The fixed degree rule is the determinism contract.
        let (front_i, front_j) = *queue.front().expect("queue nonempty");
        let front_degree = lcm_degree(
            elements[front_i]
                .terms()
                .last()
                .expect("nonzero")
                .monomial
                .degrees(),
            elements[front_j]
                .terms()
                .last()
                .expect("nonzero")
                .monomial
                .degrees(),
        );
        let mut block: Vec<(usize, usize)> = Vec::new();
        while let Some((i, j)) = queue.front() {
            let degree = lcm_degree(
                elements[*i]
                    .terms()
                    .last()
                    .expect("nonzero")
                    .monomial
                    .degrees(),
                elements[*j]
                    .terms()
                    .last()
                    .expect("nonzero")
                    .monomial
                    .degrees(),
            );
            if degree != front_degree {
                break;
            }
            block.push(queue.pop_front().expect("front exists"));
        }
        // CEP:WHAT: The pair budget accounting: every popped pair counts, added element or not, checked before any block work.
        // CEP:WHY: The same budget semantics as the Buchberger driver (the shared denial-of-service guard).
        pairs_done += block.len() as u32;
        if pairs_done > pair_budget {
            return Err(MathError::GroebnerPairBudget);
        }
        let (mut dense, cols) =
            build_block_matrix(vars, &elements, &gen_cofactors, &block, row_cap, column_cap)?;
        stats.matrices += 1;
        stats.max_rows = stats.max_rows.max(dense.len() as u32);
        stats.max_columns = stats.max_columns.max(cols.len() as u32);
        let (pivot_rows, row_ops) = echelon_reduce(&mut dense, cols.len())?;
        stats.total_row_ops += row_ops;
        // CEP:WHAT: The survivors: every pivot row is nonzero after the full RREF; each becomes a polynomial, is inter-reduced against the current basis, and joins with its converted containment cofactors.
        // CEP:WHY: The classical F4 update step; the inter-reduction reuses the shared deterministic reduce, so the additions respect the basis invariant the Buchberger driver maintains.
        for row in dense.into_iter().take(pivot_rows) {
            let mut terms: Vec<Term> = Vec::new();
            for (k, coeff) in row.coeffs.iter().enumerate() {
                if !coeff.is_zero() {
                    terms.push(Term {
                        monomial: cols[k].clone(),
                        coeff: *coeff,
                    });
                }
            }
            stats.total_nonzeros += terms.len() as u64;
            let poly = Polynomial::from_terms(vars, terms)?;
            let (r, h) = reduce(&poly, &elements, reduction_budget)?;
            if r.is_zero() {
                continue;
            }
            if elements.len() as u32 >= basis_cap {
                return Err(MathError::GroebnerBasisCapacity);
            }
            // CEP:WHAT: The containment cofactors of the new element: the row's provenance minus the converted inter-reduction cofactors.
            // CEP:WHY: r = poly - sum h_k b_k and poly = expansion(provenance), so r = expansion(provenance - sum h_k C_k); the expansion self-check pins the identity before the element joins.
            let converted = convert_cofactors(vars, &h, &gen_cofactors)?;
            let mut cofactors: Vec<Polynomial> = Vec::with_capacity(generators.len());
            for (prov, conv) in row.provenance.iter().zip(converted.iter()) {
                cofactors.push(prov.sub(conv)?);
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
    }
    verify_basis_criterion(vars, &elements)?;
    let (r, h) = reduce(target, &elements, reduction_budget)?;
    if r.is_zero() {
        // CEP:WHAT: The Member arm: the cofactor conversion and the expansion self-check.
        // CEP:WHY: The certificate is stated over the original generators; the self-check recomputes the identity through the delivered arithmetic before the outcome leaves.
        let mut cofactors = convert_cofactors(vars, &h, &gen_cofactors)?;
        if gen_cofactors.is_empty() {
            cofactors = vec![Polynomial::zero(vars)?; generators.len()];
        }
        let expanded = expand_combination(vars, &cofactors, generators)?;
        if expanded != *target {
            return Err(MathError::WitnessInvalid);
        }
        Ok(F4Outcome::Member {
            cofactors,
            basis: GroebnerBasis {
                elements,
                generator_cofactors: gen_cofactors,
            },
            stats,
        })
    } else {
        Ok(F4Outcome::NotMember {
            normal_form: r,
            basis: GroebnerBasis {
                elements,
                generator_cofactors: gen_cofactors,
            },
            stats,
        })
    }
}
