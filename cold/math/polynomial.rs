// CEP:FILE: cold/math/polynomial.rs
// CEP:WHAT: The deterministic polynomial normalizer over Q (design 28.6 items 17-18): multivariate polynomials in canonical graded-lex form, the schoolbook distribute-sort-cancel pipeline, and the two normalizer entries - the ring normalizer (the `ring` tactic's engine: normalize a presented sum to its canonical polynomial) and the abelian normalizer (the same engine restricted to degree-1 presentations).
// CEP:WHY: Design 28.6 requires the ring/abelian normalizers to decide identities by canonical forms: two ring presentations denote the same ring element exactly when their canonical polynomials are equal, so the identity decision is one structural comparison; the certificate is the claimed canonical form, and the checker replays the production normalization over the recorded input atoms and accepts exactly when the canonical forms match (the kernel's replay discipline, Spec 19).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete
// CEP:FAILURE: MathError::PolyVarCapacity, PolyDegreeExceeded, PolyTermCapacity at the named bounds; PolyShapeUnsupported for variable-count mismatches and for non-linear atoms under the abelian restriction; RationalOverflow for coefficient escape; no panic path exists on bounded input.
// CEP:ASSUMES: variable counts are below kMaxPolynomialVars; monomial total degrees below kMaxPolynomialDegree; nonzero-term counts below kMaxPolynomialTerms; the coefficient domain satisfies the Rational canonical-form invariant.
// CEP:COST: one normalization is O(A) atom validations plus one schoolbook accumulation (O(T log T) over the term bound T for the canonical sort); multiplication is the O(m x n) term product bounded by kMaxPolynomialTerms; measured as bench CEP-BENCH-0015's math_poly_normalize.
// CEP:EVIDENCE: unit/cold/math_test.rs::{ring_identity_by_cancellation, abelian_rejects_nonlinear, normalization_certificate_replay}; property/math_property_test.rs::polynomial_normalization_agrees_with_expansion_oracle.
// CEP:SECURITY: every loop is bounded by the named limits; the term bound turns adversarial product blowup into the loud honest failure.
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; the canonical sort is a total order and exact-rational addition is commutative and associative, so the map-accumulation order never reaches the result (CEP&CC 38.10).

use core::cmp::Ordering;

use mapt_config::limits::{kMaxPolynomialDegree, kMaxPolynomialTerms, kMaxPolynomialVars};

use super::rational::Rational;
use super::MathError;

/// CEP:WHAT: One monomial: a dense per-variable exponent row over kMaxPolynomialVars variables with total degree below kMaxPolynomialDegree.
/// CEP:WHY: The dense row makes multiplication a per-slot add and the graded-lex order a row compare; the bounds keep both operations bounded for untrusted input.
/// CEP:STATUS: complete
/// CEP:FAILURE: construction carries the bound failures.
/// CEP:ASSUMES: the invariant degrees.len() == vars as usize and total_degree <= kMaxPolynomialDegree holds for every value in circulation; every constructor enforces it.
/// CEP:COST: 4 bytes per variable plus the Vec header.
/// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
/// CEP:SECURITY: bound-checked construction throughout.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Monomial {
    /// CEP:WHAT: The variable count the monomial lives over.
    /// CEP:WHY: Polynomials of one system share one variable space; the count travels with the monomial so mismatches are detectable.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= kMaxPolynomialVars.
    /// CEP:COST: 4 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    vars: u32,
    /// CEP:WHAT: The exponent per variable (dense row).
    /// CEP:WHY: The graded-lex order and the product operation read the row slotwise.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: len == vars as usize; the sum is <= kMaxPolynomialDegree.
    /// CEP:COST: 4 bytes per variable.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    degrees: Vec<u32>,
}

