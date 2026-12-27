//! Expressions that keep their brackets: `Step`, `check_expression`, `evaluate`, the bracketing
//! walkers and the text form (`parse_expression`, `write_expression`).
//!
//! The tests are in `tests/expression.rs`. From the octonions on, `(ab)c` and `a(bc)` differ, so an expression is a
//! slice of [`Step`] in postfix order. The module allocates nothing: the caller gives the stack.
//!
//! Citations: none (`read: none`); every formula is derived here and tested exactly.
//!
//! # Postfix order
//! `Input(k)` pushes the element `k`. `Mul`, `Add` and `Sub` pop `b` then `a` and push `a op b`.
//! `Neg`, `Conj` and `Inv` pop one element and push the result. A valid expression leaves exactly
//! one element.
//!
//! # Order of the bracketings
//! A bracketing of `n` factors is the postfix word of `n` `Input` steps and `n - 1` `Mul` steps,
//! with the inputs numbered `0..n` from left to right. [`next_bracketing`] walks the words in
//! lexicographic order with `Input` before `Mul`: it starts at [`right_bracketing`] and ends at
//! [`left_bracketing`]. [`bracketing_count`] is the Catalan number `C(n - 1)`.
//!
//! # Text form
//! `x0`, `(a*b)`, `a+b`, `a-b`, `-a`, `conj(a)`, `inv(a)`. `*` binds tighter than `+` and `-`.
//! A product of three factors without brackets (`x0*x1*x2`) is an error that asks for brackets.
//! [`write_expression`] brackets every operand that is itself a binary operation.

use crate::error::{check_element, check_out, fit, invalid};
use crate::exact_scalar::{ExactScalar, check_exact, conj_exact, mul_exact};
use crate::{Error, MAX_DIM, Signature, cd, division};
use core::fmt;

/// One step of an expression in postfix order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Push input number `k`.
    Input(usize),
    /// Pop `b`, pop `a`, push the product `a b`.
    Mul,
    /// Pop `b`, pop `a`, push `a + b`.
    Add,
    /// Pop `b`, pop `a`, push `a - b`.
    Sub,
    /// Replace the top by its negative.
    Neg,
    /// Replace the top by its conjugate.
    Conj,
    /// Replace the top by its inverse.
    Inv,
}

impl Step {
    /// Number of elements the step pops.
    const fn arity(self) -> usize {
        match self {
            Self::Input(_) => 0,
            Self::Neg | Self::Conj | Self::Inv => 1,
            Self::Mul | Self::Add | Self::Sub => 2,
        }
    }

    const fn is_binary(self) -> bool {
        self.arity() == 2
    }
}

/// The position of a bad step (or a bad character of a text) and the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpressionError {
    /// Index of the step, or byte index in a text.
    pub position: usize,
    /// What is wrong.
    pub reason: &'static str,
}

impl fmt::Display for ExpressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expression error at {}: {}", self.position, self.reason)
    }
}

impl core::error::Error for ExpressionError {}

const fn bad(position: usize, reason: &'static str) -> ExpressionError {
    ExpressionError { position, reason }
}

/// Checks `steps` and returns the stack size (in elements) that [`evaluate`] needs.
/// `input_count` is the number of inputs; an `Input(k)` with `k >= input_count` is an error.
///
/// # Usage
///
/// Check a postfix expression before allocating or reserving its caller-owned evaluation stack.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::{Step, check_expression};
/// let steps = [Step::Input(0), Step::Input(1), Step::Mul];
/// assert_eq!(check_expression(&steps, 2), Ok(2));
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#check_expression`
///
/// # See also
///
/// [`evaluate`], [`parse_expression`].
///
/// # Errors
/// [`ExpressionError`] with the position of the bad step: too few elements on the stack, an input
/// out of range, or (position `steps.len()`) a final stack that does not hold exactly one element.
pub fn check_expression(steps: &[Step], input_count: usize) -> Result<usize, ExpressionError> {
    let mut depth = 0usize;
    let mut max = 0usize;
    for (i, s) in steps.iter().enumerate() {
        if matches!(*s, Step::Input(k) if k >= input_count) {
            return Err(bad(i, "input number out of range"));
        }
        if depth < s.arity() {
            return Err(bad(i, "too few elements on the stack"));
        }
        depth = depth - s.arity() + 1;
        max = max.max(depth);
    }
    if depth == 1 {
        Ok(max)
    } else {
        Err(bad(
            steps.len(),
            "the expression must leave exactly one element",
        ))
    }
}

