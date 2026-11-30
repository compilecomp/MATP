// CEP:FILE: cold/math/rational.rs
// CEP:WHAT: Exact rational arithmetic over coprime i64 pairs with checked i128 intermediates: the coefficient domain of the math engines (design 28.6 items 5, 6, 17, 18).
// CEP:WHY: The linear-arithmetic chain (Fourier-Motzkin, Farkas certificates) and the polynomial normalizers decide facts over Q; floating point cannot certify (rounding breaks the non-negative-combination argument), unbounded integers cannot be budgeted, so the representation is exact rationals whose components are bounded by kMaxRationalComponent with every intermediate computed in checked i128 - escape is the loud MathError::RationalOverflow, never wraparound (CEP&CC 22.6).
// CEP:CLASS: CEP-1
// CEP:STATUS: complete
// CEP:FAILURE: construction and every operation return MathError::RationalOverflow when a component escapes kMaxRationalComponent, and MathError::RationalZeroDenominator on a zero denominator (construction) or zero divisor (division); no panic path exists on bounded input.
// CEP:ASSUMES: components satisfy |num|,|den| <= kMaxRationalComponent (enforced by every constructor); the denominator is positive in the canonical form, so sign lives on the numerator alone.
// CEP:COST: one gcd per normalization (O(log min(num, den)) Euclid steps over i128); every arithmetic operation is one checked i128 product pair plus one normalization; measured as bench CEP-BENCH-0015's math_rational_mul.
// CEP:EVIDENCE: unit/cold/math_test.rs::{rational_canonicalizes, rational_zero_denominator_rejected, rational_overflow_loud, rational_order_cross_multiplies}; property/math_property_test.rs::rational_arithmetic_agrees_with_reference.
// CEP:SECURITY: the component bound is the Severity 0 arithmetic-overflow guard for untrusted arithmetic input (config/limits.rs).
// CEP:UNSAFE: none; this file is safe Rust.
// CEP:HPC-DETERMINISM: deterministic; normalization by one fixed Euclid pass with no iteration-order dependence (CEP&CC 38.10).

use core::cmp::Ordering;

use mapt_config::limits::kMaxRationalComponent;

use super::MathError;

/// CEP:WHAT: One exact rational number: numerator over positive denominator, coprime, components bounded by kMaxRationalComponent.
/// CEP:WHY: The canonical form makes Eq structural (equal rationals share the one representation) and puts the sign on the numerator alone, which the order implementation relies on; Hash is derived so canonical-equal values key equal in the engines' direction-group maps.
/// CEP:STATUS: complete
/// CEP:FAILURE: none in the representation itself; construction carries the failure cases.
/// CEP:ASSUMES: the canonical-form invariant (coprime, den > 0, components bounded) holds for every value in circulation; every constructor enforces it.
/// CEP:COST: 16 bytes per value (two i64s).
/// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
/// CEP:SECURITY: bounds-checked construction throughout.
#[derive(Clone, Copy, Debug)]
pub struct Rational {
    /// CEP:WHAT: The numerator (the sign carrier; zero is represented as 0/1).
    /// CEP:WHY: Canonical-form invariant: coprime with the denominator, |numerator| <= kMaxRationalComponent.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: maintained by every constructor.
    /// CEP:COST: 8 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    /// CEP:SECURITY: none.
    num: i64,
    /// CEP:WHAT: The denominator (strictly positive).
    /// CEP:WHY: Canonical-form invariant: a positive denominator keeps the order implementation a single numerator comparison per sign class.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: none.
    /// CEP:ASSUMES: maintained by every constructor.
    /// CEP:COST: 8 bytes.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    /// CEP:SECURITY: none.
    den: i64,
}

impl Rational {
    /// CEP:WHAT: The zero rational (0/1).
    /// CEP:WHY: Additive identity of every engine; infallible by construction.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails (the components are within every bound).
    /// CEP:ASSUMES: none.
    /// CEP:COST: constant.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    /// CEP:SECURITY: none.
    pub const fn zero() -> Rational {
        Rational { num: 0, den: 1 }
    }

    /// CEP:WHAT: The one rational (1/1).
    /// CEP:WHY: Multiplicative identity of the polynomial normalizer; infallible by construction.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails (the components are within every bound).
    /// CEP:ASSUMES: none.
    /// CEP:COST: constant.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    /// CEP:SECURITY: none.
    pub const fn one() -> Rational {
        Rational { num: 1, den: 1 }
    }