impl Monomial {
    /// CEP:WHAT: Constructs the monomial x1^d1 x2^d2 ... over the given exponent row.
    /// CEP:WHY: The one sanctioned constructor; it enforces the variable bound, the row-length/variable-count agreement, and the total-degree bound in one place.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::PolyVarCapacity past kMaxPolynomialVars; MathError::PolyShapeUnsupported when the row length does not match the variable count; MathError::PolyDegreeExceeded past kMaxPolynomialDegree.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one row copy plus one row sum.
    /// CEP:EVIDENCE: security/phase6_bounds_test.rs::{polynomial_var_bound_loud, polynomial_degree_bound_loud}.
    /// CEP:SECURITY: the bounds are the denial-of-service guards on term shape.
    pub fn new(vars: u32, degrees: &[u32]) -> Result<Monomial, MathError> {
        if vars as usize > kMaxPolynomialVars as usize || vars == 0 {
            return Err(MathError::PolyVarCapacity);
        }
        if degrees.len() != vars as usize {
            return Err(MathError::PolyShapeUnsupported);
        }
        let mut total: u64 = 0;
        for d in degrees {
            total += *d as u64;
            if total > kMaxPolynomialDegree as u64 {
                return Err(MathError::PolyDegreeExceeded);
            }
        }
        Ok(Monomial {
            vars,
            degrees: degrees.to_vec(),
        })
    }

    /// CEP:WHAT: The constant monomial 1 (all exponents zero).
    /// CEP:WHY: The carrier of constant coefficients in every polynomial.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::PolyVarCapacity past kMaxPolynomialVars (including vars = 0: a system always names its variable space).
    /// CEP:ASSUMES: none.
    /// CEP:COST: one zero row.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn constant(vars: u32) -> Result<Monomial, MathError> {
        if vars as usize > kMaxPolynomialVars as usize || vars == 0 {
            return Err(MathError::PolyVarCapacity);
        }
        Ok(Monomial {
            vars,
            degrees: vec![0; vars as usize],
        })
    }

    /// CEP:WHAT: The monomial x_index (exponent one at the index, zero elsewhere).
    /// CEP:WHY: The presentation layer names generators by index; one constructor keeps the index range check in one place.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::PolyVarCapacity past kMaxPolynomialVars; MathError::PolyShapeUnsupported for an out-of-range index.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one zero row.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn variable(vars: u32, index: u32) -> Result<Monomial, MathError> {
        if index >= vars {
            return Err(MathError::PolyShapeUnsupported);
        }
        let mut degrees = vec![0u32; vars as usize];
        degrees[index as usize] = 1;
        Monomial::new(vars, &degrees)
    }

    /// CEP:WHAT: The variable count accessor.
    /// CEP:WHY: The polynomial operations check variable-space agreement through it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a load.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn var_count(&self) -> u32 {
        self.vars
    }

    /// CEP:WHAT: The exponent row accessor.
    /// CEP:WHY: The oracles and the tests read the shape without exposing the field.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a reference.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn degrees(&self) -> &[u32] {
        &self.degrees
    }

    /// CEP:WHAT: The total degree (the exponent sum).
    /// CEP:WHY: The graded-lex order's primary key and the product's degree-bound check.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails (the invariant bounds the sum inside u64).
    /// CEP:ASSUMES: the row invariant.
    /// CEP:COST: one row sum.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn total_degree(&self) -> u32 {
        self.degrees.iter().fold(0u64, |a, d| a + *d as u64) as u32
    }

    /// CEP:WHAT: Whether the monomial is the constant 1.
    /// CEP:WHY: The constant-row fast paths of the elimination and the certificate tests.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one row scan (short-circuiting).
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn is_constant(&self) -> bool {
        self.degrees.iter().all(|d| *d == 0)
    }

    /// CEP:WHAT: The product monomial (slotwise exponent sum).
    /// CEP:WHY: The schoolbook term product of the normalizer's distribution step.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::PolyShapeUnsupported on variable-space mismatch; MathError::PolyDegreeExceeded past kMaxPolynomialDegree.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one row sum over kMaxPolynomialVars slots.
    /// CEP:EVIDENCE: property/math_property_test.rs::polynomial_normalization_agrees_with_expansion_oracle.
    /// CEP:SECURITY: the degree bound is the blowup guard.
    pub fn mul(&self, other: &Monomial) -> Result<Monomial, MathError> {
        if self.vars != other.vars {
            return Err(MathError::PolyShapeUnsupported);
        }
        let mut degrees = Vec::with_capacity(self.degrees.len());
        let mut total: u64 = 0;
        for (a, b) in self.degrees.iter().zip(other.degrees.iter()) {
            total += *a as u64 + *b as u64;
            if total > kMaxPolynomialDegree as u64 {
                return Err(MathError::PolyDegreeExceeded);
            }
            degrees.push(a + b);
        }
        Ok(Monomial {
            vars: self.vars,
            degrees,
        })
    }
}