/// A coefficient type that [`evaluate`] runs on: `i64`, `f32`, `f64`, [`crate::Fraction`],
/// [`crate::Surd`] and (feature `exact`) `BigRatio`. Not meant to be implemented elsewhere.
pub trait Evaluate: Clone {
    /// The value 0.
    fn ev_zero() -> Self;
    /// Checks one input element.
    ///
    /// # Errors
    /// [`Error`] for a wrong length or an invalid coefficient.
    fn ev_check(sig: &Signature, x: &[Self]) -> Result<(), Error>;
    /// Product `a b` into `out`.
    ///
    /// # Errors
    /// [`Error`] on a range failure.
    fn ev_mul(sig: &Signature, a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error>;
    /// Sum `a + b` into `out`.
    ///
    /// # Errors
    /// [`Error`] on a range failure.
    fn ev_add(a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error>;
    /// Difference `a - b` into `out`.
    ///
    /// # Errors
    /// [`Error`] on a range failure.
    fn ev_sub(a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error>;
    /// Negative of `a` into `out`.
    ///
    /// # Errors
    /// [`Error`] on a range failure.
    fn ev_neg(a: &[Self], out: &mut [Self]) -> Result<(), Error>;
    /// Conjugate of `a` into `out`.
    ///
    /// # Errors
    /// [`Error`] on a range failure.
    fn ev_conj(sig: &Signature, a: &[Self], out: &mut [Self]) -> Result<(), Error>;
    /// Inverse of `a` into `out`.
    ///
    /// # Errors
    /// [`Error`] when the inverse does not exist or does not fit.
    fn ev_inv(sig: &Signature, a: &[Self], out: &mut [Self]) -> Result<(), Error>;
}

fn zip3<S: Clone>(
    a: &[S],
    b: &[S],
    out: &mut [S],
    f: impl Fn(&S, &S) -> Option<S>,
) -> Result<(), Error> {
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = fit(f(x, y))?;
    }
    Ok(())
}

impl<S: ExactScalar> Evaluate for S {
    fn ev_zero() -> Self {
        S::exact_zero()
    }
    fn ev_check(sig: &Signature, x: &[Self]) -> Result<(), Error> {
        check_exact(sig, "input", x)
    }
    fn ev_mul(sig: &Signature, a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error> {
        mul_exact(sig, a, b, out)
    }
    fn ev_add(a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error> {
        zip3(a, b, out, S::exact_add)
    }
    fn ev_sub(a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error> {
        zip3(a, b, out, S::exact_sub)
    }
    fn ev_neg(a: &[Self], out: &mut [Self]) -> Result<(), Error> {
        for (o, x) in out.iter_mut().zip(a) {
            *o = fit(x.exact_neg())?;
        }
        Ok(())
    }
    fn ev_conj(sig: &Signature, a: &[Self], out: &mut [Self]) -> Result<(), Error> {
        conj_exact(sig, a, out)
    }
    fn ev_inv(sig: &Signature, a: &[Self], out: &mut [Self]) -> Result<(), Error> {
        division::inverse_exact(sig, a, out)
    }
}

macro_rules! impl_evaluate_float {
    ($t:ty) => {
        impl Evaluate for $t {
            fn ev_zero() -> Self {
                0.0
            }
            fn ev_check(sig: &Signature, x: &[Self]) -> Result<(), Error> {
                check_element(sig, "input", x)
            }
            fn ev_mul(
                sig: &Signature,
                a: &[Self],
                b: &[Self],
                out: &mut [Self],
            ) -> Result<(), Error> {
                cd::mul(sig, a, b, out)
            }
            fn ev_add(a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error> {
                zip3(a, b, out, |x, y| crate::Scalar::checked_add(*x, *y))
            }
            fn ev_sub(a: &[Self], b: &[Self], out: &mut [Self]) -> Result<(), Error> {
                zip3(a, b, out, |x, y| crate::Scalar::checked_sub(*x, *y))
            }
            fn ev_neg(a: &[Self], out: &mut [Self]) -> Result<(), Error> {
                for (o, x) in out.iter_mut().zip(a) {
                    *o = -*x;
                }
                Ok(())
            }
            fn ev_conj(sig: &Signature, a: &[Self], out: &mut [Self]) -> Result<(), Error> {
                cd::conj(sig, a, out)
            }
            fn ev_inv(sig: &Signature, a: &[Self], out: &mut [Self]) -> Result<(), Error> {
                division::inverse(sig, a, out)
            }
        }
    };
}

impl_evaluate_float!(f32);
impl_evaluate_float!(f64);

fn slot<S>(stack: &[S], index: usize, dim: usize) -> Result<&[S], Error> {
    index
        .checked_mul(dim)
        .and_then(|from| stack.get(from..from + dim))
        .ok_or_else(|| invalid("stack", "too small for the expression"))
}

fn slot_mut<S>(stack: &mut [S], index: usize, dim: usize) -> Result<&mut [S], Error> {
    index
        .checked_mul(dim)
        .and_then(|from| stack.get_mut(from..from + dim))
        .ok_or_else(|| invalid("stack", "too small for the expression"))
}

/// Evaluates `steps` on `inputs` (each of length `sig.dim()`). `stack` holds
/// `check_expression(..)? * sig.dim()` elements; `out` receives the result.
///
/// # Usage
///
/// Evaluate the explicit order of operations with coefficients of one supported number type. Stack capacity is measured in coefficients, not algebra elements.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, expression::{Step, evaluate}};
/// let steps = [Step::Input(0), Step::Input(1), Step::Mul];
/// let mut stack = [0i64; 2];
/// let mut out = [0i64; 1];
/// evaluate(&Signature::REAL, &steps, &[&[2i64], &[3i64]], &mut stack, &mut out).unwrap();
/// assert_eq!(out, [6]);
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#evaluate`
///
/// # See also
///
/// [`check_expression`], [`Step`].
///
/// # Errors
/// [`Error::InvalidInput`] for a bad expression, a short stack or output, a missing input or an
/// invalid input; [`Error::NoValue`] when a step has no value or does not fit.
pub fn evaluate<S: Evaluate>(
    sig: &Signature,
    steps: &[Step],
    inputs: &[&[S]],
    stack: &mut [S],
    out: &mut [S],
) -> Result<(), Error> {
    let dim = sig.dim();
    let depth = check_expression(steps, inputs.len()).map_err(|e| invalid("steps", e.reason))?;
    check_out(out, dim)?;
    if stack.len() < depth * dim {
        return Err(invalid("stack", "too small for the expression"));
    }
    for x in inputs {
        S::ev_check(sig, x)?;
    }
    let mut sp = 0usize;
    let mut tmp: [S; MAX_DIM] = core::array::from_fn(|_| S::ev_zero());
    for s in steps {
        match *s {
            Step::Input(k) => {
                let x = inputs.get(k).ok_or_else(|| invalid("inputs", "missing"))?;
                slot_mut(stack, sp, dim)?.clone_from_slice(x);
                sp += 1;
            }
            Step::Mul | Step::Add | Step::Sub => {
                let a = slot(stack, sp - 2, dim)?;
                let b = slot(stack, sp - 1, dim)?;
                let t = tmp
                    .get_mut(..dim)
                    .ok_or_else(|| invalid("sig", "too large"))?;
                match *s {
                    Step::Mul => S::ev_mul(sig, a, b, t)?,
                    Step::Add => S::ev_add(a, b, t)?,
                    _ => S::ev_sub(a, b, t)?,
                }
                sp -= 1;
                slot_mut(stack, sp - 1, dim)?.clone_from_slice(t);
            }
            Step::Neg | Step::Conj | Step::Inv => {
                let a = slot(stack, sp - 1, dim)?;
                let t = tmp
                    .get_mut(..dim)
                    .ok_or_else(|| invalid("sig", "too large"))?;
                match *s {
                    Step::Neg => S::ev_neg(a, t)?,
                    Step::Conj => S::ev_conj(sig, a, t)?,
                    _ => S::ev_inv(sig, a, t)?,
                }
                slot_mut(stack, sp - 1, dim)?.clone_from_slice(t);
            }
        }
    }
    let res = slot(stack, 0, dim)?;
    let dest = out
        .get_mut(..dim)
        .ok_or_else(|| invalid("out", "too short"))?;
    dest.clone_from_slice(res);
    Ok(())
}

/// The number of steps of a bracketing of `n` factors (`2n - 1`), after checking `n` and `out`.
fn bracket_len(n: usize, out: &[Step]) -> Result<usize, ExpressionError> {
    if n == 0 {
        return Err(bad(0, "at least one factor is needed"));
    }
    let len = n
        .checked_mul(2)
        .map(|v| v - 1)
        .ok_or_else(|| bad(0, "too many factors"))?;
    if out.len() < len {
        return Err(bad(out.len(), "output too short"));
    }
    Ok(len)
}

/// Writes `((x0 x1) x2) ...` of `n` factors into `out`; returns the number of steps.
///
/// # Usage
///
/// Build the order that multiplies the accumulated left product by the next factor. Reserve at least `2 * n - 1` steps.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::{Step, left_bracketing};
/// let mut steps = [Step::Mul; 5];
/// assert_eq!(left_bracketing(3, &mut steps), Ok(5));
/// assert_eq!(steps, [Step::Input(0), Step::Input(1), Step::Mul, Step::Input(2), Step::Mul]);
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#left_bracketing`
///
/// # See also
///
/// [`right_bracketing`], [`balanced_bracketing`], [`next_bracketing`].
///
/// # Errors
/// [`ExpressionError`] for `n == 0` or a short `out`.
pub fn left_bracketing(n: usize, out: &mut [Step]) -> Result<usize, ExpressionError> {
    let len = bracket_len(n, out)?;
    for (i, o) in out.iter_mut().take(len).enumerate() {
        *o = if i == 0 {
            Step::Input(0)
        } else if i % 2 == 1 {
            Step::Input(i / 2 + 1)
        } else {
            Step::Mul
        };
    }
    Ok(len)
}

/// Writes `x0 (x1 (x2 ...))` of `n` factors into `out`; returns the number of steps.
///
/// # Usage
///
/// Build the first word in the bracketing walk. Reserve at least `2 * n - 1` steps.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::{Step, right_bracketing};
/// let mut steps = [Step::Mul; 5];
/// assert_eq!(right_bracketing(3, &mut steps), Ok(5));
/// assert_eq!(steps, [Step::Input(0), Step::Input(1), Step::Input(2), Step::Mul, Step::Mul]);
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#right_bracketing`
///
/// # See also
///
/// [`left_bracketing`], [`next_bracketing`].
///
/// # Errors
/// [`ExpressionError`] for `n == 0` or a short `out`.
pub fn right_bracketing(n: usize, out: &mut [Step]) -> Result<usize, ExpressionError> {
    let len = bracket_len(n, out)?;
    for (i, o) in out.iter_mut().take(len).enumerate() {
        *o = if i < n { Step::Input(i) } else { Step::Mul };
    }
    Ok(len)
}

/// Fills a balanced tree over the factors `first..first + n` at `out[pos..]`; returns the end.
fn fill_balanced(first: usize, n: usize, out: &mut [Step], pos: usize) -> Option<usize> {
    if n == 1 {
        *out.get_mut(pos)? = Step::Input(first);
        return Some(pos + 1);
    }
    let half = n / 2;
    let mid = fill_balanced(first, half, out, pos)?;
    let end = fill_balanced(first + half, n - half, out, mid)?;
    *out.get_mut(end)? = Step::Mul;
    Some(end + 1)
}

/// Writes the bracketing that splits the factors in halves (the left half gets `n / 2`) at every
/// level; returns the number of steps.
///
/// # Usage
///
/// Build a product tree whose two subtrees divide the factors as evenly as possible. Reserve at least `2 * n - 1` steps.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::{Step, balanced_bracketing, check_expression};
/// let mut steps = [Step::Mul; 7];
/// assert_eq!(balanced_bracketing(4, &mut steps), Ok(7));
/// assert_eq!(check_expression(&steps, 4), Ok(3));
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#balanced_bracketing`
///
/// # See also
///
/// [`left_bracketing`], [`right_bracketing`].
///
/// # Errors
/// [`ExpressionError`] for `n == 0` or a short `out`.
pub fn balanced_bracketing(n: usize, out: &mut [Step]) -> Result<usize, ExpressionError> {
    bracket_len(n, out)?;
    fill_balanced(0, n, out, 0).ok_or_else(|| bad(0, "output too short"))
}

/// The number of bracketings of `n` factors: the Catalan number `C(n - 1)`; `None` for `n == 0` or
/// when it does not fit `u64`.
/// # Usage
///
/// Count the possible product trees without constructing them. The recurrence uses checked arithmetic and returns `None` when the count exceeds `u64`.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::bracketing_count;
/// assert_eq!(bracketing_count(4), Some(5));
/// assert_eq!(bracketing_count(0), None);
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#bracketing_count`
///
/// # See also
///
/// [`next_bracketing`], [`right_bracketing`].
///
#[must_use]
pub fn bracketing_count(n: usize) -> Option<u64> {
    let k = n.checked_sub(1)?;
    let mut c: u128 = 1;
    for i in 0..k {
        let i = u128::try_from(i).ok()?;
        c = c.checked_mul(2 * (2 * i + 1))? / (i + 2);
        if c > u128::from(u64::MAX) {
            return None;
        }
    }
    u64::try_from(c).ok()
}

/// Replaces `word` (a bracketing of `n` factors, see the module doc) by the next one in the
/// documented order and renumbers the inputs. Returns `Ok(false)` and leaves `word` unchanged when
/// it is the last one ([`left_bracketing`]).
///
/// # Usage
///
/// Start with a word from [`right_bracketing`] and call this function until it returns `false`. Only the returned prefix of a bracketing buffer belongs to the word.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::{Step, right_bracketing, next_bracketing};
/// let mut steps = [Step::Mul; 5];
/// right_bracketing(3, &mut steps).unwrap();
/// assert_eq!(next_bracketing(&mut steps), Ok(true));
/// assert_eq!(next_bracketing(&mut steps), Ok(false));
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#next_bracketing`
///
/// # See also
///
/// [`bracketing_count`], [`left_bracketing`].
///
/// # Errors
/// [`ExpressionError`] when `word` is not a bracketing: a step other than `Input` or `Mul`, or a
/// bad shape.
pub fn next_bracketing(word: &mut [Step]) -> Result<bool, ExpressionError> {
    // height = Inputs minus Muls so far; a bracketing keeps it at 1 or more and ends at 1.
    let mut height = 0usize;
    let mut best: Option<(usize, usize)> = None; // (position, leaves in the rest)
    for (p, s) in word.iter().enumerate() {
        match s {
            Step::Input(_) => {
                // Try Mul at p: needs height >= 2 before it.
                if height >= 2 {
                    let h = height - 1;
                    let r = word.len() - p - 1;
                    // a leaves and r - a muls: h + a - (r - a) == 1
                    let candidate = (r + 1)
                        .checked_sub(h)
                        .filter(|two_a| two_a % 2 == 0 && two_a / 2 <= r);
                    if let Some(two_a) = candidate {
                        best = Some((p, two_a / 2));
                    }
                }
                height += 1;
            }
            Step::Mul => {
                if height < 2 {
                    return Err(bad(p, "not a bracketing"));
                }
                height -= 1;
            }
            _ => return Err(bad(p, "not a bracketing: only Input and Mul steps")),
        }
    }
    if height != 1 {
        return Err(bad(word.len(), "not a bracketing"));
    }
    let Some((p, leaves)) = best else {
        return Ok(false);
    };
    for (i, s) in word.iter_mut().enumerate().skip(p) {
        *s = if i == p || i > p + leaves {
            Step::Mul
        } else {
            Step::Input(0)
        };
    }
    let mut k = 0;
    for s in word.iter_mut() {
        if matches!(s, Step::Input(_)) {
            *s = Step::Input(k);
            k += 1;
        }
    }
    Ok(true)
}

fn subtree_start(steps: &[Step], end: usize) -> Option<usize> {
    let mut need = 1usize;
    let mut i = end;
    loop {
        need = need - 1 + steps.get(i)?.arity();
        if need == 0 {
            return Some(i);
        }
        i = i.checked_sub(1)?;
    }
}

fn write_operand<W: fmt::Write>(
    steps: &[Step],
    end: usize,
    f: &mut W,
) -> Result<(), ExpressionError> {
    let wrap = steps.get(end).is_some_and(|s| s.is_binary());
    if wrap {
        f.write_char('(').map_err(|_| bad(end, "write failed"))?;
    }
    write_node(steps, end, f)?;
    if wrap {
        f.write_char(')').map_err(|_| bad(end, "write failed"))?;
    }
    Ok(())
}

fn write_node<W: fmt::Write>(steps: &[Step], end: usize, f: &mut W) -> Result<(), ExpressionError> {
    let err = |_| bad(end, "write failed");
    let step = *steps.get(end).ok_or_else(|| bad(end, "no step"))?;
    match step {
        Step::Input(k) => write!(f, "x{k}").map_err(err),
        Step::Neg => {
            f.write_char('-').map_err(err)?;
            write_operand(steps, end - 1, f)
        }
        Step::Conj | Step::Inv => {
            f.write_str(if step == Step::Conj { "conj(" } else { "inv(" })
                .map_err(err)?;
            write_node(steps, end - 1, f)?;
            f.write_char(')').map_err(err)
        }
        Step::Mul | Step::Add | Step::Sub => {
            let right_end = end - 1;
            let right_start =
                subtree_start(steps, right_end).ok_or_else(|| bad(end, "bad shape"))?;
            let left_end = right_start
                .checked_sub(1)
                .ok_or_else(|| bad(end, "bad shape"))?;
            write_operand(steps, left_end, f)?;
            let c = match step {
                Step::Mul => '*',
                Step::Add => '+',
                _ => '-',
            };
            f.write_char(c).map_err(err)?;
            write_operand(steps, right_end, f)
        }
    }
}

/// Writes `steps` as text, with brackets around every operand that is a binary operation.
///
/// # Usage
///
/// Write a valid postfix expression to any [`core::fmt::Write`] destination. Explicit brackets preserve the expression tree when the text is parsed again.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::{Step, write_expression};
/// let steps = [Step::Input(0), Step::Input(1), Step::Mul];
/// let mut text = String::new();
/// write_expression(&steps, &mut text).unwrap();
/// assert_eq!(text, "x0*x1");
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#write_expression`
///
/// # See also
///
/// [`parse_expression`], [`check_expression`].
///
/// # Errors
/// [`ExpressionError`] when `steps` is not a valid expression or the writer fails.
pub fn write_expression<W: fmt::Write>(steps: &[Step], f: &mut W) -> Result<(), ExpressionError> {
    check_expression(steps, usize::MAX)?;
    write_node(steps, steps.len() - 1, f)
}

const MAX_DEPTH: usize = 64;

struct Parser<'a> {
    text: &'a [u8],
    pos: usize,
    out: &'a mut [Step],
    len: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.pos).copied()
    }

    fn push(&mut self, s: Step) -> Result<(), ExpressionError> {
        let at = self.pos;
        let slot = self
            .out
            .get_mut(self.len)
            .ok_or_else(|| bad(at, "output too short"))?;
        *slot = s;
        self.len += 1;
        Ok(())
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, c: u8, reason: &'static str) -> Result<(), ExpressionError> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(bad(self.pos, reason))
        }
    }

    fn expr(&mut self, depth: usize) -> Result<(), ExpressionError> {
        self.term(depth)?;
        loop {
            let step = match self.peek() {
                Some(b'+') => Step::Add,
                Some(b'-') => Step::Sub,
                _ => return Ok(()),
            };
            self.pos += 1;
            self.term(depth)?;
            self.push(step)?;
        }
    }

    fn term(&mut self, depth: usize) -> Result<(), ExpressionError> {
        self.factor(depth)?;
        if self.eat(b'*') {
            self.factor(depth)?;
            self.push(Step::Mul)?;
            if self.peek() == Some(b'*') {
                return Err(bad(self.pos, "a product of three factors needs brackets"));
            }
        }
        Ok(())
    }

    fn keyword(&mut self, word: &[u8]) -> bool {
        if self
            .text
            .get(self.pos..)
            .is_some_and(|r| r.starts_with(word))
        {
            self.pos += word.len();
            true
        } else {
            false
        }
    }

    fn factor(&mut self, depth: usize) -> Result<(), ExpressionError> {
        if depth >= MAX_DEPTH {
            return Err(bad(self.pos, "brackets nested too deep"));
        }
        if self.eat(b'-') {
            self.factor(depth + 1)?;
            return self.push(Step::Neg);
        }
        if self.eat(b'(') {
            self.expr(depth + 1)?;
            return self.expect(b')', "expected a closing bracket");
        }
        for (word, step) in [(&b"conj("[..], Step::Conj), (&b"inv("[..], Step::Inv)] {
            if self.keyword(word) {
                self.expr(depth + 1)?;
                self.expect(b')', "expected a closing bracket")?;
                return self.push(step);
            }
        }
        if self.eat(b'x') {
            let start = self.pos;
            let mut k = 0usize;
            while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
                k = k
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(usize::from(d - b'0')))
                    .ok_or_else(|| bad(start, "input number too large"))?;
                self.pos += 1;
            }
            if self.pos == start {
                return Err(bad(start, "expected digits after x"));
            }
            return self.push(Step::Input(k));
        }
        Err(bad(
            self.pos,
            "expected x<number>, a bracket, -, conj( or inv(",
        ))
    }
}

