!> Exact fractions, big fractions, interval bounds, fast products, rotations with uncertainty and
!> octonion tables of ricemath-algebras, over the C library (capi/). Every routine ends with `err`
!> (see module ricemath_algebras). A fraction is a pair of 64-bit integers num/den; a result that
!> needs more than 64 bits is the error RM_NO_VALUE. An interval list is an array a(2, n) with the
!> bounds lo = a(1, k) and hi = a(2, k). A covariance of a rotation is 3 by 3 in the unit of the
!> input squared; the routines with `_u` answer the value and its covariance.
module ricemath_algebras_hyper
  use, intrinsic :: iso_c_binding
  use ricemath_algebras
  implicit none
  private
  public :: rm_ratio_new, rm_ratio_inverse, rm_exact_mul, rm_exact_conj, rm_exact_norm
  public :: rm_big_ratio_normalize, rm_big_ratio_quotient
  public :: rm_interval_mul, rm_interval_inverse, rm_interval_norm
  public :: rm_quaternion_mul, rm_octonion_mul, rm_split_octonion_mul
  public :: rm_octonion_table_product
  public :: rm_rotate, rm_rotation_to_matrix, rm_from_axis_angle, rm_angle_between, rm_slerp
  public :: rm_rotation_from_matrix, rm_to_axis_angle, rm_from_rotation_vector, rm_to_rotation_vector
  public :: rm_from_euler, rm_to_euler, rm_mean_rotation
  public :: rm_rotate_u, rm_compose_u, rm_inverse_rotation_u, rm_mul_u
  public :: rm_associator_exact, rm_inverse_exact, rm_div_right_exact, rm_div_left_exact
  public :: rm_zero_divisor_quartic, rm_left_determinant
  public :: rm_div_right_u, rm_div_left_u, rm_evaluate_u

  public :: rm_bracketing_length
  public :: rm_check_expression
  public :: rm_left_bracketing
  public :: rm_right_bracketing
  public :: rm_balanced_bracketing
  public :: rm_bracketing_count
  public :: rm_next_bracketing
  public :: rm_conj_interval
  public :: rm_associator_interval
  public :: rm_evaluate_interval
  public :: rm_product_all_orders_interval

  interface
    integer(c_int32_t) function c_f_ratio(op, num, den, onum, oden, detail) bind(c, name='rm_f_ratio')
      import
      integer(c_int32_t), value :: op
      integer(c_int64_t), value :: num, den
      integer(c_int64_t), intent(inout) :: onum, oden
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_f_exact(op, sig, n_sig, anum, aden, na, bnum, bden, nb, onum, oden, &
      n_out, detail) bind(c, name='rm_f_exact')
      import
      integer(c_int32_t), value :: op
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int64_t), intent(in) :: anum(*), aden(*)
      integer(c_size_t), value :: na
      integer(c_int64_t), intent(in) :: bnum(*), bden(*)
      integer(c_size_t), value :: nb
      integer(c_int64_t), intent(inout) :: onum(*), oden(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_big_normalize(x, out, cap, needed, detail) &
      bind(c, name='rm_algebras_big_ratio_normalize')
      import
      character(kind=c_char), intent(in) :: x(*)
      character(kind=c_char), intent(inout) :: out(*)
      integer(c_size_t), value :: cap
      integer(c_size_t), intent(inout) :: needed
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_big_quotient(x, y, out, cap, needed, detail) &
      bind(c, name='rm_algebras_big_ratio_quotient')
      import
      character(kind=c_char), intent(in) :: x(*), y(*)
      character(kind=c_char), intent(inout) :: out(*)
      integer(c_size_t), value :: cap
      integer(c_size_t), intent(inout) :: needed
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_interval_mul(sig, n_sig, a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_interval_mul')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: n_a, n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_interval_inverse(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_interval_inverse')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_interval_norm(sig, n_sig, a, n_a, out, detail) &
      bind(c, name='rm_algebras_interval_norm')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_quaternion_mul(a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_quaternion_mul')
      import
      real(c_double), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: n_a, n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_mul(a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_octonion_mul')
      import
      real(c_double), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: n_a, n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_octonion_mul(a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_split_octonion_mul')
      import
      real(c_double), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: n_a, n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_table(table, i, j, sign, index, detail) &
      bind(c, name='rm_algebras_octonion_table_product')
      import
      integer(c_int32_t), value :: table
      integer(c_size_t), value :: i, j
      integer(c_int8_t), intent(inout) :: sign
      integer(c_size_t), intent(inout) :: index
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_rotate(q, v, out, detail) bind(c, name='rm_algebras_rotate')
      import
      real(c_double), intent(in) :: q(*), v(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_rotation_to_matrix(q, out, detail) &
      bind(c, name='rm_algebras_rotation_to_matrix')
      import
      real(c_double), intent(in) :: q(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_from_axis_angle(axis, angle, out, detail) &
      bind(c, name='rm_algebras_from_axis_angle')
      import
      real(c_double), intent(in) :: axis(*)
      real(c_double), value :: angle
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_angle_between(a, b, out, detail) &
      bind(c, name='rm_algebras_angle_between')
      import
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_slerp(a, b, t, out, detail) bind(c, name='rm_algebras_slerp')
      import
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_rotation_from_matrix(m, out, detail) bind(c, name='rm_algebras_rotation_from_matrix')
      import
      real(c_double), intent(in) :: m(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_to_axis_angle(q, axis, angle, detail) bind(c, name='rm_algebras_to_axis_angle')
      import
      real(c_double), intent(in) :: q(*)
      real(c_double), intent(inout) :: axis(*), angle
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_from_rotation_vector(v, out, detail) &
      bind(c, name='rm_algebras_from_rotation_vector')
      import
      real(c_double), intent(in) :: v(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_to_rotation_vector(q, out, detail) bind(c, name='rm_algebras_to_rotation_vector')
      import
      real(c_double), intent(in) :: q(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_from_euler(angles, order, out, detail) bind(c, name='rm_algebras_from_euler')
      import
      real(c_double), intent(in) :: angles(*)
      integer(c_int32_t), value :: order
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_to_euler(q, order, angles, gimbal, detail) bind(c, name='rm_algebras_to_euler')
      import
      real(c_double), intent(in) :: q(*)
      integer(c_int32_t), value :: order
      real(c_double), intent(inout) :: angles(*)
      integer(c_int32_t), intent(inout) :: gimbal
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mean_rotation(qs, w, n, out, detail) bind(c, name='rm_algebras_mean_rotation')
      import
      real(c_double), intent(in) :: qs(*), w(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_rotate_u(q, cq, v, cv, out, cov, detail) &
      bind(c, name='rm_algebras_rotate_u')
      import
      real(c_double), intent(in) :: q(*), cq(*), v(*), cv(*)
      real(c_double), intent(inout) :: out(*), cov(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_compose_u(a, ca, b, cb, out, cov, detail) &
      bind(c, name='rm_algebras_compose_u')
      import
      real(c_double), intent(in) :: a(*), ca(*), b(*), cb(*)
      real(c_double), intent(inout) :: out(*), cov(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_inverse_rotation_u(q, cq, out, cov, detail) &
      bind(c, name='rm_algebras_inverse_rotation_u')
      import
      real(c_double), intent(in) :: q(*), cq(*)
      real(c_double), intent(inout) :: out(*), cov(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mul_u(sig, n_sig, a, ca, b, cb, out, cov, detail) &
      bind(c, name='rm_algebras_mul_u')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*), ca(*), b(*), cb(*)
      real(c_double), intent(inout) :: out(*), cov(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_f_exact_more(op, sig, n_sig, anum, aden, na, bnum, bden, nb, cnum, cden, &
      nc, onum, oden, n_out, detail) bind(c, name='rm_f_exact_more')
      import
      integer(c_int32_t), value :: op
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int64_t), intent(in) :: anum(*), aden(*)
      integer(c_size_t), value :: na
      integer(c_int64_t), intent(in) :: bnum(*), bden(*)
      integer(c_size_t), value :: nb
      integer(c_int64_t), intent(in) :: cnum(*), cden(*)
      integer(c_size_t), value :: nc
      integer(c_int64_t), intent(inout) :: onum(*), oden(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_div_right_u(sig, n_sig, a, ca, b, cb, out, cov, detail) &
      bind(c, name='rm_algebras_div_right_u')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*), ca(*), b(*), cb(*)
      real(c_double), intent(inout) :: out(*), cov(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_div_left_u(sig, n_sig, a, ca, b, cb, out, cov, detail) &
      bind(c, name='rm_algebras_div_left_u')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*), ca(*), b(*), cb(*)
      real(c_double), intent(inout) :: out(*), cov(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_evaluate_u(sig, n_sig, steps, n_steps, inputs, covs, count, out, cov, &
      detail) bind(c, name='rm_algebras_evaluate_u')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int32_t), intent(in) :: steps(*)
      integer(c_size_t), value :: n_steps
      real(c_double), intent(in) :: inputs(*), covs(*)
      integer(c_size_t), value :: count
      real(c_double), intent(inout) :: out(*), cov(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_bracketing_length(n, out, detail) &
      bind(c, name='rm_algebras_bracketing_length')
      import
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_bracketing_count(n, out, detail) &
      bind(c, name='rm_algebras_bracketing_count')
      import
      integer(c_size_t), value :: n
      integer(c_int64_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_left_bracketing(n, out, n_out, written, detail) &
      bind(c, name='rm_algebras_left_bracketing')
      import
      integer(c_size_t), value :: n, n_out
      integer(c_int32_t), intent(inout) :: out(*)
      integer(c_size_t), intent(inout) :: written
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_right_bracketing(n, out, n_out, written, detail) &
      bind(c, name='rm_algebras_right_bracketing')
      import
      integer(c_size_t), value :: n, n_out
      integer(c_int32_t), intent(inout) :: out(*)
      integer(c_size_t), intent(inout) :: written
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_balanced_bracketing(n, out, n_out, written, detail) &
      bind(c, name='rm_algebras_balanced_bracketing')
      import
      integer(c_size_t), value :: n, n_out
      integer(c_int32_t), intent(inout) :: out(*)
      integer(c_size_t), intent(inout) :: written
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_check_expression(steps, n_steps, input_count, stack, detail) &
      bind(c, name='rm_algebras_check_expression')
      import
      integer(c_int32_t), intent(in) :: steps(*)
      integer(c_size_t), value :: n_steps, input_count
      integer(c_size_t), intent(inout) :: stack
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_next_bracketing(word, n_word, more, detail) &
      bind(c, name='rm_algebras_next_bracketing')
      import
      integer(c_int32_t), intent(inout) :: word(*)
      integer(c_size_t), value :: n_word
      integer(c_int32_t), intent(inout) :: more
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_conj_interval(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_conj_interval')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig, n_out
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_associator_interval(sig, n_sig, a, n_a, b, n_b, c, n_c, out, &
      n_out, detail) &
      bind(c, name='rm_algebras_associator_interval')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig, n_out
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: n_c
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_evaluate_interval(sig, n_sig, steps, n_steps, inputs, n_inputs, &
      input_count, out, n_out, detail) &
      bind(c, name='rm_algebras_evaluate_interval')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig, n_out
      integer(c_int32_t), intent(in) :: steps(*)
      integer(c_size_t), value :: n_steps
      real(c_double), intent(in) :: inputs(*)
      integer(c_size_t), value :: n_inputs
      integer(c_size_t), value :: input_count
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_product_all_orders_interval(sig, n_sig, factors, n_factors, &
      factor_count, out, n_out, detail) &
      bind(c, name='rm_algebras_product_all_orders_interval')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig, n_out
      real(c_double), intent(in) :: factors(*)
      integer(c_size_t), value :: n_factors
      integer(c_size_t), value :: factor_count
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
  end interface

contains

  subroutine bad_size(err, field, position, reason)
    type(rm_error), intent(inout) :: err
    character(len=*), intent(in) :: field, reason
    integer, intent(in) :: position
    err%code = RM_INVALID_INPUT + 256 * position
    err%kind = RM_INVALID_INPUT
    err%position = position
    err%field = field
    err%reason = reason
  end subroutine

  !> Lowest terms of num/den.
  subroutine rm_ratio_new(num, den, onum, oden, err)
    integer(c_int64_t), intent(in) :: num, den
    integer(c_int64_t), intent(inout) :: onum, oden
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_f_ratio(0_c_int32_t, num, den, onum, oden, detail), detail, err)
  end subroutine

  !> Exact inverse den/num; zero is RM_NO_VALUE.
  subroutine rm_ratio_inverse(num, den, onum, oden, err)
    integer(c_int64_t), intent(in) :: num, den
    integer(c_int64_t), intent(inout) :: onum, oden
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_f_ratio(1_c_int32_t, num, den, onum, oden, detail), detail, err)
  end subroutine

  !> Exact product; each array holds 2**size(sig) fractions.
  subroutine rm_exact_mul(sig, anum, aden, bnum, bden, onum, oden, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:), bnum(:), bden(:)
    integer(c_int64_t), intent(inout) :: onum(:), oden(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(anum) /= size(aden) .or. size(bnum) /= size(bden) .or. size(onum) /= size(oden)) then
      call bad_size(err, 'a', 2, 'numerators and denominators must have the same size')
      return
    end if
    call finish(c_f_exact(0_c_int32_t, gammas(sig), size(sig, kind=c_size_t), anum, aden, &
      size(anum, kind=c_size_t), bnum, bden, size(bnum, kind=c_size_t), onum, oden, &
      size(onum, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Exact conjugate.
  subroutine rm_exact_conj(sig, anum, aden, onum, oden, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:)
    integer(c_int64_t), intent(inout) :: onum(:), oden(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(anum) /= size(aden) .or. size(onum) /= size(oden)) then
      call bad_size(err, 'a', 2, 'numerators and denominators must have the same size')
      return
    end if
    call finish(c_f_exact(1_c_int32_t, gammas(sig), size(sig, kind=c_size_t), anum, aden, &
      size(anum, kind=c_size_t), anum, aden, 0_c_size_t, onum, oden, size(onum, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  !> Exact norm (unit: square of the unit of a).
  subroutine rm_exact_norm(sig, anum, aden, onum, oden, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:)
    integer(c_int64_t), intent(inout) :: onum, oden
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int64_t) :: tn(1), td(1)
    if (size(anum) /= size(aden)) then
      call bad_size(err, 'a', 2, 'numerators and denominators must have the same size')
      return
    end if
    tn = 0
    td = 1
    call finish(c_f_exact(2_c_int32_t, gammas(sig), size(sig, kind=c_size_t), anum, aden, &
      size(anum, kind=c_size_t), anum, aden, 0_c_size_t, tn, td, 1_c_size_t, detail), detail, err)
    if (err%code == RM_OK) then
      onum = tn(1)
      oden = td(1)
    end if
  end subroutine

  subroutine big_call(quotient, x, y, out, err)
    logical, intent(in) :: quotient
    character(len=*), intent(in) :: x, y
    character(len=:), allocatable, intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    character(kind=c_char), allocatable :: buf(:)
    integer(c_size_t) :: needed, cap
    integer(c_int32_t) :: code
    needed = 0
    allocate (buf(1))
    buf = c_null_char
    if (quotient) then
      code = c_big_quotient(trim(x)//c_null_char, trim(y)//c_null_char, buf, 0_c_size_t, needed, detail)
    else
      code = c_big_normalize(trim(x)//c_null_char, buf, 0_c_size_t, needed, detail)
    end if
    call finish(code, detail, err)
    if (err%code /= RM_OK) return
    cap = needed
    deallocate (buf)
    allocate (buf(cap + 1))
    buf = c_null_char
    if (quotient) then
      code = c_big_quotient(trim(x)//c_null_char, trim(y)//c_null_char, buf, cap, needed, detail)
    else
      code = c_big_normalize(trim(x)//c_null_char, buf, cap, needed, detail)
    end if
    call finish(code, detail, err)
    if (err%code /= RM_OK) return
    allocate (character(len=needed - 1) :: out)
    out = transfer(buf(1:needed - 1), out)
  end subroutine

  !> A big fraction is decimal text "p/q" or "p" of any length; the result is in lowest terms.
  subroutine rm_big_ratio_normalize(x, out, err)
    character(len=*), intent(in) :: x
    character(len=:), allocatable, intent(out) :: out
    type(rm_error), intent(out) :: err
    call big_call(.false., x, '', out, err)
  end subroutine

  !> Exact quotient x/y of two big fractions; y = 0 is RM_NO_VALUE.
  subroutine rm_big_ratio_quotient(x, y, out, err)
    character(len=*), intent(in) :: x, y
    character(len=:), allocatable, intent(out) :: out
    type(rm_error), intent(out) :: err
    call big_call(.true., x, y, out, err)
  end subroutine

  !> Interval product: out(:, k) holds the bounds lo, hi of component k (2**size(sig) of them).
  subroutine rm_interval_mul(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:, :), b(:, :)
    real(c_double), intent(inout) :: out(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a, 1) /= 2 .or. size(b, 1) /= 2 .or. size(out, 1) /= 2) then
      call bad_size(err, 'a', 2, 'an interval list has the shape (2, n)')
      return
    end if
    call finish(c_interval_mul(gammas(sig), size(sig, kind=c_size_t), a, size(a, 2, kind=c_size_t), &
      b, size(b, 2, kind=c_size_t), out, size(out, 2, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Interval inverse; RM_NO_VALUE when the norm interval holds 0.
  subroutine rm_interval_inverse(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:, :)
    real(c_double), intent(inout) :: out(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a, 1) /= 2 .or. size(out, 1) /= 2) then
      call bad_size(err, 'a', 2, 'an interval list has the shape (2, n)')
      return
    end if
    call finish(c_interval_inverse(gammas(sig), size(sig, kind=c_size_t), a, &
      size(a, 2, kind=c_size_t), out, size(out, 2, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Interval norm: out holds lo and hi.
  subroutine rm_interval_norm(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:, :)
    real(c_double), intent(inout) :: out(2)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a, 1) /= 2) then
      call bad_size(err, 'a', 2, 'an interval list has the shape (2, n)')
      return
    end if
    call finish(c_interval_norm(gammas(sig), size(sig, kind=c_size_t), a, size(a, 2, kind=c_size_t), &
      out, detail), detail, err)
  end subroutine

  subroutine rm_quaternion_mul(a, b, out, err)
    real(c_double), intent(in) :: a(:), b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_quaternion_mul(a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), out, &
      size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_octonion_mul(a, b, out, err)
    real(c_double), intent(in) :: a(:), b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_octonion_mul(a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), out, &
      size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_split_octonion_mul(a, b, out, err)
    real(c_double), intent(in) :: a(:), b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_split_octonion_mul(a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), out, &
      size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Table 0 (doubling) or 1 (cycling); i, j in 0..7; the product is sign * e(index).
  subroutine rm_octonion_table_product(table, i, j, sign, index, err)
    integer, intent(in) :: table, i, j
    integer, intent(inout) :: sign, index
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t) :: s
    integer(c_size_t) :: k
    s = 0_c_int8_t
    k = 0_c_size_t
    if (i < 0 .or. j < 0) then
      call bad_size(err, 'i', 2, 'an index is 0 or more')
      return
    end if
    call finish(c_octonion_table(int(table, c_int32_t), int(i, c_size_t), int(j, c_size_t), s, k, &
      detail), detail, err)
    if (err%code == RM_OK) then
      sign = int(s)
      index = int(k)
    end if
  end subroutine

  !> Rotate v by the unit quaternion q = (w, x, y, z).
  subroutine rm_rotate(q, v, out, err)
    real(c_double), intent(in) :: q(4), v(3)
    real(c_double), intent(inout) :: out(3)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_rotate(q, v, out, detail), detail, err)
  end subroutine

  !> The 3 by 3 rotation matrix, row by row in out(9).
  subroutine rm_rotation_to_matrix(q, out, err)
    real(c_double), intent(in) :: q(4)
    real(c_double), intent(inout) :: out(9)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_rotation_to_matrix(q, out, detail), detail, err)
  end subroutine

  !> The unit quaternion of a turn by `angle` (radian) about `axis`.
  subroutine rm_from_axis_angle(axis, angle, out, err)
    real(c_double), intent(in) :: axis(3), angle
    real(c_double), intent(inout) :: out(4)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_from_axis_angle(axis, angle, out, detail), detail, err)
  end subroutine

  !> The angle (radian) between two rotations.
  subroutine rm_angle_between(a, b, out, err)
    real(c_double), intent(in) :: a(4), b(4)
    real(c_double), intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_angle_between(a, b, out, detail), detail, err)
  end subroutine

  subroutine rm_slerp(a, b, t, out, err)
    real(c_double), intent(in) :: a(4), b(4), t
    real(c_double), intent(inout) :: out(4)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_slerp(a, b, t, out, detail), detail, err)
  end subroutine

  !> Quaternion of a rotation matrix of 9 numbers, row by row (as rm_rotation_to_matrix gives it).
  subroutine rm_rotation_from_matrix(m, out, err)
    real(c_double), intent(in) :: m(9)
    real(c_double), intent(inout) :: out(4)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_rotation_from_matrix(m, out, detail), detail, err)
  end subroutine

  !> Unit axis and angle (radians) of the unit quaternion q.
  subroutine rm_to_axis_angle(q, axis, angle, err)
    real(c_double), intent(in) :: q(4)
    real(c_double), intent(inout) :: axis(3), angle
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_to_axis_angle(q, axis, angle, detail), detail, err)
  end subroutine

  !> Quaternion of a rotation vector (its length is the angle in radians).
  subroutine rm_from_rotation_vector(v, out, err)
    real(c_double), intent(in) :: v(3)
    real(c_double), intent(inout) :: out(4)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_from_rotation_vector(v, out, detail), detail, err)
  end subroutine

  !> Rotation vector of the unit quaternion q.
  subroutine rm_to_rotation_vector(q, out, err)
    real(c_double), intent(in) :: q(4)
    real(c_double), intent(inout) :: out(3)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_to_rotation_vector(q, out, detail), detail, err)
  end subroutine

  !> Quaternion of 3 Euler angles; order 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy,
  !> 9 yzy, 10 zxz, 11 zyz (another number is an invalid input).
  subroutine rm_from_euler(angles, order, out, err)
    real(c_double), intent(in) :: angles(3)
    integer(c_int32_t), intent(in) :: order
    real(c_double), intent(inout) :: out(4)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_from_euler(angles, order, out, detail), detail, err)
  end subroutine

  !> Euler angles of q for `order` (as in rm_from_euler); locked is true at gimbal lock.
  subroutine rm_to_euler(q, order, angles, locked, err)
    real(c_double), intent(in) :: q(4)
    integer(c_int32_t), intent(in) :: order
    real(c_double), intent(inout) :: angles(3)
    logical, intent(out) :: locked
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: gimbal
    gimbal = 0
    call finish(c_to_euler(q, order, angles, gimbal, detail), detail, err)
    locked = gimbal /= 0
  end subroutine

  !> Weighted mean of n rotations (n at most 64); qs(:, i) is the i-th quaternion.
  subroutine rm_mean_rotation(qs, w, out, err)
    real(c_double), intent(in) :: qs(:, :), w(:)
    real(c_double), intent(inout) :: out(4)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(qs, 1) /= 4 .or. size(qs, 2) /= size(w)) then
      err%code = RM_INVALID_INPUT
      err%kind = RM_INVALID_INPUT
      err%position = 0
      err%field = 'weights'
      err%reason = 'one weight per quaternion; quaternions have 4 rows'
      return
    end if
    call finish(c_mean_rotation(reshape(qs, [size(qs)]), w, int(size(w), c_size_t), out, detail), detail, err)
  end subroutine

  !> Rotation with std_dev: cq and cv are the 3 by 3 covariances of q and v; cov is that of out.
  subroutine rm_rotate_u(q, cq, v, cv, out, cov, err)
    real(c_double), intent(in) :: q(4), cq(3, 3), v(3), cv(3, 3)
    real(c_double), intent(inout) :: out(3), cov(3, 3)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double) :: cqr(9), cvr(9), cr(9)
    cqr = reshape(transpose(cq), [9])
    cvr = reshape(transpose(cv), [9])
    cr = 0
    call finish(c_rotate_u(q, cqr, v, cvr, out, cr, detail), detail, err)
    if (err%code == RM_OK) cov = transpose(reshape(cr, [3, 3]))
  end subroutine

  subroutine rm_compose_u(a, ca, b, cb, out, cov, err)
    real(c_double), intent(in) :: a(4), ca(3, 3), b(4), cb(3, 3)
    real(c_double), intent(inout) :: out(4), cov(3, 3)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double) :: car(9), cbr(9), cr(9)
    car = reshape(transpose(ca), [9])
    cbr = reshape(transpose(cb), [9])
    cr = 0
    call finish(c_compose_u(a, car, b, cbr, out, cr, detail), detail, err)
    if (err%code == RM_OK) cov = transpose(reshape(cr, [3, 3]))
  end subroutine

  subroutine rm_inverse_rotation_u(q, cq, out, cov, err)
    real(c_double), intent(in) :: q(4), cq(3, 3)
    real(c_double), intent(inout) :: out(4), cov(3, 3)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double) :: cqr(9), cr(9)
    cqr = reshape(transpose(cq), [9])
    cr = 0
    call finish(c_inverse_rotation_u(q, cqr, out, cr, detail), detail, err)
    if (err%code == RM_OK) cov = transpose(reshape(cr, [3, 3]))
  end subroutine

  !> Product with covariance; a, b, out hold 2**size(sig) values; the covariances are n by n.
  subroutine rm_mul_u(sig, a, ca, b, cb, out, cov, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:), ca(:, :), b(:), cb(:, :)
    real(c_double), intent(inout) :: out(:), cov(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double), allocatable :: car(:), cbr(:), cr(:)
    integer :: n
    n = size(a)
    if (size(b) /= n .or. size(out) /= n .or. any(shape(ca) /= n) .or. any(shape(cb) /= n) &
      .or. any(shape(cov) /= n)) then
      call bad_size(err, 'a', 2, 'every array must have the size of a')
      return
    end if
    allocate (car(n * n), cbr(n * n), cr(n * n))
    car = reshape(transpose(ca), [n * n])
    cbr = reshape(transpose(cb), [n * n])
    cr = 0
    call finish(c_mul_u(gammas(sig), size(sig, kind=c_size_t), a, car, b, cbr, out, cr, detail), &
      detail, err)
    if (err%code == RM_OK) cov = transpose(reshape(cr, [n, n]))
  end subroutine

  subroutine exact_more(op, sig, anum, aden, bnum, bden, cnum, cden, onum, oden, err)
    integer(c_int32_t), intent(in) :: op
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:), bnum(:), bden(:), cnum(:), cden(:)
    integer(c_int64_t), intent(inout) :: onum(:), oden(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(anum) /= size(aden) .or. size(bnum) /= size(bden) .or. size(cnum) /= size(cden) &
      .or. size(onum) /= size(oden)) then
      call bad_size(err, 'a', 2, 'numerators and denominators must have the same size')
      return
    end if
    call finish(c_f_exact_more(op, gammas(sig), size(sig, kind=c_size_t), anum, aden, &
      size(anum, kind=c_size_t), bnum, bden, size(bnum, kind=c_size_t), cnum, cden, &
      size(cnum, kind=c_size_t), onum, oden, size(onum, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Exact associator (a b) c - a (b c); each array holds 2**size(sig) fractions.
  subroutine rm_associator_exact(sig, anum, aden, bnum, bden, cnum, cden, onum, oden, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:), bnum(:), bden(:), cnum(:), cden(:)
    integer(c_int64_t), intent(inout) :: onum(:), oden(:)
    type(rm_error), intent(out) :: err
    call exact_more(0_c_int32_t, sig, anum, aden, bnum, bden, cnum, cden, onum, oden, err)
  end subroutine

  !> Exact inverse of a; a zero norm is RM_NO_VALUE.
  subroutine rm_inverse_exact(sig, anum, aden, onum, oden, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:)
    integer(c_int64_t), intent(inout) :: onum(:), oden(:)
    type(rm_error), intent(out) :: err
    call exact_more(1_c_int32_t, sig, anum, aden, anum, aden, anum, aden, onum, oden, err)
  end subroutine

  !> Exact right quotient a inverse(b); a zero norm of b is RM_NO_VALUE.
  subroutine rm_div_right_exact(sig, anum, aden, bnum, bden, onum, oden, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:), bnum(:), bden(:)
    integer(c_int64_t), intent(inout) :: onum(:), oden(:)
    type(rm_error), intent(out) :: err
    call exact_more(2_c_int32_t, sig, anum, aden, bnum, bden, bnum, bden, onum, oden, err)
  end subroutine

  !> Exact left quotient inverse(b) a; a zero norm of b is RM_NO_VALUE.
  subroutine rm_div_left_exact(sig, anum, aden, bnum, bden, onum, oden, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(in) :: anum(:), aden(:), bnum(:), bden(:)
    integer(c_int64_t), intent(inout) :: onum(:), oden(:)
    type(rm_error), intent(out) :: err
    call exact_more(3_c_int32_t, sig, anum, aden, bnum, bden, bnum, bden, onum, oden, err)
  end subroutine

  !> Exact quartic of a sedenion (16 fractions; unit: fourth power of the unit of v).
  subroutine rm_zero_divisor_quartic(vnum, vden, onum, oden, err)
    integer(c_int64_t), intent(in) :: vnum(:), vden(:)
    integer(c_int64_t), intent(inout) :: onum, oden
    type(rm_error), intent(out) :: err
    integer(c_int64_t) :: tn(1), td(1)
    tn = 0
    td = 1
    call exact_more(4_c_int32_t, [integer ::], vnum, vden, vnum, vden, vnum, vden, tn, td, err)
    if (err%code == RM_OK) then
      onum = tn(1)
      oden = td(1)
    end if
  end subroutine

  !> Exact determinant of the left multiplication matrix of a sedenion (16 fractions).
  subroutine rm_left_determinant(vnum, vden, onum, oden, err)
    integer(c_int64_t), intent(in) :: vnum(:), vden(:)
    integer(c_int64_t), intent(inout) :: onum, oden
    type(rm_error), intent(out) :: err
    integer(c_int64_t) :: tn(1), td(1)
    tn = 0
    td = 1
    call exact_more(5_c_int32_t, [integer ::], vnum, vden, vnum, vden, vnum, vden, tn, td, err)
    if (err%code == RM_OK) then
      onum = tn(1)
      oden = td(1)
    end if
  end subroutine

  subroutine quotient_u(right, sig, a, ca, b, cb, out, cov, err)
    logical, intent(in) :: right
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:), ca(:, :), b(:), cb(:, :)
    real(c_double), intent(inout) :: out(:), cov(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double), allocatable :: car(:), cbr(:), cr(:)
    integer :: n
    n = size(a)
    if (size(b) /= n .or. size(out) /= n .or. any(shape(ca) /= n) .or. any(shape(cb) /= n) &
      .or. any(shape(cov) /= n)) then
      call bad_size(err, 'a', 2, 'every array must have the size of a')
      return
    end if
    allocate (car(n * n), cbr(n * n), cr(n * n))
    car = reshape(transpose(ca), [n * n])
    cbr = reshape(transpose(cb), [n * n])
    cr = 0
    if (right) then
      call finish(c_div_right_u(gammas(sig), size(sig, kind=c_size_t), a, car, b, cbr, out, cr, &
        detail), detail, err)
    else
      call finish(c_div_left_u(gammas(sig), size(sig, kind=c_size_t), a, car, b, cbr, out, cr, &
        detail), detail, err)
    end if
    if (err%code == RM_OK) cov = transpose(reshape(cr, [n, n]))
  end subroutine

  !> Right quotient a inverse(b) with covariance; the arrays are as in rm_mul_u.
  subroutine rm_div_right_u(sig, a, ca, b, cb, out, cov, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:), ca(:, :), b(:), cb(:, :)
    real(c_double), intent(inout) :: out(:), cov(:, :)
    type(rm_error), intent(out) :: err
    call quotient_u(.true., sig, a, ca, b, cb, out, cov, err)
  end subroutine

  !> Left quotient inverse(b) a with covariance; the arrays are as in rm_mul_u.
  subroutine rm_div_left_u(sig, a, ca, b, cb, out, cov, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:), ca(:, :), b(:), cb(:, :)
    real(c_double), intent(inout) :: out(:), cov(:, :)
    type(rm_error), intent(out) :: err
    call quotient_u(.false., sig, a, ca, b, cb, out, cov, err)
  end subroutine

  !> Postfix expression with covariance. steps: k >= 0 pushes input k; -1 mul, -2 add, -3 sub,
  !> -4 neg, -5 conj, -6 inv. inputs(n, k) holds one input in each column; covs(n, n, k) the
  !> covariance of each input. An input used twice is one variable.
  subroutine rm_evaluate_u(sig, steps, inputs, covs, out, cov, err)
    integer, intent(in) :: sig(:)
    integer(c_int32_t), intent(in) :: steps(:)
    real(c_double), intent(in) :: inputs(:, :), covs(:, :, :)
    real(c_double), intent(inout) :: out(:), cov(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double), allocatable :: cr(:), covr(:), outr(:)
    integer :: n, k, i
    n = size(inputs, 1)
    k = size(inputs, 2)
    if (size(out) /= n .or. any(shape(cov) /= n) .or. size(covs, 1) /= n .or. size(covs, 2) /= n &
      .or. size(covs, 3) /= k) then
      call bad_size(err, 'inputs', 3, 'covs is n by n by k, out has n values and cov is n by n')
      return
    end if
    allocate (covr(n * n * k), cr(n * n), outr(n))
    do i = 1, k
      covr((i - 1) * n * n + 1:i * n * n) = reshape(transpose(covs(:, :, i)), [n * n])
    end do
    cr = 0
    outr = 0
    call finish(c_evaluate_u(gammas(sig), size(sig, kind=c_size_t), steps, &
      size(steps, kind=c_size_t), inputs, covr, int(k, c_size_t), outr, cr, detail), detail, err)
    if (err%code == RM_OK) then
      out = outr
      cov = transpose(reshape(cr, [n, n]))
    end if
  end subroutine

  !> Number of step codes for n factors; the default-integer output must fit.
  subroutine rm_bracketing_length(n, out, err)
    integer, intent(in) :: n
    integer, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: result
    if (n < 0) then
      call bad_size(err, 'n', 1, 'the factor count must be positive')
      return
    end if
    result = 0
    call finish(c_bracketing_length(int(n, c_size_t), result, detail), detail, err)
    if (err%code /= RM_OK) return
    if (result > int(huge(out), c_size_t)) then
      err%code = RM_NO_VALUE
      err%kind = RM_NO_VALUE
      err%reason = 'the step count does not fit a default integer'
      return
    end if
    out = int(result)
  end subroutine

  !> The C uint64_t count as a 64-bit bit pattern; a negative result has bit 63 set.
  subroutine rm_bracketing_count(n, out, err)
    integer, intent(in) :: n
    integer(c_int64_t), intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (n < 0) then
      call bad_size(err, 'n', 1, 'the factor count must be nonnegative')
      return
    end if
    call finish(c_bracketing_count(int(n, c_size_t), out, detail), detail, err)
  end subroutine

  !> Validate postfix step codes; stack is the maximum number of live elements.
  subroutine rm_check_expression(steps, input_count, stack, err)
    integer(c_int32_t), intent(in) :: steps(:)
    integer, intent(in) :: input_count
    integer, intent(inout) :: stack
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: result
    if (input_count < 0) then
      call bad_size(err, 'input_count', 3, 'the input count must be nonnegative')
      return
    end if
    result = 0
    call finish(c_check_expression(steps, size(steps, kind=c_size_t), &
      int(input_count, c_size_t), result, detail), detail, err)
    if (err%code == RM_OK) stack = int(result)
  end subroutine

  !> Write the left product tree as postfix step codes; written changes on success.
  subroutine rm_left_bracketing(n, out, written, err)
    integer, intent(in) :: n
    integer(c_int32_t), intent(inout) :: out(:)
    integer, intent(inout) :: written
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: result
    if (n < 0) then
      call bad_size(err, 'n', 1, 'the factor count must be positive')
      return
    end if
    result = 0
    call finish(c_left_bracketing(int(n, c_size_t), out, size(out, kind=c_size_t), &
      result, detail), detail, err)
    if (err%code == RM_OK) written = int(result)
  end subroutine

  !> Write the right product tree as postfix step codes; written changes on success.
  subroutine rm_right_bracketing(n, out, written, err)
    integer, intent(in) :: n
    integer(c_int32_t), intent(inout) :: out(:)
    integer, intent(inout) :: written
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: result
    if (n < 0) then
      call bad_size(err, 'n', 1, 'the factor count must be positive')
      return
    end if
    result = 0
    call finish(c_right_bracketing(int(n, c_size_t), out, size(out, kind=c_size_t), &
      result, detail), detail, err)
    if (err%code == RM_OK) written = int(result)
  end subroutine

  !> Write the balanced product tree as postfix step codes; written changes on success.
  subroutine rm_balanced_bracketing(n, out, written, err)
    integer, intent(in) :: n
    integer(c_int32_t), intent(inout) :: out(:)
    integer, intent(inout) :: written
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: result
    if (n < 0) then
      call bad_size(err, 'n', 1, 'the factor count must be positive')
      return
    end if
    result = 0
    call finish(c_balanced_bracketing(int(n, c_size_t), out, size(out, kind=c_size_t), &
      result, detail), detail, err)
    if (err%code == RM_OK) written = int(result)
  end subroutine

  !> Advance one tree; more is false at the final tree, which stays unchanged.
  subroutine rm_next_bracketing(word, more, err)
    integer(c_int32_t), intent(inout) :: word(:)
    logical, intent(inout) :: more
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: result
    result = 0
    call finish(c_next_bracketing(word, size(word, kind=c_size_t), result, detail), detail, err)
    if (err%code == RM_OK) more = result /= 0
  end subroutine

  !> Conj interval; interval arrays have shape (2, n).
  subroutine rm_conj_interval(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:, :)
    real(c_double), intent(inout) :: out(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a, 1) /= 2) then
      call bad_size(err, 'a', 2, 'an interval list has the shape (2, n)')
      return
    end if
    if (size(out, 1) /= 2) then
      call bad_size(err, 'out', 3, 'an interval list has the shape (2, n)')
      return
    end if
    call finish(c_conj_interval(gammas(sig), size(sig, kind=c_size_t), &
      a, size(a, 2, kind=c_size_t), &
      out, size(out, 2, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Associator interval; interval arrays have shape (2, n).
  subroutine rm_associator_interval(sig, a, b, c, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:, :)
    real(c_double), intent(in) :: b(:, :)
    real(c_double), intent(in) :: c(:, :)
    real(c_double), intent(inout) :: out(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a, 1) /= 2) then
      call bad_size(err, 'a', 2, 'an interval list has the shape (2, n)')
      return
    end if
    if (size(b, 1) /= 2) then
      call bad_size(err, 'b', 3, 'an interval list has the shape (2, n)')
      return
    end if
    if (size(c, 1) /= 2) then
      call bad_size(err, 'c', 4, 'an interval list has the shape (2, n)')
      return
    end if
    if (size(out, 1) /= 2) then
      call bad_size(err, 'out', 5, 'an interval list has the shape (2, n)')
      return
    end if
    call finish(c_associator_interval(gammas(sig), size(sig, kind=c_size_t), &
      a, size(a, 2, kind=c_size_t), &
      b, size(b, 2, kind=c_size_t), &
      c, size(c, 2, kind=c_size_t), &
      out, size(out, 2, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Evaluate interval; interval arrays have shape (2, n).
  subroutine rm_evaluate_interval(sig, steps, inputs, input_count, out, err)
    integer, intent(in) :: sig(:)
    integer(c_int32_t), intent(in) :: steps(:)
    real(c_double), intent(in) :: inputs(:, :)
    integer, intent(in) :: input_count
    real(c_double), intent(inout) :: out(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(inputs, 1) /= 2) then
      call bad_size(err, 'inputs', 4, 'an interval list has the shape (2, n)')
      return
    end if
    if (input_count < 0) then
      call bad_size(err, 'input_count', 5, 'the count must be nonnegative')
      return
    end if
    if (size(out, 1) /= 2) then
      call bad_size(err, 'out', 6, 'an interval list has the shape (2, n)')
      return
    end if
    call finish(c_evaluate_interval(gammas(sig), size(sig, kind=c_size_t), &
      steps, size(steps, kind=c_size_t), &
      inputs, size(inputs, 2, kind=c_size_t), &
      int(input_count, c_size_t), &
      out, size(out, 2, kind=c_size_t), detail), detail, err)
  end subroutine

  !> Product all orders interval; interval arrays have shape (2, n).
  subroutine rm_product_all_orders_interval(sig, factors, factor_count, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: factors(:, :)
    integer, intent(in) :: factor_count
    real(c_double), intent(inout) :: out(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(factors, 1) /= 2) then
      call bad_size(err, 'factors', 2, 'an interval list has the shape (2, n)')
      return
    end if
    if (factor_count < 0) then
      call bad_size(err, 'factor_count', 3, 'the count must be nonnegative')
      return
    end if
    if (size(out, 1) /= 2) then
      call bad_size(err, 'out', 4, 'an interval list has the shape (2, n)')
      return
    end if
    call finish(c_product_all_orders_interval(gammas(sig), size(sig, kind=c_size_t), &
      factors, size(factors, 2, kind=c_size_t), &
      int(factor_count, c_size_t), &
      out, size(out, 2, kind=c_size_t), detail), detail, err)
  end subroutine

end module