impl Ord for Monomial {
    // CEP:WHAT: The graded-lex order: smaller total degree first, ties by the lexicographically smaller exponent row.
    // CEP:WHY: A total, well-founded monomial order is what makes the canonical form unique (every polynomial has exactly one sorted representation), so structural equality stays semantic equality.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: both monomials carry the row invariant.
    // CEP:COST: one degree sum each (cached-free; the rows are short by the degree bound) plus one row compare.
    // CEP:EVIDENCE: unit/cold/math_test.rs::canonical_form_order_is_total.
    // CEP:SECURITY: none.
    fn cmp(&self, other: &Monomial) -> Ordering {
        self.total_degree()
            .cmp(&other.total_degree())
            .then(self.degrees.cmp(&other.degrees))
    }
}

impl PartialOrd for Monomial {
    // CEP:WHAT: The order's PartialOrd face (delegates to the total order).
    // CEP:WHY: Rust's operator and sort surfaces require it.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: see Ord.
    // CEP:COST: see Ord.
    // CEP:EVIDENCE: unit/cold/math_test.rs::canonical_form_order_is_total.
    // CEP:SECURITY: none.
    fn partial_cmp(&self, other: &Monomial) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// CEP:WHAT: One polynomial term: a nonzero rational coefficient over one monomial.
/// CEP:WHY: The canonical polynomial's unit of storage; the coefficient is never zero (zero terms do not exist in the canonical form).
/// CEP:STATUS: complete
/// CEP:FAILURE: construction through the polynomial API carries the failures.
/// CEP:ASSUMES: coeff is nonzero and canonical (the Rational invariant).
/// CEP:COST: the monomial plus 16 bytes.
/// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
/// CEP:SECURITY: none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Term {
    /// CEP:WHAT: The term's monomial.
    /// CEP:WHY: The graded-lex sort key.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: the monomial invariant.
    /// CEP:COST: the monomial.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub monomial: Monomial,
    /// CEP:WHAT: The term's nonzero coefficient.
    /// CEP:WHY: The canonical form stores no zero terms.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: nonzero, the Rational invariant.
    /// CEP:COST: 16 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub coeff: Rational,
}

/// CEP:WHAT: One polynomial in canonical form: terms sorted ascending by graded lex, monomials unique, coefficients nonzero, one shared variable count.
/// CEP:WHY: The canonical-form invariant is what makes equality structural and the identity decision one comparison; every operation returns a re-canonicalized polynomial.
/// CEP:STATUS: complete
/// CEP:FAILURE: construction and the operations carry the bound failures.
/// CEP:ASSUMES: the invariant holds for every value in circulation; every constructor enforces it.
/// CEP:COST: the term vector.
/// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
/// CEP:SECURITY: bound-checked construction throughout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Polynomial {
    /// CEP:WHAT: The variable count of the polynomial's space.
    /// CEP:WHY: Zero polynomials carry no terms, so the count travels with the value.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: <= kMaxPolynomialVars; equal to every term's count.
    /// CEP:COST: 4 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    vars: u32,
    /// CEP:WHAT: The canonical term vector (sorted ascending by graded lex, unique monomials, nonzero coefficients).
    /// CEP:WHY: The canonical-form invariant.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: maintained by every constructor; length <= kMaxPolynomialTerms.
    /// CEP:COST: the terms.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    terms: Vec<Term>,
}

