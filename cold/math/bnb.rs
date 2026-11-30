// CEP:FILE: cold/math/bnb.rs
// CEP:WHAT: Branch-and-bound over the integer fragment (design 28.6 item 13): the linear relaxation of each node's system is decided by the simplex engine (Spec 22 section 6), bound-tightening rounds of interval propagation run between the simplex calls with integer-rounded bounds, the branching variable is the witness value with the largest fractional part (ties by the smallest variable index), and the node budget kMaxBnbNodes bounds the tree.
// CEP:WHY: Design 28.6 requires the integer fragment to be decided beside the real fragment with the same certificate discipline: every pruned node's infeasibility was already self-verified by the simplex engine (its Farkas certificate replayed through the delivered checker arm or refuted by the sound box argument), the Feasible side returns the integral witness the ticket requires, and the honest budget stop keeps adversarial unbounded domains loud instead of endless.
// CEP:CLASS: CEP-1
// CEP:STATUS: complete
// CEP:FAILURE: MathError::BnbNodeBudget past kMaxBnbNodes (every node pop counts); MathError::LinearAtomCapacity when a branch atom escapes kMaxLinearAtoms (the loud propagation through LinearSystem::new); MathError::SimplexPivotBudget, MathError::RationalOverflow, MathError::WitnessInvalid propagate from the simplex engine; no panic path exists on bounded input.
// CEP:ASSUMES: the system passed LinearSystem::new validation; atom semantics coeffs . x + constant <= 0 (strict: < 0); every variable ranges over the integers (the LIA fragment).
// CEP:COST: O(nodes x (tightening + one simplex run)); measured as bench CEP-BENCH-0015's math_bnb_solve.
// CEP:EVIDENCE: unit/cold/math_test.rs::{bnb_decides_integral_system, bnb_refutes_integer_infeasible, bnb_tighten_rounds_exercised}; security/phase6_bounds_test.rs::bnb_node_budget_loud; property/math_property_test.rs::{bnb_verdicts_agree_with_enumeration_oracle, bnb_witnesses_are_integral_and_satisfy_their_systems}.
// CEP:SECURITY: the node budget is the denial-of-service guard for unbounded integer domains; every leaf refutation is self-verified before the tree reports exhaustion.
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; the depth-first stack order, the fixpoint tightening scan, and the largest-fraction branching rule with its smallest-index tie rule are total orders over exact values (CEP&CC 38.10).

use core::fmt;

use mapt_config::limits::{kMaxBnbNodes, kMaxBnbTightenRounds};

use super::fourier_motzkin::{LinearAtom, LinearSystem};
use super::rational::Rational;
use super::simplex::{self, SimplexOutcome};
use super::MathError;

/// CEP:WHAT: The branch-and-bound decision outcome.
/// CEP:WHY: CEP&CC Law 6: the Feasible side carries the integral witness; the Infeasible side reports the exhausted tree whose every leaf was refuted by a self-verified argument (a simplex Farkas certificate or the box argument) - integer infeasibility's witness is the branch tree itself, not a single Farkas vector (Spec 22 section 7's honest scoping).
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the enum; the engine's errors carry the failures.
/// CEP:ASSUMES: the witness has one integral entry per system variable.
/// CEP:COST: an enum; the witness is 16 bytes per variable.
/// CEP:EVIDENCE: unit/cold/math_test.rs::bnb_decides_integral_system.
/// CEP:SECURITY: none.
#[derive(Clone, Debug)]
pub enum BnbOutcome {
    /// The system has an integer solution; the witness assigns every variable an integral rational satisfying every atom (self-checked before this outcome is returned).
    Feasible(Vec<Rational>),
    /// The tree exhausted: every leaf was refuted (counted in the field), so the system has no integer solution.
    Infeasible {
        /// The number of refuted leaves (simplex-refuted or box-refuted) the exhausted tree collected.
        refuted_leaves: u32,
    },
}