/// Parses `text` into `out`; returns the number of steps. See the module doc for the grammar.
///
/// # Usage
///
/// Parse bracketed text into a caller-owned step buffer. Use the returned prefix length; any remaining buffer entries are outside the expression.
///
/// # Examples
/// ```
/// use ricemath_algebras::expression::{Step, parse_expression};
/// let mut steps = [Step::Mul; 5];
/// assert_eq!(parse_expression("(x0*x1)*x2", &mut steps), Ok(5));
/// assert_eq!(steps, [Step::Input(0), Step::Input(1), Step::Mul, Step::Input(2), Step::Mul]);
/// ```
///
/// # References
///
/// - method: `docs/methods/expression.md#parse_expression`
///
/// # See also
///
/// [`write_expression`], [`check_expression`].
///
/// # Errors
/// [`ExpressionError`] with the byte position of the problem, for example a product of three
/// factors without brackets, a short `out` or text after the expression.
pub fn parse_expression(text: &str, out: &mut [Step]) -> Result<usize, ExpressionError> {
    let mut p = Parser {
        text: text.as_bytes(),
        pos: 0,
        out,
        len: 0,
    };
    p.expr(0)?;
    if p.pos != p.text.len() {
        return Err(bad(p.pos, "unexpected text after the expression"));
    }
    Ok(p.len)
}