    /// CEP:WHAT: Constructs the canonical rational num/den, rejecting a zero denominator and components past the bound.
    /// CEP:WHY: The one sanctioned constructor: normalization by one Euclid gcd pass in i128 keeps the canonical-form invariant, and the component check keeps every later accumulation inside checked-i128 range.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalZeroDenominator for den = 0; MathError::RationalOverflow when a normalized component escapes kMaxRationalComponent.
    /// CEP:ASSUMES: none (the raw components may be any i64; the i128 intermediates cannot overflow for i64 inputs).
    /// CEP:COST: one gcd (O(log min(|num|, den))) plus the bound checks.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::{rational_canonicalizes, rational_zero_denominator_rejected}.
    /// CEP:SECURITY: the component bound is the overflow guard (config/limits.rs kMaxRationalComponent).
    pub fn new(num: i64, den: i64) -> Result<Rational, MathError> {
        if den == 0 {
            return Err(MathError::RationalZeroDenominator);
        }
        // CEP:SECURITY: the i128 intermediates widen two i64s, so no product can overflow here.
        let mut n = num as i128;
        let mut d = den as i128;
        if d < 0 {
            n = -n;
            d = -d;
        }
        let g = gcd128(n.abs(), d);
        n /= g;
        d /= g;
        Self::from_parts(n, d)
    }

    /// CEP:WHAT: Constructs the rational for one integer.
    /// CEP:WHY: The engines lift integer constants (input coefficients, elimination multipliers) into the rational domain through one checked entry point.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow when |value| escapes kMaxRationalComponent.
    /// CEP:ASSUMES: none.
    /// CEP:COST: constant.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_overflow_loud.
    /// CEP:SECURITY: the component bound applies to input constants too.
    pub fn from_int(value: i64) -> Result<Rational, MathError> {
        Self::from_parts(value as i128, 1)
    }

    // CEP:WHAT: The canonical-form constructor from checked i128 parts.
    // CEP:WHY: Every arithmetic operation reduces its i128 result here, so the bound check lives in exactly one place.
    // CEP:STATUS: complete
    // CEP:FAILURE: MathError::RationalOverflow past kMaxRationalComponent.
    // CEP:ASSUMES: den > 0 and the fraction is already reduced.
    // CEP:COST: constant.
    // CEP:EVIDENCE: unit/cold/math_test.rs::rational_overflow_loud.
    // CEP:SECURITY: the loud overflow is the wraparound-unsoundness guard.
    fn from_parts(num: i128, den: i128) -> Result<Rational, MathError> {
        debug_assert!(den > 0);
        let bound = kMaxRationalComponent as i128;
        if num.abs() > bound || den > bound {
            return Err(MathError::RationalOverflow);
        }
        Ok(Rational {
            num: num as i64,
            den: den as i64,
        })
    }

    /// CEP:WHAT: The numerator accessor.
    /// CEP:WHY: The certificate checker and the tests read the components without exposing the fields.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a load.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    /// CEP:SECURITY: none.
    pub fn numerator(&self) -> i64 {
        self.num
    }

    /// CEP:WHAT: The denominator accessor.
    /// CEP:WHY: Same surface discipline as the numerator accessor.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a load.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    /// CEP:SECURITY: none.
    pub fn denominator(&self) -> i64 {
        self.den
    }

    /// CEP:WHAT: Whether the value is zero.
    /// CEP:WHY: The cancellation decisions of both engines (a normalized polynomial's zero test, a row's coefficient sign test) reduce to this.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: none.
    /// CEP:COST: a compare.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    /// CEP:SECURITY: none.
    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    /// CEP:WHAT: Whether the value is strictly positive.
    /// CEP:WHY: The elimination partition (positives, negatives, zeros) and the Farkas strictness test classify coefficients by this and is_negative.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: den > 0 (the canonical-form invariant), so the sign is the numerator's.
    /// CEP:COST: a compare.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_order_cross_multiplies.
    /// CEP:SECURITY: none.
    pub fn is_positive(&self) -> bool {
        self.num > 0
    }

    /// CEP:WHAT: Whether the value is strictly negative.
    /// CEP:WHY: The elimination partition's negative class.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: never fails.
    /// CEP:ASSUMES: den > 0 (the canonical-form invariant).
    /// CEP:COST: a compare.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_order_cross_multiplies.
    /// CEP:SECURITY: none.
    pub fn is_negative(&self) -> bool {
        self.num < 0
    }