impl fmt::Display for BnbOutcome {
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
            BnbOutcome::Feasible(witness) => {
                write!(f, "feasible (integral witness over {} vars)", witness.len())
            }
            BnbOutcome::Infeasible { refuted_leaves } => {
                write!(f, "infeasible ({} refuted leaves)", refuted_leaves)
            }
        }
    }
}

/// CEP:WHAT: Decides integer feasibility of the linear system: depth-first branch-and-bound over the linear relaxations, with bound tightening between the simplex calls.
/// CEP:WHY: Design 28.6 item 13: the integer fragment beside the real fragment, the branch variable chosen by the largest fractional part, tightening rounds between simplex calls, and the named node budget.
/// CEP:STATUS: complete
/// CEP:FAILURE: see the module FAILURE field; every node's simplex outcome is already self-verified (certificate) or self-checked (witness) by the simplex engine, and this engine adds the integrality check on the witness before any Feasible outcome leaves.
/// CEP:ASSUMES: the system passed construction validation.
/// CEP:COST: O(nodes x (tightening + simplex run)) with nodes bounded by kMaxBnbNodes.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{bnb_decides_integral_system, bnb_refutes_integer_infeasible}; property/math_property_test.rs::{bnb_verdicts_agree_with_enumeration_oracle, bnb_witnesses_are_integral_and_satisfy_their_systems}.
/// CEP:SECURITY: the node budget bounds the tree; the integrality self-check gates the Feasible side.
pub fn decide(system: &LinearSystem) -> Result<BnbOutcome, MathError> {
    decide_with_node_budget(system, kMaxBnbNodes)
}

