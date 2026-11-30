// CEP:FILE: cold/math/simplex.rs
// CEP:WHAT: The two-phase tableau simplex over exact rationals for the linear real fragment (design 28.6 item 12): every variable carried non-negative (the free system variables through the classical x = x+ - x- split, every atom's slack, the strictness auxiliary t of the strict phase), Bland's smallest-index entering and leaving rules for termination, phase 1 minimizing the artificial sum for feasibility, and every refutation extracted as a Farkas certificate over the input atoms - the dual multipliers read off the objective row's slack columns at the phase-1 optimum.
// CEP:WHY: Design 28.6 requires a polynomial-cost decision core beside Fourier-Motzkin's pair explosion (Spec 22 section 4's honest-degradation note names simplex as the alternative) and the witness-model extraction on the Feasible side; the certificate discipline is shared with the delivered checker arm (farkas::verify replays every refutation before it leaves the engine), and the dual reading makes the extraction mechanical: at the phase-1 optimum the objective row's slack coefficients are exactly the non-negative multipliers whose combination contradicts (Theorem 6.1).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete
// CEP:FAILURE: MathError::SimplexPivotBudget past kMaxSimplexPivots (per simplex run); MathError::RationalOverflow when an intermediate escapes the rational component bound; MathError::WitnessInvalid when the engine's own witness or an impossible internal state (an unbounded phase 1, a feasible strict phase at a zero optimum) fails its self-check - loud, never swallowed; MathError::CertificateInvalid if the engine's own certificate failed self-verification. No panic path exists on bounded input.
// CEP:ASSUMES: the system passed LinearSystem::new validation; atom semantics coeffs . x + constant <= 0 (strict: < 0); vars >= 1.
// CEP:COST: one run is O(pivots x nnz) with Bland's scans over sparse rows; the pivot count is bounded by kMaxSimplexPivots; measured as bench CEP-BENCH-0015's math_simplex_solve.
// CEP:EVIDENCE: unit/cold/math_test.rs::{simplex_decides_feasible_with_witness, simplex_refutes_with_certificate, simplex_strict_refutation_through_t_phase}; security/phase6_bounds_test.rs::simplex_pivot_budget_loud; property/math_property_test.rs::{simplex_verdicts_agree_with_fm_oracle, simplex_witnesses_satisfy_their_systems}.
// CEP:SECURITY: the pivot budget is the denial-of-service guard for adversarial degenerate systems; every conclusion is self-verified before it leaves the engine.
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; Bland's smallest-index rules over the fixed column order and the input atom order are total orders over exact values (CEP&CC 38.10).

use core::fmt;

use mapt_config::limits::kMaxSimplexPivots;

use super::farkas::{self, FarkasCertificate};
use super::fourier_motzkin::LinearSystem;
use super::rational::Rational;
use super::MathError;

/// CEP:WHAT: The simplex decision outcome.
/// CEP:WHY: CEP&CC Law 6: the two honest ends of the decision are named - feasible with the witness model the ticket requires, or infeasible with the self-verified Farkas certificate (design 28.6 items 6 and 12).
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the enum; the engine's errors carry the failures.
/// CEP:ASSUMES: the witness has one entry per system variable; the certificate's multipliers address the system's atoms densely.
/// CEP:COST: an enum; the witness is 16 bytes per variable.
/// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_decides_feasible_with_witness.
/// CEP:SECURITY: none.
#[derive(Clone, Debug)]
pub enum SimplexOutcome {
    /// The system is feasible; the witness assigns each system variable an exact rational satisfying every atom (self-checked before this outcome is returned).
    Feasible(Vec<Rational>),
    /// The system is infeasible; the certificate is the non-negative input combination that contradicts (self-verified through farkas::verify before this outcome is returned).
    Infeasible(FarkasCertificate),
}

impl fmt::Display for SimplexOutcome {
    // CEP:WHAT: The outcome's display form for diagnostics.
    // CEP:WHY: CEP-1 diagnostics may format; the form is fixed text plus counts, no value formatting.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: none.
    // CEP:COST: one write call.
    // CEP:EVIDENCE: none (diagnostics only).
    // CEP:SECURITY: none.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimplexOutcome::Feasible(witness) => {
                write!(f, "feasible (witness over {} vars)", witness.len())
            }
            SimplexOutcome::Infeasible(cert) => {
                write!(
                    f,
                    "infeasible (certificate over {} atoms)",
                    cert.multipliers.len()
                )
            }
        }
    }
}

/// CEP:WHAT: Decides feasibility of the linear system over Q: phase 1 on the relaxed system (strict atoms treated non-strict; their refutation is a refutation of the original), and - when strict atoms survive phase 1 - the strict phase over the auxiliary variable t (maximize the minimum strict slack under a unit cap; the ticket's witness extraction).
/// CEP:WHY: Design 28.6 item 12: the general simplex over Bland's rule with the Farkas certificate extraction shared with the delivered checker arm, plus the witness-model extraction for the Feasible side (the gap FM leaves, Spec 22's Known Limitations).
/// CEP:STATUS: complete
/// CEP:FAILURE: see the module FAILURE field (the pivot budget, rational overflow, witness self-checks, and the certificate self-verification gate are all loud).
/// CEP:ASSUMES: the system passed construction validation.
/// CEP:COST: two tableau runs worst case (relaxed phase + strict phase), each bounded by kMaxSimplexPivots pivots of O(nnz) work.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{simplex_decides_feasible_with_witness, simplex_refutes_with_certificate, simplex_strict_refutation_through_t_phase}; property/math_property_test.rs::{simplex_verdicts_agree_with_fm_oracle, simplex_witnesses_satisfy_their_systems}.
/// CEP:SECURITY: every outcome self-verifies before leaving the engine.
pub fn decide(system: &LinearSystem) -> Result<SimplexOutcome, MathError> {
    decide_with_pivot_budget(system, kMaxSimplexPivots)
}