impl Polynomial {
    /// CEP:WHAT: The zero polynomial over the variable space.
    /// CEP:WHY: The normalizer's identity verdict and the additive identity.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::PolyVarCapacity past kMaxPolynomialVars (including vars = 0).
    /// CEP:ASSUMES: none.
    /// CEP:COST: constant.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn zero(vars: u32) -> Result<Polynomial, MathError> {
        if vars as usize > kMaxPolynomialVars as usize || vars == 0 {
            return Err(MathError::PolyVarCapacity);
        }
        Ok(Polynomial {
            vars,
            terms: Vec::new(),
        })
    }

    /// CEP:WHAT: Builds the canonical polynomial from arbitrary terms (sort, merge equal monomials, drop zero coefficients, enforce the bounds).
    /// CEP:WHY: The one canonicalization entry point; every operation's raw accumulation passes through here so the invariant lives in one place.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::PolyVarCapacity past the bound; MathError::PolyShapeUnsupported on variable-space mismatch between terms; MathError::PolyDegreeExceeded past kMaxPolynomialDegree (validated per monomial); MathError::PolyTermCapacity past kMaxPolynomialTerms after cancellation.
    /// CEP:ASSUMES: none.
    /// CEP:COST: O(T log T) over the input terms plus the row validations.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: the term bound is the blowup guard.
    pub fn from_terms(vars: u32, terms: Vec<Term>) -> Result<Polynomial, MathError> {
        if vars as usize > kMaxPolynomialVars as usize || vars == 0 {
            return Err(MathError::PolyVarCapacity);
        }
        // CEP:WHAT: The accumulation map (monomial -> coefficient sum).
        // CEP:WHY: Cancellation happens here; the sort at the end is a total order over unique monomials, so the map's iteration order never reaches the result.
        let mut acc: std::collections::HashMap<Monomial, Rational> =
            std::collections::HashMap::new();
        for term in terms {
            if term.monomial.var_count() != vars {
                return Err(MathError::PolyShapeUnsupported);
            }
            if term.monomial.total_degree() as u64 > kMaxPolynomialDegree as u64 {
                return Err(MathError::PolyDegreeExceeded);
            }
            if term.coeff.is_zero() {
                continue;
            }
            let key = term.monomial.clone();
            let sum = match acc.get(&key) {
                Some(existing) => existing.add(&term.coeff)?,
                None => term.coeff,
            };
            if sum.is_zero() {
                acc.remove(&key);
            } else {
                acc.insert(key, sum);
            }
        }
        from_map(vars, acc)
    }

    /// CEP:WHAT: The variable-count accessor.
    /// CEP:WHY: The operations check space agreement through it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a load.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn var_count(&self) -> u32 {
        self.vars
    }

    /// CEP:WHAT: The canonical terms accessor.
    /// CEP:WHY: The certificate comparison and the oracles read the canonical form without exposing the field.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a reference.
    /// CEP:EVIDENCE: property/math_property_test.rs::polynomial_normalization_agrees_with_expansion_oracle.
    /// CEP:SECURITY: none.
    pub fn terms(&self) -> &[Term] {
        &self.terms
    }

    /// CEP:WHAT: Whether the polynomial is the zero polynomial.
    /// CEP:WHY: The identity verdict of both normalizers.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: the invariant (no zero terms), so emptiness is zero.
    /// CEP:COST: a length check.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    /// CEP:WHAT: Exact addition (term-wise accumulation with cancellation).
    /// CEP:WHY: The normalizer's accumulation step.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: the from_terms bound family.
    /// CEP:ASSUMES: none.
    /// CEP:COST: O((m + n) log(m + n)).
    /// CEP:EVIDENCE: property/math_property_test.rs::polynomial_normalization_agrees_with_expansion_oracle.
    /// CEP:SECURITY: the bounds apply.
    pub fn add(&self, other: &Polynomial) -> Result<Polynomial, MathError> {
        if self.vars != other.vars {
            return Err(MathError::PolyShapeUnsupported);
        }
        let mut terms = self.terms.clone();
        terms.extend(other.terms.iter().cloned());
        Polynomial::from_terms(self.vars, terms)
    }

    /// CEP:WHAT: Additive inverse.
    /// CEP:WHY: Subtraction and the difference construction.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow (representation-guarded negation).
    /// CEP:ASSUMES: none.
    /// CEP:COST: one negation per term.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_arithmetic_round_trip.
    /// CEP:SECURITY: none.
    pub fn neg(&self) -> Result<Polynomial, MathError> {
        let mut terms = Vec::with_capacity(self.terms.len());
        for term in &self.terms {
            terms.push(Term {
                monomial: term.monomial.clone(),
                coeff: term.coeff.neg()?,
            });
        }
        Ok(Polynomial {
            vars: self.vars,
            terms,
        })
    }

    /// CEP:WHAT: Exact subtraction (self + (-other)).
    /// CEP:WHY: The difference presentation lhs - rhs the ring identity decision consumes.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: the from_terms bound family plus PolyShapeUnsupported on space mismatch.
    /// CEP:ASSUMES: none.
    /// CEP:COST: O((m + n) log(m + n)).
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: the bounds apply.
    pub fn sub(&self, other: &Polynomial) -> Result<Polynomial, MathError> {
        self.add(&other.neg()?)
    }

    /// CEP:WHAT: Exact multiplication (the schoolbook term product, then canonicalization).
    /// CEP:WHY: The distribution step of the normalizer: a presented product expands term by term and cancels in the canonical form.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: PolyShapeUnsupported on space mismatch; PolyDegreeExceeded and PolyTermCapacity at the named bounds; RationalOverflow per coefficient product.
    /// CEP:ASSUMES: none.
    /// CEP:COST: O(m x n) term products plus the canonical sort.
    /// CEP:EVIDENCE: property/math_property_test.rs::polynomial_normalization_agrees_with_expansion_oracle.
    /// CEP:SECURITY: the term bound turns adversarial blowup into the loud failure.
    pub fn mul(&self, other: &Polynomial) -> Result<Polynomial, MathError> {
        if self.vars != other.vars {
            return Err(MathError::PolyShapeUnsupported);
        }
        // CEP:WHAT: The accumulation map over product terms.
        // CEP:WHY: Cancellation during distribution keeps the term count at its post-cancel size before the bound check fires.
        let mut acc: std::collections::HashMap<Monomial, Rational> =
            std::collections::HashMap::new();
        for a in &self.terms {
            for b in &other.terms {
                let monomial = a.monomial.mul(&b.monomial)?;
                let product = a.coeff.mul(&b.coeff)?;
                if product.is_zero() {
                    continue;
                }
                let sum = match acc.get(&monomial) {
                    Some(existing) => existing.add(&product)?,
                    None => product,
                };
                if sum.is_zero() {
                    acc.remove(&monomial);
                } else {
                    acc.insert(monomial, sum);
                }
                if acc.len() > kMaxPolynomialTerms as usize {
                    return Err(MathError::PolyTermCapacity);
                }
            }
        }
        from_map(self.vars, acc)
    }

    /// CEP:WHAT: Scalar multiplication.
    /// CEP:WHY: The abelian normalizer collects generator coefficients; the tests scale presentations.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: RationalOverflow per coefficient product; the from_terms bound family.
    /// CEP:ASSUMES: none.
    /// CEP:COST: O(T) products plus the canonical sort.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub fn scale(&self, k: &Rational) -> Result<Polynomial, MathError> {
        let mut terms = Vec::with_capacity(self.terms.len());
        for term in &self.terms {
            let coeff = term.coeff.mul(k)?;
            if !coeff.is_zero() {
                terms.push(Term {
                    monomial: term.monomial.clone(),
                    coeff,
                });
            }
        }
        Polynomial::from_terms(self.vars, terms)
    }

    /// CEP:WHAT: Exact non-negative integer power by repeated multiplication.
    /// CEP:WHY: The presentation layer lifts (sum)^e through it; the repetition keeps every intermediate inside the bounds (no shortcuts past the degree or term bound).
    /// CEP:STATUS: complete
    /// CEP:FAILURE: the mul bound family; exp = 0 returns one (the constant polynomial).
    /// CEP:ASSUMES: exp small (callers bound it by kMaxPolynomialDegree).
    /// CEP:COST: O(exp) multiplications.
    /// CEP:EVIDENCE: property/math_property_test.rs::polynomial_normalization_agrees_with_expansion_oracle.
    /// CEP:SECURITY: the bounds apply per multiplication.
    pub fn pow(&self, exp: u32) -> Result<Polynomial, MathError> {
        let mut acc = Polynomial {
            vars: self.vars,
            terms: vec![Term {
                monomial: Monomial::constant(self.vars)?,
                coeff: Rational::one(),
            }],
        };
        for _ in 0..exp {
            acc = acc.mul(self)?;
        }
        Ok(acc)
    }
}