/// CEP:WHAT: The node-budget-injectable decision entry (the bounds tests exercise the budget stop at a tiny budget).
/// CEP:WHY: The named budget is a compile-time constant, so the loud budget path must be reachable without a >kMaxBnbNodes workload; the production entry delegates with the named constant (the injectable-for-tests pattern of CEP-1069's conflict budget).
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::BnbNodeBudget past `node_budget` node pops; otherwise the decide contract.
/// CEP:ASSUMES: `node_budget` >= 1.
/// CEP:COST: identical to decide.
/// CEP:EVIDENCE: security/phase6_bounds_test.rs::bnb_node_budget_loud.
/// CEP:SECURITY: the budget is the caller-controlled denial-of-service guard.
pub fn decide_with_node_budget(
    system: &LinearSystem,
    node_budget: u32,
) -> Result<BnbOutcome, MathError> {
    let vars = system.var_count() as usize;
    // CEP:WHAT: The depth-first node stack: each node is its atom list (the root's atoms plus the branch atoms gathered on the path).
    // CEP:WHY: The branch atoms are explicit rows, so every node's relaxation is a self-contained LinearSystem and the simplex engine's certificate verification applies per node unchanged; the right child (ceil) is pushed first so the left child (floor) is explored first - a fixed deterministic order.
    let mut stack: Vec<Vec<LinearAtom>> = vec![system.atoms().to_vec()];
    let mut refuted_leaves: u32 = 0;
    let mut nodes: u32 = 0;
    while let Some(atoms) = stack.pop() {
        nodes += 1;
        if nodes > node_budget {
            return Err(MathError::BnbNodeBudget);
        }
        let node_system = LinearSystem::new(system.var_count(), atoms.clone())?;
        // CEP:WHAT: The tightening phase: interval propagation to its fixpoint (bounded rounds), with an empty box pruning the node soundly.
        // CEP:WHY: The propagated bounds are integer-rounded implications of the node's atoms, so an emptied box proves the node has no integer point without a simplex call; past the round cap the node proceeds with the bounds reached (a sound skip: tightening is an accelerator, not the decision).
        let mut box_bounds: Vec<(Option<Rational>, Option<Rational>)> = vec![(None, None); vars];
        let mut rounds = 0;
        loop {
            if rounds >= kMaxBnbTightenRounds {
                break;
            }
            rounds += 1;
            if !tighten_once(&atoms, &mut box_bounds)? {
                break;
            }
            if box_bounds.iter().any(
                |(low, high)| matches!((low, high), (Some(low), Some(high)) if rat_lt(high, low)),
            ) {
                break;
            }
        }
        let box_empty = box_bounds
            .iter()
            .any(|(low, high)| matches!((low, high), (Some(low), Some(high)) if rat_lt(high, low)));
        if box_empty {
            refuted_leaves += 1;
            continue;
        }
        match simplex::decide(&node_system)? {
            SimplexOutcome::Infeasible(_) => {
                // CEP:WHAT: The simplex-refuted leaf.
                // CEP:WHY: The simplex engine self-verified the node's Farkas certificate through farkas::verify before returning; this engine counts the leaf and prunes.
                refuted_leaves += 1;
            }
            SimplexOutcome::Feasible(witness) => {
                if witness.iter().all(|value| value.denominator() == 1) {
                    check_witness(system, &witness)?;
                    return Ok(BnbOutcome::Feasible(witness));
                }
                // CEP:WHAT: The branch: the witness value with the largest fractional part (ties by the smallest variable index) splits the node into x_k <= floor(v) and x_k >= ceil(v).
                // CEP:WHY: Design 28.6 item 13's branching rule; the two children partition the node's integer points (v is the relaxation's value, so every integer point satisfies one side), and both children carry the parent's atoms plus one branch atom - the tree soundly exhausts only when every leaf is refuted.
                let (branch_var, value) = branch_choice(&witness)?;
                let floor_value = floor_of(&value)?;
                let ceil_value = ceil_of(&value)?;
                let mut upper_atoms = atoms.clone();
                upper_atoms.push(branch_atom_leq(
                    system.var_count(),
                    branch_var,
                    &floor_value,
                )?);
                let mut lower_atoms = atoms.clone();
                lower_atoms.push(branch_atom_geq(
                    system.var_count(),
                    branch_var,
                    &ceil_value,
                )?);
                // CEP:NOTE: the right child (x_k >= ceil) is pushed first so the
                // depth-first pop explores the floor side first (fixed order).
                stack.push(lower_atoms);
                stack.push(upper_atoms);
            }
        }
    }
    Ok(BnbOutcome::Infeasible { refuted_leaves })
}