/// CEP:WHAT: The pivot-budget-injectable decision entry (the bounds tests exercise the budget stop at a tiny budget).
/// CEP:WHY: The named budget is a compile-time constant, so the loud budget path must be reachable without constructing a >kMaxSimplexPivots workload; the production entry delegates with the named constant (the injectable-for-tests pattern of CEP-1069's conflict budget).
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::SimplexPivotBudget when either phase exceeds `pivot_budget` pivots; otherwise the decide contract.
/// CEP:ASSUMES: `pivot_budget` >= 1.
/// CEP:COST: identical to decide.
/// CEP:EVIDENCE: security/phase6_bounds_test.rs::simplex_pivot_budget_loud.
/// CEP:SECURITY: the budget is the caller-controlled denial-of-service guard.
pub fn decide_with_pivot_budget(
    system: &LinearSystem,
    pivot_budget: u32,
) -> Result<SimplexOutcome, MathError> {
    let has_strict = system.atoms().iter().any(|atom| atom.strict);
    match relaxed_phase(system, pivot_budget)? {
        RelaxedOutcome::Infeasible(cert) => Ok(SimplexOutcome::Infeasible(cert)),
        RelaxedOutcome::Feasible(witness) => {
            if !has_strict {
                Ok(SimplexOutcome::Feasible(witness))
            } else {
                strict_phase(system, pivot_budget)
            }
        }
    }
}

/// CEP:WHAT: The relaxed phase's result: infeasible with the certificate, or feasible with a witness of the non-strict relaxation.
/// CEP:WHY: The strict atoms are relaxed inside this phase; a refutation of the relaxation is a refutation of the original system (every original model satisfies the relaxed atoms), so the certificate verifies against the ORIGINAL atoms unchanged; a relaxation witness only feeds the strict phase.
/// CEP:STATUS: complete
/// CEP:FAILURE: none beyond the engine's error vocabulary.
/// CEP:ASSUMES: none.
/// CEP:COST: one tableau run.
/// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_refutes_with_certificate.
/// CEP:SECURITY: none.
enum RelaxedOutcome {
    Infeasible(FarkasCertificate),
    Feasible(Vec<Rational>),
}

/// CEP:WHAT: One tableau row: the sparse coefficient entries (ascending, unique columns), the right-hand side, and the basis column isolated on this row.
/// CEP:WHY: The equation form entries . z = rhs with the basic variable's coefficient 1 keeps the pivot algebra mechanical; the sparse form keeps adversarially wide systems inside their nonzero footprint (the dense row count times the column count would be a denial-of-service surface).
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the struct; the engine maintains the invariants.
/// CEP:ASSUMES: entries ascending by column index, coefficients nonzero; the basis column's entry is exactly one.
/// CEP:COST: 16 bytes per nonzero plus the rhs.
/// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_decides_feasible_with_witness.
/// CEP:SECURITY: none.
struct TableRow {
    entries: Vec<(usize, Rational)>,
    rhs: Rational,
}

/// CEP:WHAT: The tableau: the constraint rows, each row's basis column, the objective row's reduced costs (ascending sparse entries), the objective value, and the pivot counter.
/// CEP:WHY: The classical tableau with Bland's rules; the objective row's slack coefficients at the phase-1 optimum are the Farkas multipliers (Theorem 6.1), so the objective row is bookkept with the same pivot discipline as the constraint rows.
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::SimplexPivotBudget past kMaxSimplexPivots; MathError::RationalOverflow per checked operation; MathError::WitnessInvalid on an impossible internal state.
/// CEP:ASSUMES: every column is non-negative (the split makes the free system variables non-negative; the strict auxiliary t is bounded below by zero without changing the strict phase's optimum).
/// CEP:COST: the rows plus the objective row.
/// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_refutes_with_certificate.
/// CEP:SECURITY: none.
struct Tableau {
    rows: Vec<TableRow>,
    basis: Vec<usize>,
    obj: Vec<(usize, Rational)>,
    obj_value: Rational,
    /// CEP:WHAT: The first artificial column's index (the alpha block starts here).
    /// CEP:WHY: The strict phase's entering scan must exclude the artificial columns (a non-basic artificial must stay at zero, so it may never enter post-phase-1); phase 1 admits them.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one load.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_strict_refutation_through_t_phase.
    /// CEP:SECURITY: none.
    alpha_base: usize,
    pivots: u32,
    pivot_budget: u32,
}

impl Tableau {
    // CEP:WHAT: Empties the tableau with the given column count.
    // CEP:WHY: The phase builders append rows, then initialize the objective.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: none.
    // CEP:COST: constant.
    // CEP:EVIDENCE: used by this file.
    // CEP:SECURITY: none.
    fn new(alpha_base: usize, pivot_budget: u32) -> Tableau {
        Tableau {
            rows: Vec::new(),
            basis: Vec::new(),
            obj: Vec::new(),
            obj_value: Rational::zero(),
            alpha_base,
            pivots: 0,
            pivot_budget,
        }
    }

