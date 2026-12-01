// CEP:FILE: cold/math/farkas.rs
// CEP:WHAT: The Farkas certificate of a linear real refutation and its replay checker (design 28.6 item 6): a vector of non-negative rational multipliers, one per input atom, whose non-negative combination of the atoms has a zero variable part and a negative contradiction constant - the checkable witness that the input system is infeasible.
// CEP:WHY: Design 28.6 requires every refutation to land as a certificate replayed by the internal checker like any recorded step: the elimination engine derives contradictions through chains of non-negative combinations, and the certificate collapses each chain into one dense multiplier vector over the input atoms, so the checker re-derives the combination from the certificate alone (no trust in the derivation walk) and rejects any vector that does not contradict.
// CEP:CLASS: CEP-1
// CEP:STATUS: complete
// CEP:FAILURE: verify returns MathError::CertificateShape for a structurally invalid certificate (length mismatch with the system's atom count, or a negative multiplier) and MathError::CertificateInvalid for a structurally valid vector that does not certify a contradiction when recomputed; RationalOverflow propagates from the checked arithmetic; no panic path exists on bounded input.
// CEP:ASSUMES: the system passed LinearSystem::new validation; the certificate is the dense multiplier vector over the same atom indexing.
// CEP:COST: one pass over the atoms: O(atoms x vars) checked products plus the constant accumulation; measured as bench CEP-BENCH-0015's math_farkas_check.
// CEP:EVIDENCE: unit/cold/math_test.rs::{farkas_accepts_valid_certificate, farkas_rejects_tampered_multiplier, farkas_rejects_shape_corruption}; property/math_property_test.rs::fm_certificates_verify_independently.
// CEP:SECURITY: the checker is the trust boundary of every math-engine refutation (design 28.6: no unverified conclusion enters the search).
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; one fixed accumulation order over the atom indices (CEP&CC 38.10).

use super::fourier_motzkin::LinearSystem;
use super::rational::Rational;
use super::MathError;

/// CEP:WHAT: The Farkas certificate: the dense non-negative multiplier vector over the input atoms of one linear system.
/// CEP:WHY: The witness form of Farkas' lemma for the refutation: sum_i m_i x (a_i . x + c_i <= 0) with all m_i >= 0 has a zero variable part and contradicts (Spec 22 section 5), so the vector alone certifies infeasibility and the checker needs nothing else.
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the struct; verify carries the rejections.
/// CEP:ASSUMES: multipliers.len() == the system's atom count (the dense indexing contract; enforced by verify).
/// CEP:COST: 16 bytes per atom.
/// CEP:EVIDENCE: unit/cold/math_test.rs::farkas_accepts_valid_certificate.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FarkasCertificate {
    /// CEP:WHAT: The multiplier per input atom (dense, indexed like the system's atoms).
    /// CEP:WHY: The combination reads the vector positionally; the dense form makes the length contract checkable.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: verify rejects negative entries and length mismatches.
    /// CEP:ASSUMES: the Rational invariant per entry.
    /// CEP:COST: 16 bytes per atom.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::farkas_accepts_valid_certificate.
    /// CEP:SECURITY: none.
    pub multipliers: Vec<Rational>,
}

/// CEP:WHAT: The certificate checker: validates the structure (length, non-negativity), re-derives the combination from the certificate alone, and accepts exactly when the combination contradicts.
/// CEP:WHY: Design 28.6 item 6: the certificate is replayed by the internal checker like any recorded step; Farkas' lemma (Spec 22 section 5, Theorem 5.1) makes the recomputation a complete verification - the combination contradicts iff the system is infeasible, so an accepted certificate is soundness evidence for the refutation, and a rejected one names its defect.
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::CertificateShape (length mismatch, negative multiplier); MathError::CertificateInvalid (the recomputed combination has a nonzero variable part, or its constant test does not contradict); MathError::RationalOverflow from the checked arithmetic.
/// CEP:ASSUMES: the system passed construction validation.
/// CEP:COST: O(atoms x vars) products plus one constant accumulation.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{farkas_accepts_valid_certificate, farkas_rejects_tampered_multiplier, farkas_rejects_shape_corruption}.
/// CEP:SECURITY: the checker is the math engines' trust boundary: every Infeasible outcome self-verifies here before leaving the engine.
pub fn verify(system: &LinearSystem, cert: &FarkasCertificate) -> Result<(), MathError> {
    if cert.multipliers.len() != system.atom_count() {
        return Err(MathError::CertificateShape);
    }
    for m in &cert.multipliers {
        if m.is_negative() {
            return Err(MathError::CertificateShape);
        }
    }
    // CEP:WHAT: The recomputed combination: the variable part per slot and the constant sum.
    // CEP:WHY: The certificate's claim is entirely in these values: the variable part must be identically zero and the constant must contradict under the strictness rule.
    let zero = Rational::zero();
    let mut variable_part = vec![zero; system.var_count() as usize];
    let mut constant_sum = zero;
    let mut strict_weight = false;
    for (atom, m) in system.atoms().iter().zip(cert.multipliers.iter()) {
        if m.is_zero() {
            continue;
        }
        for (slot, c) in atom.coeffs.iter().enumerate() {
            let product = m.mul(c)?;
            variable_part[slot] = variable_part[slot].add(&product)?;
        }
        let product = m.mul(&atom.constant)?;
        constant_sum = constant_sum.add(&product)?;
        if atom.strict {
            strict_weight = true;
        }
    }
    if variable_part.iter().any(|c| !c.is_zero()) {
        return Err(MathError::CertificateInvalid);
    }
    // CEP:WHAT: The contradiction test (Spec 22 section 5, Theorem 5.1's two cases).
    // CEP:WHY: Each atom asserts a_i . x + c_i <= 0, so the combination asserts (variable part) . x + S <= 0; with a zero variable part this is S <= 0, which is false exactly when S > 0, and the strict-weighted form (any strict atom under positive weight) is false also at S = 0 - the two contradiction cases.
    if constant_sum.is_positive() || (constant_sum.is_zero() && strict_weight) {
        return Ok(());
    }
    Err(MathError::CertificateInvalid)
}