// CEP:WHAT: One tightening round: for every atom and every variable with a nonzero coefficient, derive the implied integer bound from the other variables' current box (the atom's half-space restricted to the box), integer-round it, and tighten the box when strictly stronger.
// CEP:WHY: Design 28.6 item 13's tightening rounds between simplex calls: sound implications (every integer solution of the node's atoms lies in the propagated box), so an emptied box refutes the node without a simplex call and stronger bounds steer the branching; the atom scan order and the strict-improvement rule keep the round deterministic.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per checked operation; the box comparison is exact.
// CEP:ASSUMES: the box has one slot per variable (None = unbounded); a bound is derivable only when every other variable's box side is present (an unbounded side means the implication's worst case is infinite and nothing is derived).
// CEP:COST: O(atoms x vars) per round.
// CEP:EVIDENCE: unit/cold/math_test.rs::bnb_tighten_rounds_exercised.
// CEP:SECURITY: none.
fn tighten_once(
    atoms: &[LinearAtom],
    box_bounds: &mut [(Option<Rational>, Option<Rational>)],
) -> Result<bool, MathError> {
    let mut changed = false;
    for atom in atoms {
        for slot in 0..atom.coeffs.len() {
            let coeff = &atom.coeffs[slot];
            if coeff.is_zero() {
                continue;
            }
            // CEP:WHAT: The worst-case remainder sum over the other variables' box.
            // CEP:WHY: For coeff > 0 the upper bound on x_slot needs the minimum of the remainder (the weakest valid upper bound); for coeff < 0 the lower bound needs the maximum; a missing side leaves the worst case infinite and the slot skipped.
            let mut remainder = atom.constant.neg()?;
            let mut derivable = true;
            for (other, other_coeff) in atom.coeffs.iter().enumerate() {
                if other == slot || other_coeff.is_zero() {
                    continue;
                }
                let bound = match &box_bounds[other] {
                    (Some(low), Some(high)) => {
                        if other_coeff.is_positive() {
                            other_coeff.mul(low)?
                        } else {
                            other_coeff.mul(high)?
                        }
                    }
                    _ => {
                        derivable = false;
                        break;
                    }
                };
                remainder = remainder.sub(&bound)?;
            }
            if !derivable {
                continue;
            }
            let edge = remainder.div(coeff)?;
            if coeff.is_positive() {
                // CEP:WHAT: The integer upper bound x_slot <= floor(edge), tightened only when strictly stronger.
                // CEP:WHY: The integer rounding keeps the box inside the integer solutions; the strict-improvement rule keeps the fixpoint monotone and the round scan deterministic.
                let high = floor_of(&edge)?;
                let tightened = match &box_bounds[slot].1 {
                    Some(existing) => rat_lt(&high, existing),
                    None => true,
                };
                if tightened {
                    box_bounds[slot].1 = Some(high);
                    changed = true;
                }
            } else {
                // CEP:WHAT: The integer lower bound x_slot >= ceil(edge).
                // CEP:WHY: See the upper-bound case; the sign flip routes here.
                let low = ceil_of(&edge)?;
                let tightened = match &box_bounds[slot].0 {
                    Some(existing) => rat_lt(existing, &low),
                    None => true,
                };
                if tightened {
                    box_bounds[slot].0 = Some(low);
                    changed = true;
                }
            }
        }
    }
    Ok(changed)
}

// CEP:WHAT: The branch choice: the fractional witness value with the largest fractional part; ties keep the smallest variable index.
// CEP:WHY: Design 28.6 item 13's largest-fraction rule with the deterministic tie rule; a call with no fractional witness is an internal-invariant breach (the caller only branches on a fractional witness).
// CEP:STATUS: complete
// CEP:FAILURE: MathError::WitnessInvalid when every witness value is integral; MathError::RationalOverflow per fractional-part subtraction.
// CEP:ASSUMES: the witness has at least one fractional entry.
// CEP:COST: O(vars).
// CEP:EVIDENCE: property/math_property_test.rs::bnb_verdicts_agree_with_enumeration_oracle.
// CEP:SECURITY: none.
fn branch_choice(witness: &[Rational]) -> Result<(usize, Rational), MathError> {
    let mut best: Option<(Rational, usize)> = None;
    for (slot, value) in witness.iter().enumerate() {
        if value.denominator() == 1 {
            continue;
        }
        let fraction = value.sub(&floor_of(value)?)?;
        let better = match &best {
            None => true,
            Some((best_fraction, _)) => rat_lt(best_fraction, &fraction),
        };
        if better {
            best = Some((fraction, slot));
        }
    }
    match best {
        Some((_, slot)) => Ok((slot, witness[slot])),
        None => Err(MathError::WitnessInvalid),
    }
}

// CEP:WHAT: The exact floor of a rational (the component-wise Euclidean division; the result stays far inside the component bound because the input's components do).
// CEP:WHY: The branch atoms and the integer-rounded tightening bounds are built from floors and ceilings of exact rationals.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow when the rounded value escapes the component bound (a checked from_int).
// CEP:ASSUMES: the denominator is positive (the Rational invariant).
// CEP:COST: one Euclidean division.
// CEP:EVIDENCE: unit/cold/math_test.rs::bnb_decides_integral_system.
// CEP:SECURITY: none.
fn floor_of(value: &Rational) -> Result<Rational, MathError> {
    let floor = value.numerator().div_euclid(value.denominator());
    Rational::from_int(floor)
}