    // CEP:WHAT: Adds one constraint row in equation form (entries . z = rhs) with its basic column (coefficient +1, carried in entries).
    // CEP:WHY: The phase builders translate the atom rows once; the flip for a negative rhs happens there, not here.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails (the callers pre-sorted the entries).
    // CEP:ASSUMES: entries ascending with the basis column's coefficient exactly one; rhs >= 0 for a feasible start.
    // CEP:COST: the row.
    // CEP:EVIDENCE: used by this file.
    // CEP:SECURITY: none.
    fn add_row(&mut self, entries: Vec<(usize, Rational)>, rhs: Rational, basis: usize) {
        self.basis.push(basis);
        self.rows.push(TableRow { entries, rhs });
    }

    // CEP:WHAT: Initializes the objective row for a minimization over the given cost vector: obj = cost - sum_r cost(basis[r]) x row_r, obj_value = sum_r cost(basis[r]) x rhs_r.
    // CEP:WHY: The classical reduced-cost bookkeeping: maintained by the same pivots as the constraint rows, the objective row's entries stay the true reduced costs and its value the true objective, which is exactly what the certificate extraction reads at the phase-1 optimum (Theorem 6.1).
    // CEP:STATUS: complete
    // CEP:FAILURE: MathError::RationalOverflow per checked operation.
    // CEP:ASSUMES: cost ascending by column with nonzero values.
    // CEP:COST: O(rows x nnz) over the nonzero-cost rows only.
    // CEP:EVIDENCE: unit/cold/math_test.rs::simplex_refutes_with_certificate.
    // CEP:SECURITY: none.
    fn init_objective(&mut self, cost: &[(usize, Rational)]) -> Result<(), MathError> {
        self.obj = cost.to_vec();
        self.obj_value = Rational::zero();
        for (row_index, basis_col) in self.basis.iter().enumerate() {
            let row_cost = match cost.binary_search_by(|(col, _)| col.cmp(basis_col)) {
                Ok(position) => cost[position].1,
                Err(_) => continue,
            };
            if row_cost.is_zero() {
                continue;
            }
            let row_entries = self.rows[row_index].entries.clone();
            let row_rhs = self.rows[row_index].rhs;
            self.obj = sub_scaled(&self.obj, &row_entries, &row_cost)?;
            self.obj_value = self.obj_value.add(&row_rhs.mul(&row_cost)?)?;
        }
        Ok(())
    }

    // CEP:WHAT: One pivot on row `pivot_row` and entering column `entering`: normalize the pivot row on its entering coefficient, eliminate the entering column from every other row and the objective row, and record the new basis.
    // CEP:WHY: The engine's unit of work; the sparse merge keeps the cost proportional to the nonzero footprint, and every arithmetic step is checked so a coefficient escape is the loud RationalOverflow.
    // CEP:STATUS: complete
    // CEP:FAILURE: MathError::RationalOverflow per checked operation; MathError::WitnessInvalid when the entering coefficient is zero (an internal-invariant breach - the caller only pivots on nonzero coefficients).
    // CEP:ASSUMES: the entering column is non-basic on all rows except `pivot_row`.
    // CEP:COST: O(nnz(pivot_row) + sum of affected rows' nnz).
    // CEP:EVIDENCE: property/math_property_test.rs::simplex_verdicts_agree_with_fm_oracle.
    // CEP:SECURITY: checked arithmetic throughout.
    fn pivot(&mut self, pivot_row: usize, entering: usize) -> Result<(), MathError> {
        let pivot_coeff = match find_entry(&self.rows[pivot_row].entries, entering) {
            Some(position) => self.rows[pivot_row].entries[position].1,
            None => return Err(MathError::WitnessInvalid),
        };
        let pivot_rhs = self.rows[pivot_row].rhs;
        // CEP:NOTE: normalize by scaling with 1/pivot_coeff (division through
        // the entering coefficient); the pivot row's entering entry becomes
        // exactly one.
        let inverse = Rational::one().div(&pivot_coeff)?;
        let normalized_entries = scale_entries(&self.rows[pivot_row].entries, &inverse)?;
        let normalized_rhs = pivot_rhs.mul(&inverse)?;
        debug_assert!(find_entry(&normalized_entries, entering)
            .map(|position| normalized_entries[position].1 == Rational::one())
            .unwrap_or(false));
        self.rows[pivot_row] = TableRow {
            entries: normalized_entries,
            rhs: normalized_rhs,
        };
        let pivot_entries = self.rows[pivot_row].entries.clone();
        let pivot_rhs = self.rows[pivot_row].rhs;
        for row_index in 0..self.rows.len() {
            if row_index == pivot_row {
                continue;
            }
            let coeff = match find_entry(&self.rows[row_index].entries, entering) {
                Some(position) => self.rows[row_index].entries[position].1,
                None => continue,
            };
            if coeff.is_zero() {
                continue;
            }
            let entries = self.rows[row_index].entries.clone();
            let rhs = self.rows[row_index].rhs;
            self.rows[row_index] = TableRow {
                entries: sub_scaled(&entries, &pivot_entries, &coeff)?,
                rhs: rhs.sub(&pivot_rhs.mul(&coeff)?)?,
            };
        }
        let obj_coeff = match find_entry(&self.obj, entering) {
            Some(position) => self.obj[position].1,
            None => Rational::zero(),
        };
        if !obj_coeff.is_zero() {
            self.obj = sub_scaled(&self.obj, &pivot_entries, &obj_coeff)?;
            // CEP:NOTE: the objective value moves by rc_e x delta (the
            // entering variable's new basic value), so the sign is ADD here:
            // a negative reduced cost with a positive delta lowers the
            // minimum, which is the improving direction.
            self.obj_value = self.obj_value.add(&pivot_rhs.mul(&obj_coeff)?)?;
        }
        self.basis[pivot_row] = entering;
        self.pivots += 1;
        if self.pivots > self.pivot_budget {
            return Err(MathError::SimplexPivotBudget);
        }
        Ok(())
    }