    /// CEP:WHAT: The absolute value.
    /// CEP:WHY: The direction canonicalization scales rows by the magnitude of their first nonzero coefficient (a positive divisor never flips an inequality).
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow on the (representation-guarded) negation of i64::MIN.
    /// CEP:ASSUMES: none.
    /// CEP:COST: constant.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_arithmetic_round_trip.
    /// CEP:SECURITY: none.
    pub fn abs(&self) -> Result<Rational, MathError> {
        if self.num < 0 {
            self.neg()
        } else {
            Ok(*self)
        }
    }

    /// CEP:WHAT: Additive inverse.
    /// CEP:WHY: The difference operation and the negative class of the elimination partition are built on it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow on the (representation-guarded) negation of i64::MIN.
    /// CEP:ASSUMES: none.
    /// CEP:COST: constant.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_arithmetic_round_trip.
    /// CEP:SECURITY: checked arithmetic throughout.
    pub fn neg(&self) -> Result<Rational, MathError> {
        Self::from_parts(-(self.num as i128), self.den as i128)
    }

    /// CEP:WHAT: Exact addition.
    /// CEP:WHY: The polynomial accumulation and the Farkas constant-sum test run on it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow when the normalized result escapes the component bound.
    /// CEP:ASSUMES: none.
    /// CEP:COST: two i128 products plus one gcd.
    /// CEP:EVIDENCE: property/math_property_test.rs::rational_arithmetic_agrees_with_reference.
    /// CEP:SECURITY: checked arithmetic throughout.
    pub fn add(&self, other: &Rational) -> Result<Rational, MathError> {
        let n = (self.num as i128) * (other.den as i128) + (other.num as i128) * (self.den as i128);
        let d = (self.den as i128) * (other.den as i128);
        normalize128(n, d)
    }

    /// CEP:WHAT: Exact subtraction.
    /// CEP:WHY: The normalizer's difference construction (lhs - rhs) and the dominance test's ratio comparisons run on it.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow past the component bound.
    /// CEP:ASSUMES: none.
    /// CEP:COST: two i128 products plus one gcd.
    /// CEP:EVIDENCE: property/math_property_test.rs::rational_arithmetic_agrees_with_reference.
    /// CEP:SECURITY: checked arithmetic throughout.
    pub fn sub(&self, other: &Rational) -> Result<Rational, MathError> {
        let n = (self.num as i128) * (other.den as i128) - (other.num as i128) * (self.den as i128);
        let d = (self.den as i128) * (other.den as i128);
        normalize128(n, d)
    }

    /// CEP:WHAT: Exact multiplication.
    /// CEP:WHY: The elimination combination scales rows by non-negative multipliers through it; the polynomial term product uses it per coefficient.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow past the component bound.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one i128 product pair plus one gcd.
    /// CEP:EVIDENCE: bench CEP-BENCH-0015's math_rational_mul; property/math_property_test.rs::rational_arithmetic_agrees_with_reference.
    /// CEP:SECURITY: checked arithmetic throughout.
    pub fn mul(&self, other: &Rational) -> Result<Rational, MathError> {
        normalize128(
            (self.num as i128) * (other.num as i128),
            (self.den as i128) * (other.den as i128),
        )
    }

    /// CEP:WHAT: Exact division.
    /// CEP:WHY: The dominance pruning compares rows by their constant ratio cb/lambda; one checked entry point keeps the zero-divisor case loud.
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalZeroDenominator for a zero divisor; MathError::RationalOverflow past the component bound.
    /// CEP:ASSUMES: none.
    /// CEP:COST: one i128 product pair plus one gcd.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_zero_denominator_rejected.
    /// CEP:SECURITY: checked arithmetic throughout.
    pub fn div(&self, other: &Rational) -> Result<Rational, MathError> {
        if other.is_zero() {
            return Err(MathError::RationalZeroDenominator);
        }
        normalize128(
            (self.num as i128) * (other.den as i128),
            (self.den as i128) * (other.num as i128),
        )
    }

    /// CEP:WHAT: Exact integer power by repeated multiplication.
    /// CEP:WHY: The ring normalizer's exponent form lifts integer powers of terms; the repetition keeps every intermediate inside the checked domain (no exponentiation-by-squaring shortcuts past the bound).
    /// CEP:STATUS: complete
    /// CEP:FAILURE: MathError::RationalOverflow past the component bound (the loud honest stop for 0^0 is avoided: exp = 0 returns one).
    /// CEP:ASSUMES: exp small (callers bound the exponent by kMaxPolynomialDegree).
    /// CEP:COST: O(exp) multiplications.
    /// CEP:EVIDENCE: unit/cold/math_test.rs::rational_arithmetic_round_trip.
    /// CEP:SECURITY: the loop is bounded by the caller's exponent bound.
    pub fn pow(&self, exp: u32) -> Result<Rational, MathError> {
        let mut acc = Rational::one();
        for _ in 0..exp {
            acc = acc.mul(self)?;
        }
        Ok(acc)
    }
}