// CEP:WHAT: The exact ceiling of a rational (the negated floor of the negation).
// CEP:WHY: See floor_of.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow when the rounded value escapes the component bound.
// CEP:ASSUMES: the denominator is positive.
// CEP:COST: one Euclidean division.
// CEP:EVIDENCE: unit/cold/math_test.rs::bnb_decides_integral_system.
// CEP:SECURITY: none.
fn ceil_of(value: &Rational) -> Result<Rational, MathError> {
    // CEP:NOTE: ceil(v) = -floor(-v); the negation binds the Euclidean
    // quotient of the NEGATED numerator over the positive denominator.
    let ceil = -((-(value.numerator())).div_euclid(value.denominator()));
    Rational::from_int(ceil)
}

// CEP:WHAT: The branch atom x_k <= f (coefficient one on slot k, constant -f).
// CEP:WHY: The floor side of the branch split; a linear atom in the system's shared semantics.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per construction.
// CEP:ASSUMES: vars >= 1; slot < vars.
// CEP:COST: O(vars).
// CEP:EVIDENCE: unit/cold/math_test.rs::bnb_refutes_integer_infeasible.
// CEP:SECURITY: none.
fn branch_atom_leq(vars: u32, slot: usize, bound: &Rational) -> Result<LinearAtom, MathError> {
    let mut coeffs = vec![Rational::zero(); vars as usize];
    coeffs[slot] = Rational::one();
    Ok(LinearAtom {
        coeffs,
        constant: bound.neg()?,
        strict: false,
    })
}

// CEP:WHAT: The branch atom x_k >= c (coefficient minus one on slot k, constant c).
// CEP:WHY: The ceiling side of the branch split.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalOverflow per construction.
// CEP:ASSUMES: vars >= 1; slot < vars.
// CEP:COST: O(vars).
// CEP:EVIDENCE: unit/cold/math_test.rs::bnb_refutes_integer_infeasible.
// CEP:SECURITY: none.
fn branch_atom_geq(vars: u32, slot: usize, bound: &Rational) -> Result<LinearAtom, MathError> {
    let mut coeffs = vec![Rational::zero(); vars as usize];
    coeffs[slot] = Rational::one().neg()?;
    Ok(LinearAtom {
        coeffs,
        constant: *bound,
        strict: false,
    })
}

// CEP:WHAT: The branch-and-bound witness self-check: every atom's affine form at the witness satisfies its (strict or non-strict) semantics.
// CEP:WHY: The Feasible side's trust gate: an integral witness that violates any atom is an internal-invariant breach and stops the engine loudly instead of leaving it.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::WitnessInvalid on any violated atom; MathError::RationalOverflow per evaluation.
// CEP:ASSUMES: the witness has one entry per system variable and is integral.
// CEP:COST: O(atoms x vars) checked products.
// CEP:EVIDENCE: property/math_property_test.rs::bnb_witnesses_are_integral_and_satisfy_their_systems.
// CEP:SECURITY: the self-check is the Feasible side's trust gate.
fn check_witness(system: &LinearSystem, witness: &[Rational]) -> Result<(), MathError> {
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
        let satisfied = if atom.strict {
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

// CEP:WHAT: The exact less-than over two rationals by cross-multiplication (positive denominators keep the direction stable).
// CEP:WHY: The tighten rule (strict improvement), the box-emptiness test, and the largest-fraction tie rule compare exact rationals.
// CEP:STATUS: complete
// CEP:FAILURE: never fails.
// CEP:ASSUMES: both denominators positive (the Rational invariant).
// CEP:COST: two i128 multiplies.
// CEP:EVIDENCE: used by this file.
// CEP:SECURITY: none.
fn rat_lt(a: &Rational, b: &Rational) -> bool {
    (a.numerator() as i128) * (b.denominator() as i128)
        < (b.numerator() as i128) * (a.denominator() as i128)
}