    // CEP:WHAT: Runs Bland's rule to the optimum: entering = the smallest column index with a negative reduced cost (artificial columns excluded past alpha_base's caller-controlled scan), leaving = the minimum ratio rhs / coefficient over rows with a positive entering coefficient, ties by the smallest basis column.
    // CEP:WHY: Bland's smallest-index rules are the classical anti-cycling discipline (finite termination over exact rationals, Spec 22 section 6); the smallest-index scan over the sorted objective entries and the tie rule are total orders, so the run is deterministic.
    // CEP:STATUS: complete
    // CEP:FAILURE: MathError::SimplexPivotBudget past kMaxSimplexPivots (the pivot method's counter); MathError::RationalOverflow; MathError::WitnessInvalid when no row blocks an improving direction (an internal-invariant breach: every tableau this engine builds is bounded below, so an unblocked improving column cannot exist).
    // CEP:ASSUMES: the objective was initialized; every column is bounded below by zero.
    // CEP:COST: O(pivots x (nnz(obj) + rows x log(nnz))).
    // CEP:EVIDENCE: security/phase6_bounds_test.rs::simplex_pivot_budget_loud.
    // CEP:SECURITY: the pivot budget bounds the loop.
    fn optimize(&mut self) -> Result<(), MathError> {
        loop {
            let entering = match self.entering_candidate()? {
                Some(column) => column,
                None => return Ok(()),
            };
            let leaving = self.leaving_row(entering)?;
            let pivot_row = match leaving {
                Some(row) => row,
                None => return Err(MathError::WitnessInvalid),
            };
            self.pivot(pivot_row, entering)?;
        }
    }

    // CEP:WHAT: The entering candidate: the smallest column index whose objective entry is negative, skipping the artificial block (index >= alpha_base).
    // CEP:WHY: Bland's entering rule; the artificial exclusion is the strict phase's soundness requirement (a non-basic artificial must stay zero).
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails (a sign read over the sorted objective entries).
    // CEP:ASSUMES: the objective entries are ascending.
    // CEP:COST: O(nnz(obj)).
    // CEP:EVIDENCE: used by this file.
    // CEP:SECURITY: none.
    fn entering_candidate(&self) -> Result<Option<usize>, MathError> {
        for (column, value) in &self.obj {
            if *column >= self.alpha_base {
                continue;
            }
            if value.is_negative() {
                return Ok(Some(*column));
            }
        }
        Ok(None)
    }

    // CEP:WHAT: The leaving row: over rows with a positive entering coefficient, the minimum ratio rhs / coefficient; ties resolved by the smallest basis column index (Bland's leaving rule).
    // CEP:WHY: The ratio test keeps every basic variable at or above zero (all columns are non-negative), and the tie rule is the anti-cycling half of Bland's theorem.
    // CEP:STATUS: complete
    // CEP:FAILURE: MathError::RationalOverflow per ratio division; None when no row blocks (the caller treats that as an internal-invariant breach).
    // CEP:ASSUMES: the entering column exists in the tableau.
    // CEP:COST: O(rows x log(nnz)).
    // CEP:EVIDENCE: used by this file.
    // CEP:SECURITY: none.
    fn leaving_row(&self, entering: usize) -> Result<Option<usize>, MathError> {
        let mut best: Option<(Rational, usize, usize)> = None;
        for (row_index, row) in self.rows.iter().enumerate() {
            let coeff = match find_entry(&row.entries, entering) {
                Some(position) => row.entries[position].1,
                None => continue,
            };
            if !coeff.is_positive() {
                continue;
            }
            let ratio = row.rhs.div(&coeff)?;
            let basis_col = self.basis[row_index];
            let better = match &best {
                None => true,
                Some((best_ratio, best_basis, _)) => {
                    ratio_lt(&ratio, best_ratio)
                        || (ratio == *best_ratio && basis_col < *best_basis)
                }
            };
            if better {
                best = Some((ratio, basis_col, row_index));
            }
        }
        Ok(best.map(|(_, _, row_index)| row_index))
    }

    // CEP:WHAT: The current value of one column: its basic row's right-hand side, or zero for a non-basic column.
    // CEP:WHY: The witness extraction reads the system variables' values this way (non-basic at zero, basic at the row's rhs).
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: none.
    // CEP:COST: O(rows) per read (the witness extraction reads few columns; a full-value pass uses values_of).
    // CEP:EVIDENCE: unit/cold/math_test.rs::simplex_decides_feasible_with_witness.
    // CEP:SECURITY: none.
    fn value_of(&self, column: usize) -> Rational {
        for (row_index, basis_col) in self.basis.iter().enumerate() {
            if *basis_col == column {
                return self.rows[row_index].rhs;
            }
        }
        Rational::zero()
    }

