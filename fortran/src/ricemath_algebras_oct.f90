!> Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries of
!> ricemath-algebras, over the C library (capi/). Every routine ends with `err` (see module
!> ricemath_algebras). An integral element holds DOUBLED coordinates (the value 1/2 is the number 1)
!> in 64-bit integers: 4 numbers for a Hurwitz quaternion, 8 for an integral octonion; `order` is the
!> order of the integral octonions. A matrix of 8 by 8 is 64 numbers, row by row. `side` is
!> RM_LEFT or RM_RIGHT. Angles are in radians; every other value has no unit. The C library
!> checks the values; a wrong array length is the error RM_INVALID_INPUT with the argument name.
module ricemath_algebras_oct
  use, intrinsic :: iso_c_binding
  use ricemath_algebras
  implicit none
  private
  public :: RM_LEFT, RM_RIGHT
  public :: rm_is_hurwitz, rm_hurwitz_mul, rm_hurwitz_norm, rm_hurwitz_count, rm_hurwitz_unit
  public :: rm_hurwitz_nearest, rm_hurwitz_nearest_exact, rm_hurwitz_div_rem_right
  public :: rm_hurwitz_div_rem_left, rm_is_integral_octonion, rm_integral_octonion_mul
  public :: rm_octonion_norm, rm_octonion_count, rm_octonion_unit, rm_octonion_nearest
  public :: rm_octonion_nearest_exact, rm_octonion_div_rem_right, rm_octonion_div_rem_left
  public :: rm_zero_divisor_work_len, rm_annihilator_angles, rm_zero_divisor_from_octonions
  public :: rm_derivation_matrix, rm_is_derivation, rm_is_automorphism, rm_derivation_basis
  public :: rm_automorphism_from_triple, rm_triality_matrices, rm_triality_identity_holds
  public :: rm_derivation_matrix_i64, rm_is_derivation_i64, rm_is_automorphism_i64
  public :: rm_derivation_basis_i64, rm_automorphism_from_triple_i64, rm_triality_matrices_i64
  public :: rm_triality_identity_holds_i64, rm_derivation_defect, rm_automorphism_defect
  public :: rm_automorphism_from_triple_float, rm_exp_derivation, rm_hurwitz_for_each
  public :: rm_octonion_for_each, rm_is_zero_divisor_in, rm_is_zero_divisor_float_in
  public :: rm_annihilator_in, rm_annihilator_float_in, rm_two_term_zero_divisor_count
  public :: rm_two_term_zero_divisor_planes

  interface
    integer(c_int32_t) function c_is_hurwitz(x, flag, detail) &
      bind(c, name='rm_algebras_is_hurwitz')
      import
      integer(c_int64_t), intent(in) :: x(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_mul(a, b, out, detail) &
      bind(c, name='rm_algebras_hurwitz_mul')
      import
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(in) :: b(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_norm(a, out, detail) &
      bind(c, name='rm_algebras_hurwitz_norm')
      import
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_count(n, out, detail) &
      bind(c, name='rm_algebras_hurwitz_count')
      import
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_unit(index, out, detail) &
      bind(c, name='rm_algebras_hurwitz_unit')
      import
      integer(c_size_t), value :: index
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_nearest(p, out, detail) &
      bind(c, name='rm_algebras_hurwitz_nearest')
      import
      real(c_double), intent(in) :: p(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_nearest_exact(num, den, out, detail) &
      bind(c, name='rm_algebras_hurwitz_nearest_exact')
      import
      integer(c_int64_t), intent(in) :: num(*)
      integer(c_int64_t), intent(in) :: den(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_div_rem_right(a, b, quotient, remainder, detail) &
      bind(c, name='rm_algebras_hurwitz_div_rem_right')
      import
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(in) :: b(*)
      integer(c_int64_t), intent(inout) :: quotient(*)
      integer(c_int64_t), intent(inout) :: remainder(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_hurwitz_div_rem_left(a, b, quotient, remainder, detail) &
      bind(c, name='rm_algebras_hurwitz_div_rem_left')
      import
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(in) :: b(*)
      integer(c_int64_t), intent(inout) :: quotient(*)
      integer(c_int64_t), intent(inout) :: remainder(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_integral_octonion(order, x, flag, detail) &
      bind(c, name='rm_algebras_is_integral_octonion')
      import
      integer(c_size_t), value :: order
      integer(c_int64_t), intent(in) :: x(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_integral_octonion_mul(order, a, b, out, detail) &
      bind(c, name='rm_algebras_integral_octonion_mul')
      import
      integer(c_size_t), value :: order
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(in) :: b(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_norm(order, a, out, detail) &
      bind(c, name='rm_algebras_octonion_norm')
      import
      integer(c_size_t), value :: order
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_count(n, out, detail) &
      bind(c, name='rm_algebras_octonion_count')
      import
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_unit(order, index, out, detail) &
      bind(c, name='rm_algebras_octonion_unit')
      import
      integer(c_size_t), value :: order
      integer(c_size_t), value :: index
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_nearest(order, p, out, detail) &
      bind(c, name='rm_algebras_octonion_nearest')
      import
      integer(c_size_t), value :: order
      real(c_double), intent(in) :: p(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_nearest_exact(order, num, den, out, detail) &
      bind(c, name='rm_algebras_octonion_nearest_exact')
      import
      integer(c_size_t), value :: order
      integer(c_int64_t), intent(in) :: num(*)
      integer(c_int64_t), intent(in) :: den(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_div_rem_right(order, a, b, quotient, remainder, detail) &
      bind(c, name='rm_algebras_octonion_div_rem_right')
      import
      integer(c_size_t), value :: order
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(in) :: b(*)
      integer(c_int64_t), intent(inout) :: quotient(*)
      integer(c_int64_t), intent(inout) :: remainder(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_octonion_div_rem_left(order, a, b, quotient, remainder, detail) &
      bind(c, name='rm_algebras_octonion_div_rem_left')
      import
      integer(c_size_t), value :: order
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(in) :: b(*)
      integer(c_int64_t), intent(inout) :: quotient(*)
      integer(c_int64_t), intent(inout) :: remainder(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_zero_divisor_work_len(levels, out, detail) &
      bind(c, name='rm_algebras_zero_divisor_work_len')
      import
      integer(c_size_t), value :: levels
      integer(c_size_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_annihilator_angles(v, n_v, u, n_u, out, n_out, detail) &
      bind(c, name='rm_algebras_annihilator_angles')
      import
      real(c_double), intent(in) :: v(*)
      integer(c_size_t), value :: n_v
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: n_u
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_zero_divisor_from_octonions(a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_zero_divisor_from_octonions')
      import
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_derivation_matrix(a, b, out, detail) &
      bind(c, name='rm_algebras_derivation_matrix')
      import
      real(c_double), intent(in) :: a(*)
      real(c_double), intent(in) :: b(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_derivation(m, flag, detail) &
      bind(c, name='rm_algebras_is_derivation')
      import
      real(c_double), intent(in) :: m(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_automorphism(m, flag, detail) &
      bind(c, name='rm_algebras_is_automorphism')
      import
      real(c_double), intent(in) :: m(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_derivation_basis(out, detail) &
      bind(c, name='rm_algebras_derivation_basis')
      import
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_automorphism_from_triple(u, out, detail) &
      bind(c, name='rm_algebras_automorphism_from_triple')
      import
      real(c_double), intent(in) :: u(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_triality_matrices(u, out, detail) &
      bind(c, name='rm_algebras_triality_matrices')
      import
      real(c_double), intent(in) :: u(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_triality_identity_holds(u, x, y, flag, detail) &
      bind(c, name='rm_algebras_triality_identity_holds')
      import
      real(c_double), intent(in) :: u(*)
      real(c_double), intent(in) :: x(*)
      real(c_double), intent(in) :: y(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_derivation_matrix_i64(a, b, out, detail) &
      bind(c, name='rm_algebras_derivation_matrix_i64')
      import
      integer(c_int64_t), intent(in) :: a(*)
      integer(c_int64_t), intent(in) :: b(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_derivation_i64(m, flag, detail) &
      bind(c, name='rm_algebras_is_derivation_i64')
      import
      integer(c_int64_t), intent(in) :: m(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_automorphism_i64(m, flag, detail) &
      bind(c, name='rm_algebras_is_automorphism_i64')
      import
      integer(c_int64_t), intent(in) :: m(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_derivation_basis_i64(out, detail) &
      bind(c, name='rm_algebras_derivation_basis_i64')
      import
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_automorphism_from_triple_i64(u, out, detail) &
      bind(c, name='rm_algebras_automorphism_from_triple_i64')
      import
      integer(c_int64_t), intent(in) :: u(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_triality_matrices_i64(u, out, detail) &
      bind(c, name='rm_algebras_triality_matrices_i64')
      import
      integer(c_int64_t), intent(in) :: u(*)
      integer(c_int64_t), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_triality_identity_holds_i64(u, x, y, flag, detail) &
      bind(c, name='rm_algebras_triality_identity_holds_i64')
      import
      integer(c_int64_t), intent(in) :: u(*)
      integer(c_int64_t), intent(in) :: x(*)
      integer(c_int64_t), intent(in) :: y(*)
      integer(c_int32_t), intent(inout) :: flag
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_derivation_defect(m, out, detail) &
      bind(c, name='rm_algebras_derivation_defect')
      import
      real(c_double), intent(in) :: m(*)
      real(c_double), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_automorphism_defect(m, out, detail) &
      bind(c, name='rm_algebras_automorphism_defect')
      import
      real(c_double), intent(in) :: m(*)
      real(c_double), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_automorphism_from_triple_float(u, tol, out, detail) &
      bind(c, name='rm_algebras_automorphism_from_triple_float')
      import
      real(c_double), intent(in) :: u(*)
      real(c_double), value :: tol
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_exp_derivation(d, out_m, out_defect, detail) &
      bind(c, name='rm_algebras_exp_derivation')
      import
      real(c_double), intent(in) :: d(*)
      real(c_double), intent(inout) :: out_m(*)
      real(c_double), intent(inout) :: out_defect
      type(c_detail), intent(inout) :: detail
    end function
  end interface

  integer, parameter :: RM_LEFT = 0, RM_RIGHT = 1

  interface
    integer(c_int32_t) function c_f_list(kind, order, n, out, cap, count, detail) &
      bind(c, name='rm_f_list')
      import
      integer(c_int32_t), value :: kind
      integer(c_size_t), value :: order
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(inout) :: out(*)
      integer(c_size_t), value :: cap
      integer(c_size_t), intent(inout) :: count
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_f_zd(is_float, ann, sig, n_sig, side, v, n_v, out, cap, flag, count, &
      detail) bind(c, name='rm_f_zd')
      import
      integer(c_int32_t), value :: is_float, ann
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int32_t), value :: side
      real(c_double), intent(in) :: v(*)
      integer(c_size_t), value :: n_v
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: cap
      integer(c_int32_t), intent(inout) :: flag
      integer(c_size_t), intent(inout) :: count
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_two_term_count(levels, elements, planes, detail) &
      bind(c, name='rm_algebras_two_term_zero_divisor_count')
      import
      integer(c_size_t), value :: levels
      integer(c_size_t), intent(inout) :: elements, planes
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_two_term_planes(levels, out, cap, count, detail) &
      bind(c, name='rm_algebras_two_term_zero_divisor_planes')
      import
      integer(c_size_t), value :: levels
      integer(c_int8_t), intent(inout) :: out(*)
      integer(c_size_t), value :: cap
      integer(c_size_t), intent(inout) :: count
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

  !> All Hurwitz quaternions of norm n or less: list(4, count).
  subroutine rm_hurwitz_for_each(n, list, err)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), allocatable, intent(out) :: list(:, :)
    type(rm_error), intent(out) :: err
    call list_of(0, 0, n, 4, list, err)
  end subroutine

  !> All integral octonions of the order of norm n or less: list(8, count).
  subroutine rm_octonion_for_each(order, n, list, err)
    integer, intent(in) :: order
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), allocatable, intent(out) :: list(:, :)
    type(rm_error), intent(out) :: err
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      allocate (list(8, 0))
      return
    end if
    call list_of(1, order, n, 8, list, err)
  end subroutine

  subroutine list_of(kind, order, n, dim, list, err)
    integer, intent(in) :: kind, order, dim
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), allocatable, intent(out) :: list(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int64_t) :: total
    integer(c_int64_t), allocatable :: flat(:)
    integer(c_size_t) :: found
    total = 0
    if (kind == 0) then
      call rm_hurwitz_count(n, total, err)
    else
      call rm_octonion_count(n, total, err)
    end if
    allocate (list(dim, 0))
    if (err%code /= RM_OK) return
    if (total > 5000000_c_int64_t) then
      call bad_size(err, 'n', 2, 'too many elements to list')
      err%code = RM_NO_VALUE
      err%kind = RM_NO_VALUE
      err%position = 0
      return
    end if
    allocate (flat(int(total) * dim + 1))
    found = 0
    call finish(c_f_list(int(kind, c_int32_t), int(order, c_size_t), n, flat, int(total, c_size_t), &
      found, detail), detail, err)
    if (err%code /= RM_OK) return
    deallocate (list)
    allocate (list(dim, int(found)))
    list = reshape(flat(1:int(found) * dim), [dim, int(found)])
  end subroutine

  subroutine zd(is_float, ann, sig, side, v, basis, flag, decided, err)
    integer, intent(in) :: is_float, ann, sig(:), side
    real(c_double), intent(in) :: v(:)
    real(c_double), allocatable, intent(out) :: basis(:, :)
    logical, intent(out) :: flag, decided
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: f
    integer(c_size_t) :: found, dim
    real(c_double), allocatable :: out(:)
    flag = .false.
    decided = .true.
    allocate (basis(0, 0))
    if (size(sig) > 6) then
      call bad_size(err, 'sig', 1, 'the signature has at most 6 values')
      return
    end if
    dim = ishft(1_c_size_t, size(sig))
    allocate (out(dim * dim + 1))
    f = 0
    found = 0
    call finish(c_f_zd(int(is_float, c_int32_t), int(ann, c_int32_t), gammas(sig), &
      size(sig, kind=c_size_t), int(side, c_int32_t), v, size(v, kind=c_size_t), out, dim * dim, f, &
      found, detail), detail, err)
    if (err%code /= RM_OK) return
    flag = f == 1
    decided = f /= 2
    if (ann == 1) then
      deallocate (basis)
      allocate (basis(dim, found))
      basis = reshape(out(1:dim * found), [int(dim), int(found)])
    end if
  end subroutine

  !> True when v is a zero divisor in the algebra of signature sig (dimension 2**size(sig), at most
  !> 64); v holds whole numbers (as doubles, at most 2^53).
  subroutine rm_is_zero_divisor_in(sig, side, v, flag, err)
    integer, intent(in) :: sig(:), side
    real(c_double), intent(in) :: v(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    real(c_double), allocatable :: basis(:, :)
    logical :: decided
    call zd(0, 0, sig, side, v, basis, flag, decided, err)
  end subroutine

  !> As rm_is_zero_divisor_in for a float v; decided is false when the test cannot decide.
  subroutine rm_is_zero_divisor_float_in(sig, side, v, flag, decided, err)
    integer, intent(in) :: sig(:), side
    real(c_double), intent(in) :: v(:)
    logical, intent(out) :: flag, decided
    type(rm_error), intent(out) :: err
    real(c_double), allocatable :: basis(:, :)
    call zd(1, 0, sig, side, v, basis, flag, decided, err)
  end subroutine

  !> The basis of the annihilator of the whole-number v: basis(dim, count), one vector in each column.
  subroutine rm_annihilator_in(sig, side, v, basis, err)
    integer, intent(in) :: sig(:), side
    real(c_double), intent(in) :: v(:)
    real(c_double), allocatable, intent(out) :: basis(:, :)
    type(rm_error), intent(out) :: err
    logical :: flag, decided
    call zd(0, 1, sig, side, v, basis, flag, decided, err)
  end subroutine

  !> As rm_annihilator_in for a float v.
  subroutine rm_annihilator_float_in(sig, side, v, basis, err)
    integer, intent(in) :: sig(:), side
    real(c_double), intent(in) :: v(:)
    real(c_double), allocatable, intent(out) :: basis(:, :)
    type(rm_error), intent(out) :: err
    logical :: flag, decided
    call zd(1, 1, sig, side, v, basis, flag, decided, err)
  end subroutine

  !> The number of two-term zero divisors of dimension 2**levels and of their planes.
  subroutine rm_two_term_zero_divisor_count(levels, elements, planes, err)
    integer, intent(in) :: levels
    integer, intent(out) :: elements, planes
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: e, p
    elements = 0
    planes = 0
    e = 0
    p = 0
    if (levels < 0) then
      call bad_size(err, 'levels', 1, 'the value is 0 or more')
      return
    end if
    call finish(c_two_term_count(int(levels, c_size_t), e, p, detail), detail, err)
    if (err%code == RM_OK) then
      elements = int(e)
      planes = int(p)
    end if
  end subroutine

  !> The index pairs of the planes: planes(2, count).
  subroutine rm_two_term_zero_divisor_planes(levels, planes, err)
    integer, intent(in) :: levels
    integer, allocatable, intent(out) :: planes(:, :)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer :: e, p
    integer(c_int8_t), allocatable :: raw(:)
    integer(c_size_t) :: total
    allocate (planes(2, 0))
    call rm_two_term_zero_divisor_count(levels, e, p, err)
    if (err%code /= RM_OK) return
    allocate (raw(2 * p + 2))
    total = 0
    call finish(c_two_term_planes(int(levels, c_size_t), raw, int(p, c_size_t), total, detail), &
      detail, err)
    if (err%code /= RM_OK) return
    deallocate (planes)
    allocate (planes(2, p))
    planes = reshape(iand(int(raw(1:2 * p)), 255), [2, p])
  end subroutine


  subroutine rm_is_hurwitz(x, flag, err)
    integer(c_int64_t), intent(in) :: x(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (size(x) /= 4) then
      call bad_size(err, 'x', 1, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_is_hurwitz( &
      x, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_hurwitz_mul(a, b, out, err)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a) /= 4) then
      call bad_size(err, 'a', 1, 'the array must hold 4 values')
      return
    end if
    if (size(b) /= 4) then
      call bad_size(err, 'b', 2, 'the array must hold 4 values')
      return
    end if
    if (size(out) /= 4) then
      call bad_size(err, 'out', 3, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    call finish(c_hurwitz_mul( &
      a, b, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_hurwitz_norm(a, out, err)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int64_t) :: t_out
    if (size(a) /= 4) then
      call bad_size(err, 'a', 1, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    t_out = 0
    call finish(c_hurwitz_norm( &
      a, t_out, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out = t_out
    end if
  end subroutine

  subroutine rm_hurwitz_count(n, out, err)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int64_t) :: t_out
    err%code = RM_OK
    t_out = 0
    call finish(c_hurwitz_count( &
      n, t_out, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out = t_out
    end if
  end subroutine

  subroutine rm_hurwitz_unit(index, out, err)
    integer, intent(in) :: index
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (index < 0) then
      call bad_size(err, 'index', 1, 'the value is 0 or more')
      return
    end if
    if (size(out) /= 4) then
      call bad_size(err, 'out', 2, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    call finish(c_hurwitz_unit( &
      int(index, c_size_t), out, detail), &
      detail, err)
  end subroutine

  subroutine rm_hurwitz_nearest(p, out, err)
    real(c_double), intent(in) :: p(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(p) /= 4) then
      call bad_size(err, 'p', 1, 'the array must hold 4 values')
      return
    end if
    if (size(out) /= 4) then
      call bad_size(err, 'out', 2, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    call finish(c_hurwitz_nearest( &
      p, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_hurwitz_nearest_exact(num, den, out, err)
    integer(c_int64_t), intent(in) :: num(:)
    integer(c_int64_t), intent(in) :: den(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(num) /= 4) then
      call bad_size(err, 'num', 1, 'the array must hold 4 values')
      return
    end if
    if (size(den) /= 4) then
      call bad_size(err, 'den', 2, 'the array must hold 4 values')
      return
    end if
    if (size(out) /= 4) then
      call bad_size(err, 'out', 3, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    call finish(c_hurwitz_nearest_exact( &
      num, den, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_hurwitz_div_rem_right(a, b, quotient, remainder, err)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: quotient(:)
    integer(c_int64_t), intent(inout) :: remainder(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a) /= 4) then
      call bad_size(err, 'a', 1, 'the array must hold 4 values')
      return
    end if
    if (size(b) /= 4) then
      call bad_size(err, 'b', 2, 'the array must hold 4 values')
      return
    end if
    if (size(quotient) /= 4) then
      call bad_size(err, 'quotient', 3, 'the array must hold 4 values')
      return
    end if
    if (size(remainder) /= 4) then
      call bad_size(err, 'remainder', 4, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    call finish(c_hurwitz_div_rem_right( &
      a, b, quotient, remainder, detail), &
      detail, err)
  end subroutine

  subroutine rm_hurwitz_div_rem_left(a, b, quotient, remainder, err)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: quotient(:)
    integer(c_int64_t), intent(inout) :: remainder(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a) /= 4) then
      call bad_size(err, 'a', 1, 'the array must hold 4 values')
      return
    end if
    if (size(b) /= 4) then
      call bad_size(err, 'b', 2, 'the array must hold 4 values')
      return
    end if
    if (size(quotient) /= 4) then
      call bad_size(err, 'quotient', 3, 'the array must hold 4 values')
      return
    end if
    if (size(remainder) /= 4) then
      call bad_size(err, 'remainder', 4, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    call finish(c_hurwitz_div_rem_left( &
      a, b, quotient, remainder, detail), &
      detail, err)
  end subroutine

  subroutine rm_is_integral_octonion(order, x, flag, err)
    integer, intent(in) :: order
    integer(c_int64_t), intent(in) :: x(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (size(x) /= 8) then
      call bad_size(err, 'x', 2, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_is_integral_octonion( &
      int(order, c_size_t), x, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_integral_octonion_mul(order, a, b, out, err)
    integer, intent(in) :: order
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (size(a) /= 8) then
      call bad_size(err, 'a', 2, 'the array must hold 8 values')
      return
    end if
    if (size(b) /= 8) then
      call bad_size(err, 'b', 3, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 8) then
      call bad_size(err, 'out', 4, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    call finish(c_integral_octonion_mul( &
      int(order, c_size_t), a, b, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_octonion_norm(order, a, out, err)
    integer, intent(in) :: order
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int64_t) :: t_out
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (size(a) /= 8) then
      call bad_size(err, 'a', 2, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    t_out = 0
    call finish(c_octonion_norm( &
      int(order, c_size_t), a, t_out, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out = t_out
    end if
  end subroutine

  subroutine rm_octonion_count(n, out, err)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int64_t) :: t_out
    err%code = RM_OK
    t_out = 0
    call finish(c_octonion_count( &
      n, t_out, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out = t_out
    end if
  end subroutine

  subroutine rm_octonion_unit(order, index, out, err)
    integer, intent(in) :: order
    integer, intent(in) :: index
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (index < 0) then
      call bad_size(err, 'index', 2, 'the value is 0 or more')
      return
    end if
    if (size(out) /= 8) then
      call bad_size(err, 'out', 3, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    call finish(c_octonion_unit( &
      int(order, c_size_t), int(index, c_size_t), out, detail), &
      detail, err)
  end subroutine

  subroutine rm_octonion_nearest(order, p, out, err)
    integer, intent(in) :: order
    real(c_double), intent(in) :: p(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (size(p) /= 8) then
      call bad_size(err, 'p', 2, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 8) then
      call bad_size(err, 'out', 3, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    call finish(c_octonion_nearest( &
      int(order, c_size_t), p, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_octonion_nearest_exact(order, num, den, out, err)
    integer, intent(in) :: order
    integer(c_int64_t), intent(in) :: num(:)
    integer(c_int64_t), intent(in) :: den(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (size(num) /= 8) then
      call bad_size(err, 'num', 2, 'the array must hold 8 values')
      return
    end if
    if (size(den) /= 8) then
      call bad_size(err, 'den', 3, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 8) then
      call bad_size(err, 'out', 4, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    call finish(c_octonion_nearest_exact( &
      int(order, c_size_t), num, den, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_octonion_div_rem_right(order, a, b, quotient, remainder, err)
    integer, intent(in) :: order
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: quotient(:)
    integer(c_int64_t), intent(inout) :: remainder(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (size(a) /= 8) then
      call bad_size(err, 'a', 2, 'the array must hold 8 values')
      return
    end if
    if (size(b) /= 8) then
      call bad_size(err, 'b', 3, 'the array must hold 8 values')
      return
    end if
    if (size(quotient) /= 8) then
      call bad_size(err, 'quotient', 4, 'the array must hold 8 values')
      return
    end if
    if (size(remainder) /= 8) then
      call bad_size(err, 'remainder', 5, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    call finish(c_octonion_div_rem_right( &
      int(order, c_size_t), a, b, quotient, remainder, detail), &
      detail, err)
  end subroutine

  subroutine rm_octonion_div_rem_left(order, a, b, quotient, remainder, err)
    integer, intent(in) :: order
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: quotient(:)
    integer(c_int64_t), intent(inout) :: remainder(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (order < 0) then
      call bad_size(err, 'order', 1, 'the value is 0 or more')
      return
    end if
    if (size(a) /= 8) then
      call bad_size(err, 'a', 2, 'the array must hold 8 values')
      return
    end if
    if (size(b) /= 8) then
      call bad_size(err, 'b', 3, 'the array must hold 8 values')
      return
    end if
    if (size(quotient) /= 8) then
      call bad_size(err, 'quotient', 4, 'the array must hold 8 values')
      return
    end if
    if (size(remainder) /= 8) then
      call bad_size(err, 'remainder', 5, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    call finish(c_octonion_div_rem_left( &
      int(order, c_size_t), a, b, quotient, remainder, detail), &
      detail, err)
  end subroutine

  subroutine rm_zero_divisor_work_len(levels, out, err)
    integer, intent(in) :: levels
    integer, intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: t_out
    if (levels < 0) then
      call bad_size(err, 'levels', 1, 'the value is 0 or more')
      return
    end if
    err%code = RM_OK
    t_out = 0
    call finish(c_zero_divisor_work_len( &
      int(levels, c_size_t), t_out, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out = int(t_out)
    end if
  end subroutine

  subroutine rm_annihilator_angles(v, u, out, err)
    real(c_double), intent(in) :: v(:)
    real(c_double), intent(in) :: u(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(out) /= 4) then
      call bad_size(err, 'out', 3, 'the array must hold 4 values')
      return
    end if
    err%code = RM_OK
    call finish(c_annihilator_angles( &
      v, size(v, kind=c_size_t), u, size(u, kind=c_size_t), out,  &
      size(out, kind=c_size_t), detail), &
      detail, err)
  end subroutine

  subroutine rm_zero_divisor_from_octonions(a, b, out, err)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(out) /= 16) then
      call bad_size(err, 'out', 3, 'the array must hold 16 values')
      return
    end if
    err%code = RM_OK
    call finish(c_zero_divisor_from_octonions( &
      a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), out,  &
      size(out, kind=c_size_t), detail), &
      detail, err)
  end subroutine

  subroutine rm_derivation_matrix(a, b, out, err)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a) /= 8) then
      call bad_size(err, 'a', 1, 'the array must hold 8 values')
      return
    end if
    if (size(b) /= 8) then
      call bad_size(err, 'b', 2, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 64) then
      call bad_size(err, 'out', 3, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    call finish(c_derivation_matrix( &
      a, b, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_is_derivation(m, flag, err)
    real(c_double), intent(in) :: m(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (size(m) /= 64) then
      call bad_size(err, 'm', 1, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_is_derivation( &
      m, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_is_automorphism(m, flag, err)
    real(c_double), intent(in) :: m(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (size(m) /= 64) then
      call bad_size(err, 'm', 1, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_is_automorphism( &
      m, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_derivation_basis(out, err)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(out) /= 896) then
      call bad_size(err, 'out', 1, 'the array must hold 896 values')
      return
    end if
    err%code = RM_OK
    call finish(c_derivation_basis( &
      out, detail), &
      detail, err)
  end subroutine

  subroutine rm_automorphism_from_triple(u, out, err)
    real(c_double), intent(in) :: u(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(u) /= 8) then
      call bad_size(err, 'u', 1, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 64) then
      call bad_size(err, 'out', 2, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    call finish(c_automorphism_from_triple( &
      u, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_triality_matrices(u, out, err)
    real(c_double), intent(in) :: u(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(u) /= 8) then
      call bad_size(err, 'u', 1, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 192) then
      call bad_size(err, 'out', 2, 'the array must hold 192 values')
      return
    end if
    err%code = RM_OK
    call finish(c_triality_matrices( &
      u, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_triality_identity_holds(u, x, y, flag, err)
    real(c_double), intent(in) :: u(:)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: y(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (size(u) /= 8) then
      call bad_size(err, 'u', 1, 'the array must hold 8 values')
      return
    end if
    if (size(x) /= 8) then
      call bad_size(err, 'x', 2, 'the array must hold 8 values')
      return
    end if
    if (size(y) /= 8) then
      call bad_size(err, 'y', 3, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_triality_identity_holds( &
      u, x, y, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_derivation_matrix_i64(a, b, out, err)
    integer(c_int64_t), intent(in) :: a(:)
    integer(c_int64_t), intent(in) :: b(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(a) /= 8) then
      call bad_size(err, 'a', 1, 'the array must hold 8 values')
      return
    end if
    if (size(b) /= 8) then
      call bad_size(err, 'b', 2, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 64) then
      call bad_size(err, 'out', 3, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    call finish(c_derivation_matrix_i64( &
      a, b, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_is_derivation_i64(m, flag, err)
    integer(c_int64_t), intent(in) :: m(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (size(m) /= 64) then
      call bad_size(err, 'm', 1, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_is_derivation_i64( &
      m, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_is_automorphism_i64(m, flag, err)
    integer(c_int64_t), intent(in) :: m(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (size(m) /= 64) then
      call bad_size(err, 'm', 1, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_is_automorphism_i64( &
      m, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_derivation_basis_i64(out, err)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(out) /= 896) then
      call bad_size(err, 'out', 1, 'the array must hold 896 values')
      return
    end if
    err%code = RM_OK
    call finish(c_derivation_basis_i64( &
      out, detail), &
      detail, err)
  end subroutine

  subroutine rm_automorphism_from_triple_i64(u, out, err)
    integer(c_int64_t), intent(in) :: u(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(u) /= 8) then
      call bad_size(err, 'u', 1, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 64) then
      call bad_size(err, 'out', 2, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    call finish(c_automorphism_from_triple_i64( &
      u, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_triality_matrices_i64(u, out, err)
    integer(c_int64_t), intent(in) :: u(:)
    integer(c_int64_t), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(u) /= 8) then
      call bad_size(err, 'u', 1, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 192) then
      call bad_size(err, 'out', 2, 'the array must hold 192 values')
      return
    end if
    err%code = RM_OK
    call finish(c_triality_matrices_i64( &
      u, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_triality_identity_holds_i64(u, x, y, flag, err)
    integer(c_int64_t), intent(in) :: u(:)
    integer(c_int64_t), intent(in) :: x(:)
    integer(c_int64_t), intent(in) :: y(:)
    logical, intent(out) :: flag
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: t_flag
    if (size(u) /= 8) then
      call bad_size(err, 'u', 1, 'the array must hold 8 values')
      return
    end if
    if (size(x) /= 8) then
      call bad_size(err, 'x', 2, 'the array must hold 8 values')
      return
    end if
    if (size(y) /= 8) then
      call bad_size(err, 'y', 3, 'the array must hold 8 values')
      return
    end if
    err%code = RM_OK
    t_flag = 0
    call finish(c_triality_identity_holds_i64( &
      u, x, y, t_flag, detail), &
      detail, err)
    if (err%code == RM_OK) then
      flag = t_flag == 1
    end if
  end subroutine

  subroutine rm_derivation_defect(m, out, err)
    real(c_double), intent(in) :: m(:)
    real(c_double), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double) :: t_out
    if (size(m) /= 64) then
      call bad_size(err, 'm', 1, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    t_out = 0
    call finish(c_derivation_defect( &
      m, t_out, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out = t_out
    end if
  end subroutine

  subroutine rm_automorphism_defect(m, out, err)
    real(c_double), intent(in) :: m(:)
    real(c_double), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double) :: t_out
    if (size(m) /= 64) then
      call bad_size(err, 'm', 1, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    t_out = 0
    call finish(c_automorphism_defect( &
      m, t_out, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out = t_out
    end if
  end subroutine

  subroutine rm_automorphism_from_triple_float(u, tol, out, err)
    real(c_double), intent(in) :: u(:)
    real(c_double), intent(in) :: tol
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (size(u) /= 8) then
      call bad_size(err, 'u', 1, 'the array must hold 8 values')
      return
    end if
    if (size(out) /= 64) then
      call bad_size(err, 'out', 3, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    call finish(c_automorphism_from_triple_float( &
      u, tol, out, detail), &
      detail, err)
  end subroutine

  subroutine rm_exp_derivation(d, out_m, out_defect, err)
    real(c_double), intent(in) :: d(:)
    real(c_double), intent(inout) :: out_m(:)
    real(c_double), intent(out) :: out_defect
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    real(c_double) :: t_out_defect
    if (size(d) /= 64) then
      call bad_size(err, 'd', 1, 'the array must hold 64 values')
      return
    end if
    if (size(out_m) /= 64) then
      call bad_size(err, 'out_m', 2, 'the array must hold 64 values')
      return
    end if
    err%code = RM_OK
    t_out_defect = 0
    call finish(c_exp_derivation( &
      d, out_m, t_out_defect, detail), &
      detail, err)
    if (err%code == RM_OK) then
      out_defect = t_out_defect
    end if
  end subroutine
end module