impl PartialEq for Rational {
    // CEP:WHAT: Structural equality over the canonical forms.
    // CEP:WHY: Canonicalization makes structural equality semantic equality (equal rationals share the one coprime representation).
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: the canonical-form invariant.
    // CEP:COST: two compares.
    // CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
    // CEP:SECURITY: none.
    fn eq(&self, other: &Rational) -> bool {
        self.num == other.num && self.den == other.den
    }
}

impl Eq for Rational {}

impl core::hash::Hash for Rational {
    // CEP:WHAT: The Hash implementation over the canonical fields.
    // CEP:WHY: Equal rationals share the one canonical (numerator, denominator) pair, so hashing the fields is consistent with the manual PartialEq (the clippy derived_hash_with_manual_eq gate).
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: the canonical-form invariant.
    // CEP:COST: two field hashes.
    // CEP:EVIDENCE: property/math_property_test.rs::polynomial_normalization_agrees_with_expansion_oracle (the direction-group maps key on these hashes).
    // CEP:SECURITY: none.
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.num.hash(state);
        self.den.hash(state);
    }
}

impl PartialOrd for Rational {
    // CEP:WHAT: The total order via cross-multiplication in i128.
    // CEP:WHY: The denominators are positive, so num1 x den2 <=> num2 x den1 is exact; a derived field-wise compare would order 1/3 and 1/2 wrongly.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails (both denominators are positive, the products are i128-exact for i64 components).
    // CEP:ASSUMES: the canonical-form invariant (den > 0).
    // CEP:COST: two i128 products.
    // CEP:EVIDENCE: unit/cold/math_test.rs::rational_order_cross_multiplies.
    // CEP:SECURITY: none.
    fn partial_cmp(&self, other: &Rational) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rational {
    // CEP:WHAT: The total order implementation (see PartialOrd).
    // CEP:WHY: See PartialOrd.
    // CEP:STATUS: complete
    // CEP:FAILURE: never fails.
    // CEP:ASSUMES: the canonical-form invariant.
    // CEP:COST: two i128 products.
    // CEP:EVIDENCE: unit/cold/math_test.rs::rational_order_cross_multiplies.
    // CEP:SECURITY: none.
    fn cmp(&self, other: &Rational) -> Ordering {
        let left = (self.num as i128) * (other.den as i128);
        let right = (other.num as i128) * (self.den as i128);
        left.cmp(&right)
    }
}

// CEP:WHAT: Normalizes one i128 fraction to the canonical Rational.
// CEP:WHY: The shared tail of every arithmetic operation: one gcd pass plus the single bound-check entry point.
// CEP:STATUS: complete
// CEP:FAILURE: MathError::RationalZeroDenominator for d = 0; MathError::RationalOverflow past the component bound.
// CEP:ASSUMES: i128 inputs so the internal products cannot overflow for bounded components.
// CEP:COST: one gcd.
// CEP:EVIDENCE: property/math_property_test.rs::rational_arithmetic_agrees_with_reference.
// CEP:SECURITY: checked arithmetic throughout.
fn normalize128(n: i128, d: i128) -> Result<Rational, MathError> {
    if d == 0 {
        return Err(MathError::RationalZeroDenominator);
    }
    let (mut n, mut d) = (n, d);
    if d < 0 {
        n = -n;
        d = -d;
    }
    let g = gcd128(n.abs(), d);
    Rational::from_parts(n / g, d / g)
}

// CEP:WHAT: Euclid's gcd over non-negative i128 values.
// CEP:WHY: The one normalization primitive; gcd(0, d) = d keeps zero canonical at 0/1.
// CEP:STATUS: complete
// CEP:FAILURE: never fails; terminates (Euclid's decrease).
// CEP:ASSUMES: a >= 0, b >= 0, not both zero when the caller needs a nonzero gcd (normalize128 guards the zero denominator before calling).
// CEP:COST: O(log min(a, b)) subtraction-free Euclid steps.
// CEP:EVIDENCE: unit/cold/math_test.rs::rational_canonicalizes.
// CEP:SECURITY: the loop is logarithmically bounded by the inputs.
fn gcd128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}