    // CEP:WHAT: The objective row's coefficient on one column (zero when absent).
    // CEP:WHY: The certificate extraction reads the slack columns' reduced costs this way.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: none.
    // CEP:COST: O(log nnz(obj)).
    // CEP:EVIDENCE: unit/cold/math_test.rs::simplex_refutes_with_certificate.
    // CEP:SECURITY: none.
    fn obj_coeff(&self, column: usize) -> Rational {
        match find_entry(&self.obj, column) {
            Some(position) => self.obj[position].1,
            None => Rational::zero(),
        }
    }
}

// CEP:WHAT: The relaxed phase: builds the tableau over the non-strict relaxation of the system (one slack per atom, flipped rows carried by an artificial), runs phase 1 to the optimum, and reports the refutation certificate or the relaxation witness.
// CEP:WHY: A refutation of the relaxation is a refutation of the original system (every original model satisfies the relaxed atoms), so the certificate - the objective row's slack coefficients at the phase-1 optimum, Theorem 6.1 - verifies against the ORIGINAL atoms; a relaxation witness feeds the strict phase.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::SimplexPivotBudget, MathError::RationalOverflow, MathError::WitnessInvalid, MathError::CertificateInvalid per the module contract; the certificate self-verifies before the Infeasible outcome is built.
// CEP:ASSUMES: the system passed construction validation.
// CEP:COST: one tableau run bounded by kMaxSimplexPivots.
// CEP:EVIDENCE: unit/cold/math_test.rs::{simplex_refutes_with_certificate, simplex_decides_feasible_with_witness}.
// CEP:SECURITY: the certificate self-verification is the trust gate.
fn relaxed_phase(system: &LinearSystem, pivot_budget: u32) -> Result<RelaxedOutcome, MathError> {
    let vars = system.var_count() as usize;
    let atoms = system.atoms();
    // CEP:WHAT: The column layout: x+ at 0..vars, x- at vars..2*vars, slack of
    // atom j at 2*vars + j, artificial of row i at 2*vars + atoms + i.
    // CEP:WHY: The fixed layout gives Bland's rule its total column order and
    // the certificate extraction its atom indexing (slack j <-> atom j).
    let slack_base = 2 * vars;
    let alpha_base = slack_base + atoms.len();
    let mut tableau = Tableau::new(alpha_base, pivot_budget);
    for (index, atom) in atoms.iter().enumerate() {
        // CEP:NOTE: the entries are built in two ascending runs (the x+ block
        // then the x- block) so the sparse invariant holds by construction.
        let mut entries: Vec<(usize, Rational)> = Vec::with_capacity(vars + 2);
        for (slot, coeff) in atom.coeffs.iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            entries.push((slot, *coeff));
        }
        for (slot, coeff) in atom.coeffs.iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            entries.push((vars + slot, coeff.neg()?));
        }
        entries.push((slack_base + index, Rational::one()));
        let rhs = atom.constant.neg()?;
        if rhs.is_negative() {
            // CEP:WHAT: The flipped row with its artificial basic.
            // CEP:WHY: Every basic variable must start at a non-negative value; the flip keeps the equation and the artificial lifts the row's start into the feasible cone.
            let mut flipped: Vec<(usize, Rational)> = entries
                .iter()
                .map(|(column, value)| Ok((*column, value.neg()?)))
                .collect::<Result<Vec<_>, MathError>>()?;
            flipped.push((alpha_base + index, Rational::one()));
            let flipped_rhs = rhs.neg()?;
            tableau.add_row(flipped, flipped_rhs, alpha_base + index);
        } else {
            tableau.add_row(entries, rhs, slack_base + index);
        }
    }
    // CEP:WHAT: The phase-1 objective: minimize the artificial sum (cost one on every artificial column).
    // CEP:WHY: The artificials start basic at their rows' right-hand sides; the minimum of their sum is zero exactly when the relaxed system is feasible (every artificial can be driven to zero iff a non-negative slack solution exists).
    let cost: Vec<(usize, Rational)> = (0..atoms.len())
        .map(|index| (alpha_base + index, Rational::one()))
        .collect();
    tableau.init_objective(&cost)?;
    tableau.optimize()?;
    if tableau.obj_value.is_positive() {
        // CEP:WHAT: The phase-1 refutation: the objective row's slack coefficients are the Farkas multipliers; the constant side is the objective value itself.
        // CEP:WHY: Theorem 6.1: at the optimum the reduced costs are non-negative (Bland stopped), the split columns' paired reductions force the combination's variable part to zero, and strong duality puts sum lambda_j c_j at the objective value > 0 - the checker recomputes all of it from the certificate alone, so any bookkeeping defect surfaces as a loud rejection, never a false refutation.
        let multipliers: Vec<Rational> = (0..atoms.len())
            .map(|index| tableau.obj_coeff(slack_base + index))
            .collect();
        let cert = FarkasCertificate { multipliers };
        farkas::verify(system, &cert)?;
        return Ok(RelaxedOutcome::Infeasible(cert));
    }
    if !tableau.obj_value.is_zero() {
        // CEP:WHAT: A negative phase-1 objective is impossible (the artificial sum is bounded below by zero).
        // CEP:WHY: The loud internal-error vocabulary: a bookkeeping defect must stop the engine, not produce a pretended decision.
        return Err(MathError::WitnessInvalid);
    }
    cleanup_artificials(&mut tableau)?;
    let witness = extract_witness(&tableau, vars)?;
    check_witness(system, &witness, false)?;
    Ok(RelaxedOutcome::Feasible(witness))
}