// CEP:WHAT: Builds the canonical polynomial from the accumulation map.
// CEP:WHY: The shared tail of from_terms and mul: sort the surviving terms into the graded-lex order and enforce the term bound on the post-cancel count.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::PolyTermCapacity past kMaxPolynomialTerms.
// CEP:ASSUMES: the map keys carry the monomial invariant.
// CEP:COST: O(T log T).
// CEP:EVIDENCE: unit/cold/math_test.rs::canonical_form_order_is_total.
// CEP:SECURITY: the term bound is the blowup guard.
fn from_map(
    vars: u32,
    acc: std::collections::HashMap<Monomial, Rational>,
) -> Result<Polynomial, MathError> {
    let mut terms: Vec<Term> = Vec::with_capacity(acc.len());
    for (monomial, coeff) in acc {
        if !coeff.is_zero() {
            terms.push(Term { monomial, coeff });
        }
    }
    if terms.len() > kMaxPolynomialTerms as usize {
        return Err(MathError::PolyTermCapacity);
    }
    terms.sort_by(|a, b| a.monomial.cmp(&b.monomial));
    Ok(Polynomial { vars, terms })
}

/// CEP:WHAT: One presentation atom of the normalizer input: a rational coefficient over one exponent row (the presented sum's summand).
/// CEP:WHY: The tactic layer presents identities as coefficient times monomial-power sums; the row is the presentation form, the canonical polynomial is the normal form.
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the struct; the normalizers validate the row against the bounds.
/// CEP:ASSUMES: degrees.len() is the atom's variable count; the normalizers require it to equal the named variable count.
/// CEP:COST: the row plus 16 bytes.
/// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
/// CEP:SECURITY: validated at the normalizer boundary.
#[derive(Clone, Debug)]
pub struct RingAtom {
    /// CEP:WHAT: The summand's coefficient (carries the presentation's sign).
    /// CEP:WHY: lhs - rhs presentations negate the right side's coefficients at the boundary, so the normalizer sees one addition.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: the Rational invariant.
    /// CEP:COST: 16 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub coeff: Rational,
    /// CEP:WHAT: The summand's exponent row.
    /// CEP:WHY: The monomial the coefficient multiplies.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: validated by the normalizers (bounds, shape, degree).
    /// CEP:ASSUMES: none.
    /// CEP:COST: the row.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::ring_identity_by_cancellation.
    /// CEP:SECURITY: none.
    pub degrees: Vec<u32>,
}