// CEP:WHAT: Drives every remaining basic artificial out of the basis after a zero phase 1: pivot the row on any non-basic non-artificial column with a nonzero coefficient, or confirm the row is the trivial identity 0 = 0.
// CEP:WHY: Phase 2 and the witness extraction need a basis over real columns; a degenerate artificial (value zero) leaves through a zero-value pivot that cannot move any other row's value, and an all-zero row asserts nothing.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::WitnessInvalid when an all-zero row's right-hand side is nonzero (an impossible state at a zero objective); MathError::SimplexPivotBudget and MathError::RationalOverflow per pivot.
// CEP:ASSUMES: the phase-1 optimum value is zero.
// CEP:COST: O(rows x row-scan) worst case.
// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_decides_feasible_with_witness.
// CEP:SECURITY: none.
fn cleanup_artificials(tableau: &mut Tableau) -> Result<(), MathError> {
    for row_index in 0..tableau.rows.len() {
        if tableau.basis[row_index] < tableau.alpha_base {
            continue;
        }
        // CEP:WHAT: The pivot-out scan: the smallest non-artificial column with a nonzero coefficient that is non-basic elsewhere.
        // CEP:WHY: The smallest-index choice keeps the cleanup deterministic (CEP&CC 38.10).
        let mut target: Option<usize> = None;
        for (column, value) in &tableau.rows[row_index].entries {
            if *column >= tableau.alpha_base {
                break;
            }
            if value.is_zero() {
                continue;
            }
            if tableau.basis.iter().any(|basis| basis == column) {
                continue;
            }
            target = Some(*column);
            break;
        }
        match target {
            Some(column) => tableau.pivot(row_index, column)?,
            None => {
                if !tableau.rows[row_index].rhs.is_zero() {
                    return Err(MathError::WitnessInvalid);
                }
            }
        }
    }
    Ok(())
}

// CEP:WHAT: Extracts the witness vector over the system variables: x_k = value(x+_k) - value(x-_k), with non-basic columns at zero.
// CEP:WHY: The split's semantics: the tableau's non-negative columns reconstruct the free variable's signed value; this is the ticket's witness-model extraction for the Feasible side.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow on the checked subtraction per variable.
// CEP:ASSUMES: the tableau reached a feasible optimum with no basic artificial carrying value.
// CEP:COST: O(vars x rows) reads (the split columns are scanned rowwise through the basis index).
// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_decides_feasible_with_witness.
// CEP:SECURITY: the caller self-checks the witness against every atom.
fn extract_witness(tableau: &Tableau, vars: usize) -> Result<Vec<Rational>, MathError> {
    let mut witness = Vec::with_capacity(vars);
    for slot in 0..vars {
        let positive = tableau.value_of(slot);
        let negative = tableau.value_of(vars + slot);
        witness.push(positive.sub(&negative)?);
    }
    Ok(witness)
}

// CEP:WHAT: The witness self-check: every atom's affine form evaluated at the witness satisfies <= 0, or < 0 for strict atoms when `strict_required`.
// CEP:WHY: Design 28.6's verified-simplifier discipline applies to the Feasible side too: a witness that violates any atom is an internal-invariant breach and stops the engine loudly instead of leaving it.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::WitnessInvalid on any violated atom; MathError::RationalOverflow per evaluation.
// CEP:ASSUMES: the witness has one entry per system variable.
// CEP:COST: O(atoms x vars) checked products.
// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_decides_feasible_with_witness (the check runs on that production path).
// CEP:SECURITY: the self-check is the Feasible side's trust gate.
fn check_witness(
    system: &LinearSystem,
    witness: &[Rational],
    strict_required: bool,
) -> Result<(), MathError> {
    if witness.len() != system.var_count() as usize {
        return Err(MathError::WitnessInvalid);
    }
    for atom in system.atoms() {
        let mut sum = atom.constant;
        for (slot, coeff) in atom.coeffs.iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            sum = sum.add(&coeff.mul(&witness[slot])?)?;
        }
        let satisfied = if strict_required && atom.strict {
            sum.is_negative()
        } else {
            !sum.is_positive()
        };
        if !satisfied {
            return Err(MathError::WitnessInvalid);
        }
    }
    Ok(())
}

// CEP:WHAT: The strict phase: over the strict atoms' demands it builds the auxiliary LP (maximize t subject to every relaxed atom and every strict row a_i . x + t <= -c_i, capped at t <= 1), runs its phase 1 (feasible by construction: the relaxed witness sits at t = 0), then phase 2 over min(-t).
// CEP:WHY: The strict atoms' feasibility question is exactly the optimum of the capped max-min LP: an optimum above zero hands out a witness whose every strict atom holds strictly; an optimum at zero proves no point satisfies all strict atoms, and the phase-2 dual multipliers (the objective row's slack coefficients, strict rows included) form the Farkas certificate with zero constant side and unit strict weight (Theorem 6.2). The unit cap only excludes an unbounded optimum - it never changes whether the maximum exceeds zero, because t = 0 is always feasible.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::WitnessInvalid on an impossible phase-1 or phase-2 state; MathError::SimplexPivotBudget, MathError::RationalOverflow, MathError::CertificateInvalid per the module contract; the certificate self-verifies before the Infeasible outcome is built and the witness self-checks against the FULL system (strictness included) before Feasible.
// CEP:ASSUMES: the relaxed phase reported feasible (the caller's contract); the system contains at least one strict atom.
// CEP:COST: one tableau run (phase 1 + phase 2) bounded by kMaxSimplexPivots.
// CEP:EVIDENCE: unit/cold/math_test.rs::simplex_strict_refutation_through_t_phase.
// CEP:SECURITY: every outcome self-verifies before leaving the engine.
fn strict_phase(system: &LinearSystem, pivot_budget: u32) -> Result<SimplexOutcome, MathError> {
    let vars = system.var_count() as usize;
    let atoms = system.atoms();
    let strict_ranks: Vec<usize> = (0..atoms.len())
        .filter(|index| atoms[*index].strict)
        .collect();
    let slack_base = 2 * vars;
    let strict_slack_base = slack_base + atoms.len();
    let cap_slack = strict_slack_base + strict_ranks.len();
    let t_column = cap_slack + 1;
    let row_count = atoms.len() + strict_ranks.len() + 1;
    let alpha_base = t_column + 1;
    let mut tableau = Tableau::new(alpha_base, pivot_budget);
    // CEP:WHAT: The relaxed rows (one per atom, the relaxed phase's construction) plus the strict rows (a_i . x + t + s'_i = -c_i) plus the cap row (t + s_cap = 1).
    // CEP:WHY: The LP encodes the full relaxed system (so its feasible set is exactly the relaxation's), the strict demand (t below every strict slack), and the cap that bounds phase 2's objective.
    for (index, atom) in atoms.iter().enumerate() {
        // CEP:NOTE: the entries are built in two ascending runs (the x+ block
        // then the x- block) so the sparse invariant holds by construction.
        let mut entries: Vec<(usize, Rational)> = Vec::with_capacity(vars + 2);
        for (slot, coeff) in atom.coeffs.iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            entries.push((slot, *coeff));
        }
        for (slot, coeff) in atom.coeffs.iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            entries.push((vars + slot, coeff.neg()?));
        }
        entries.push((slack_base + index, Rational::one()));
        let rhs = atom.constant.neg()?;
        if rhs.is_negative() {
            let mut flipped: Vec<(usize, Rational)> = entries
                .iter()
                .map(|(column, value)| Ok((*column, value.neg()?)))
                .collect::<Result<Vec<_>, MathError>>()?;
            flipped.push((alpha_base + index, Rational::one()));
            let flipped_rhs = rhs.neg()?;
            tableau.add_row(flipped, flipped_rhs, alpha_base + index);
        } else {
            tableau.add_row(entries, rhs, slack_base + index);
        }
    }
    for (rank, atom_index) in strict_ranks.iter().enumerate() {
        let atom = &atoms[*atom_index];
        let row_index = atoms.len() + rank;
        let mut entries: Vec<(usize, Rational)> = Vec::with_capacity(vars + 3);
        for (slot, coeff) in atom.coeffs.iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            entries.push((slot, *coeff));
        }
        for (slot, coeff) in atom.coeffs.iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            entries.push((vars + slot, coeff.neg()?));
        }
        entries.push((strict_slack_base + rank, Rational::one()));
        entries.push((t_column, Rational::one()));
        let rhs = atom.constant.neg()?;
        if rhs.is_negative() {
            let mut flipped: Vec<(usize, Rational)> = entries
                .iter()
                .map(|(column, value)| Ok((*column, value.neg()?)))
                .collect::<Result<Vec<_>, MathError>>()?;
            flipped.push((alpha_base + row_index, Rational::one()));
            let flipped_rhs = rhs.neg()?;
            tableau.add_row(flipped, flipped_rhs, alpha_base + row_index);
        } else {
            tableau.add_row(entries, rhs, strict_slack_base + rank);
        }
    }
    // CEP:WHAT: The cap row (t + s_cap = 1, s_cap basic at one).
    // CEP:WHY: The cap excludes an unbounded strict phase without changing its decision: t = 0 is feasible, so max t >= 0, and the cap only clips the optimum from above at one - an optimum that reaches the cap is > 0 either way, which is the Feasible side.
    tableau.add_row(
        vec![(cap_slack, Rational::one()), (t_column, Rational::one())],
        Rational::one(),
        cap_slack,
    );
    // CEP:WHAT: Phase 1 (minimize the artificial sum), guaranteed to land at zero.
    // CEP:WHY: The relaxed witness (t = 0, its slacks, the cap slack at one) is a feasible point of this LP, so the minimum cannot be positive; a nonzero optimum is an internal-invariant breach.
    let cost: Vec<(usize, Rational)> = (0..row_count)
        .map(|index| (alpha_base + index, Rational::one()))
        .collect();
    tableau.init_objective(&cost)?;
    tableau.optimize()?;
    if !tableau.obj_value.is_zero() {
        return Err(MathError::WitnessInvalid);
    }
    cleanup_artificials(&mut tableau)?;
    // CEP:WHAT: Phase 2: minimize -t (cost minus one on the auxiliary column).
    // CEP:WHY: The strict decision reads the optimum: a negative objective value means t reached a positive maximum (every strict atom strictly satisfied at the witness), a zero value means the strict demands are unsatisfiable and the dual multipliers certify it.
    tableau.init_objective(&[(t_column, Rational::from_int(-1)?)])?;
    tableau.optimize()?;
    if tableau.obj_value.is_negative() {
        let witness = extract_witness(&tableau, vars)?;
        check_witness(system, &witness, true)?;
        return Ok(SimplexOutcome::Feasible(witness));
    }
    if !tableau.obj_value.is_zero() {
        // CEP:WHAT: A positive min(-t) is impossible (t = 0 is feasible, so the minimum is at most zero).
        // CEP:WHY: The loud internal-error vocabulary for a bookkeeping defect.
        return Err(MathError::WitnessInvalid);
    }
    // CEP:WHAT: The strict-phase refutation: the objective row's slack coefficients over the relaxed rows and the strict rows, summed per atom.
    // CEP:WHY: Theorem 6.2: at the zero optimum the combination of relaxed and strict rows has a zero variable part (the split columns' paired reductions), zero constant side (the dual value), and unit strict weight (the t column's reduced cost); the cap row's slack carries no weight (it is basic at one past the zero optimum). The checker recomputes every part from the certificate alone.
    let mut multipliers: Vec<Rational> = (0..atoms.len())
        .map(|index| tableau.obj_coeff(slack_base + index))
        .collect();
    for (rank, atom_index) in strict_ranks.iter().enumerate() {
        let strict_weight = tableau.obj_coeff(strict_slack_base + rank);
        multipliers[*atom_index] = multipliers[*atom_index].add(&strict_weight)?;
    }
    let cert = FarkasCertificate { multipliers };
    farkas::verify(system, &cert)?;
    Ok(SimplexOutcome::Infeasible(cert))
}