/// CEP:WHAT: The ring normalizer (design 28.6 item 17, the `ring` tactic's engine): normalize the presented sum to its canonical polynomial.
/// CEP:WHY: The identity decision is the canonical form: a presented lhs - rhs normalizes to the zero polynomial exactly when the identity holds in every commutative ring presentation over Q, so one structural comparison decides it.
/// CEP:STATUS: complete
/// CEP:FAILURE: the from_terms bound family (PolyVarCapacity, PolyShapeUnsupported, PolyDegreeExceeded, PolyTermCapacity) plus RationalOverflow.
/// CEP:ASSUMES: every atom's row length equals vars.
/// CEP:COST: O(A + T log T) over the atom count A and the canonical term count T.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{ring_identity_by_cancellation, normalization_certificate_replay}.
/// CEP:SECURITY: the bounds apply to untrusted presentations.
pub fn normalize_ring(vars: u32, atoms: &[RingAtom]) -> Result<Polynomial, MathError> {
    let mut terms = Vec::with_capacity(atoms.len());
    for atom in atoms {
        let monomial = Monomial::new(vars, &atom.degrees)?;
        terms.push(Term {
            monomial,
            coeff: atom.coeff,
        });
    }
    Polynomial::from_terms(vars, terms)
}

/// CEP:WHAT: The abelian-group normalizer (design 28.6 item 18, the `abel` tactic's engine): the ring normalizer restricted to linear presentations.
/// CEP:WHY: Abelian-group reasoning collects coefficients per generator and cancels inverses - exactly degree-1 normalization; non-linear atoms are outside the fragment and are rejected loudly instead of being silently coerced.
/// CEP:STATUS: complete
/// CEP:FAILURE: MathError::PolyShapeUnsupported for any atom whose total degree exceeds 1 (or whose row length does not match vars); the from_terms bound family otherwise.
/// CEP:ASSUMES: the fragment is linear (total degree <= 1 per atom).
/// CEP:COST: the ring normalizer's cost.
/// CEP:EVIDENCE: unit/cold/math_test.rs::{abelian_normalizes_linear, abelian_rejects_nonlinear}.
/// CEP:SECURITY: the loud fragment rejection keeps the tactic's soundness domain explicit.
pub fn normalize_abelian(vars: u32, atoms: &[RingAtom]) -> Result<Polynomial, MathError> {
    for atom in atoms {
        if atom.degrees.len() != vars as usize {
            return Err(MathError::PolyShapeUnsupported);
        }
        let total: u64 = atom.degrees.iter().fold(0u64, |a, d| a + *d as u64);
        if total > 1 {
            return Err(MathError::PolyShapeUnsupported);
        }
    }
    normalize_ring(vars, atoms)
}

/// CEP:WHAT: The normalization-certificate checker: replays the production normalization over the recorded input atoms and accepts exactly when the canonical forms match.
/// CEP:WHY: Design 28.6's certificate discipline: the certificate of a normalization is its claimed canonical form, and the checker re-runs the production function (the kernel's replay discipline, Spec 19) so a tampered or stale claim is caught - the replay is deterministic, so acceptance means the claim IS the input's normal form.
/// CEP:STATUS: complete
/// CEP:FAILURE: the normalize_ring failure family on replay; Ok(false) when the replayed form differs from the claim (the rejection); Ok(true) when it matches.
/// CEP:ASSUMES: the replay is deterministic (CEP:HPC-DETERMINISM of the normalizer).
/// CEP:COST: one normalization plus the structural comparison.
/// CEP:EVIDENCE: unit/cold/math_test.rs::normalization_certificate_replay.
/// CEP:SECURITY: the checker is the trust boundary of the normalizer's conclusions (design 28.6: every conclusion is verified before it enters the search).
pub fn verify_normalization(
    vars: u32,
    atoms: &[RingAtom],
    claimed: &Polynomial,
) -> Result<bool, MathError> {
    let replayed = normalize_ring(vars, atoms)?;
    Ok(replayed == *claimed)
}