// CEP:WHAT: Locates one column's position in an ascending sparse entry list.
// CEP:WHY: The pivot algebra and the certificate extraction read single columns this way.
// CEP:STATUS: complete
// CEP:FAILURE: none.
// CEP:ASSUMES: the entries are ascending and column-unique.
// CEP:COST: O(log nnz).
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn find_entry(entries: &[(usize, Rational)], column: usize) -> Option<usize> {
    entries
        .binary_search_by(|(existing, _)| existing.cmp(&column))
        .ok()
}

// CEP:WHAT: Scales an ascending sparse entry list by one rational factor.
// CEP:WHY: The pivot's row normalization and the negative-split construction.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per checked product.
// CEP:ASSUMES: the entries are ascending.
// CEP:COST: O(nnz).
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn scale_entries(
    entries: &[(usize, Rational)],
    factor: &Rational,
) -> Result<Vec<(usize, Rational)>, MathError> {
    entries
        .iter()
        .map(|(column, value)| Ok((*column, value.mul(factor)?)))
        .collect()
}

// CEP:WHAT: Subtracts factor x pivot_entries from entries, merging by column and dropping zero results.
// CEP:WHY: The pivot's elimination step over sparse rows; zero dropping keeps the footprint honest.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per checked product and difference.
// CEP:ASSUMES: both lists ascending and column-unique.
// CEP:COST: O(nnz(entries) + nnz(pivot_entries)).
// CEP:EVIDENCE: property/math_property_test.rs::simplex_verdicts_agree_with_fm_oracle.
// CEP:SECURITY: checked arithmetic throughout.
fn sub_scaled(
    entries: &[(usize, Rational)],
    pivot_entries: &[(usize, Rational)],
    factor: &Rational,
) -> Result<Vec<(usize, Rational)>, MathError> {
    let mut merged = Vec::with_capacity(entries.len() + pivot_entries.len());
    let mut cursor = 0;
    for (column, value) in entries {
        while cursor < pivot_entries.len() && pivot_entries[cursor].0 < *column {
            // CEP:NOTE: a pivot column absent from `entries` still subtracts
            // from its implicit zero: the difference carries a negative entry.
            let product = pivot_entries[cursor].1.mul(factor)?;
            let diff = product.neg()?;
            if !diff.is_zero() {
                merged.push((pivot_entries[cursor].0, diff));
            }
            cursor += 1;
        }
        let subtracted = if cursor < pivot_entries.len() && pivot_entries[cursor].0 == *column {
            let product = pivot_entries[cursor].1.mul(factor)?;
            cursor += 1;
            value.sub(&product)?
        } else {
            *value
        };
        if !subtracted.is_zero() {
            merged.push((*column, subtracted));
        }
    }
    while cursor < pivot_entries.len() {
        let product = pivot_entries[cursor].1.mul(factor)?;
        let diff = product.neg()?;
        if !diff.is_zero() {
            merged.push((pivot_entries[cursor].0, diff));
        }
        cursor += 1;
    }
    Ok(merged)
}

// CEP:WHAT: The exact less-than over two rationals by cross-multiplication (the engine-side comparisons; the Rational type exposes the components).
// CEP:WHY: The ratio test's tie handling and Bland's leaving rule need exact comparisons over i128-safe cross products (positive denominators make the comparison direction stable).
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: both denominators positive (the Rational invariant).
// CEP:COST: two i128 multiplies.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn ratio_lt(a: &Rational, b: &Rational) -> bool {
    (a.numerator() as i128) * (b.denominator() as i128)
        < (b.numerator() as i128) * (a.denominator() as i128)
}
