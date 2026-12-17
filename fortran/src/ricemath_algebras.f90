!> Fortran module of ricemath-algebras, over the C library (capi/).
!> Every routine ends with `err`; `err%code == RM_OK` means success.
!> A failed call leaves the outputs as they were and does not stop the program.
module ricemath_algebras
  use, intrinsic :: iso_c_binding
  implicit none
  private :: c_detail, c_text, gammas, finish, fits, string

  integer, parameter :: RM_OK = 0
  integer, parameter :: RM_INVALID_INPUT = 1
  integer, parameter :: RM_NO_VALUE = 2
  integer, parameter :: RM_NULL_POINTER = 3
  integer, parameter :: RM_PANIC = 4
  integer, parameter :: RM_UNKNOWN_ERROR = 5

  !> The result of a call.
  type :: rm_error
    integer :: code = RM_OK !< full return code of the C library
    integer :: kind = RM_OK !< one of the RM_ constants
    integer :: position = 0 !< C argument position, counted from 1; 0: none
    character(len=32) :: field = '' !< name of the wrong argument
    character(len=128) :: reason = '' !< what is wrong
  end type

  type, bind(c) :: c_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0, found = 0, index = 0
    real(c_double) :: expected_value = 0, found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type

  interface
    integer(c_int32_t) function c_cd_mul(sig, n_sig, a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_cd_mul')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_cd_conj(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_cd_conj')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_inverse(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_division_inverse')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_div_right(sig, n_sig, a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_division_div_right')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_div_left(sig, n_sig, a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_division_div_left')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_commutator(sig, n_sig, a, n_a, b, n_b, out, n_out, detail) &
      bind(c, name='rm_algebras_division_commutator')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_associator(sig, n_sig, a, n_a, b, n_b, c, n_c, out, n_out, detail) &
      bind(c, name='rm_algebras_division_associator')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: n_c
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_moufang_left(sig, n_sig, x, n_x, y, n_y, z, n_z, out, n_out, detail) &
      bind(c, name='rm_algebras_division_moufang_left')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: n_y
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: n_z
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_moufang_right(sig, n_sig, x, n_x, y, n_y, z, n_z, out, n_out, detail) &
      bind(c, name='rm_algebras_division_moufang_right')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: n_y
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: n_z
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_division_moufang_middle(sig, n_sig, x, n_x, y, n_y, z, n_z, out, n_out, detail) &
      bind(c, name='rm_algebras_division_moufang_middle')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: n_y
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: n_z
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_exp(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_exp')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_ln(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_ln')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_sin(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_sin')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_cos(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_cos')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_sinh(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_sinh')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_cosh(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_cosh')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_left_mul_matrix(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_left_mul_matrix')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_right_mul_matrix(sig, n_sig, a, n_a, out, n_out, detail) &
      bind(c, name='rm_algebras_right_mul_matrix')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_powf(sig, n_sig, a, n_a, p, out, n_out, detail) &
      bind(c, name='rm_algebras_powf')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), value :: p
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_cd_norm(sig, n_sig, a, n_a, out, detail) &
      bind(c, name='rm_algebras_cd_norm')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_sin(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_sin')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_cos(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_cos')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_tan(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_tan')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_sinh(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_sinh')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_cosh(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_cosh')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_tanh(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_tanh')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_atan(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_atan')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_sqrt(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_sqrt')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_powf(x, n_x, p, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_powf')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), value :: p
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_asin(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_asin')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_acos(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_acos')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_asinh(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_asinh')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_acosh(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_acosh')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_atanh(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_atanh')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_exp_m1(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_exp_m1')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_dual_ln_1p(x, n_x, out, n_out, detail) &
      bind(c, name='rm_algebras_dual_ln_1p')
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n_x
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_polar(z, out, detail) &
      bind(c, name='rm_algebras_split_polar')
      import
      real(c_double), intent(in) :: z(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_sqrt(z, out, detail) &
      bind(c, name='rm_algebras_split_sqrt')
      import
      real(c_double), intent(in) :: z(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_sin(z, out, detail) &
      bind(c, name='rm_algebras_split_sin')
      import
      real(c_double), intent(in) :: z(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_cos(z, out, detail) &
      bind(c, name='rm_algebras_split_cos')
      import
      real(c_double), intent(in) :: z(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_to_null_basis(z, out, detail) &
      bind(c, name='rm_algebras_to_null_basis')
      import
      real(c_double), intent(in) :: z(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_from_null_basis(p, out, detail) &
      bind(c, name='rm_algebras_from_null_basis')
      import
      real(c_double), intent(in) :: p(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_quaternion_to_matrix(q, out, detail) &
      bind(c, name='rm_algebras_split_quaternion_to_matrix')
      import
      real(c_double), intent(in) :: q(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_quaternion_from_matrix(m, out, detail) &
      bind(c, name='rm_algebras_split_quaternion_from_matrix')
      import
      real(c_double), intent(in) :: m(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_cross7(u, v, out, detail) &
      bind(c, name='rm_algebras_cross7')
      import
      real(c_double), intent(in) :: u(*)
      real(c_double), intent(in) :: v(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_from_polar(rho, phi, out, detail) &
      bind(c, name='rm_algebras_split_from_polar')
      import
      real(c_double), value :: rho, phi
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_split_quaternion_kind(q, out, detail) &
      bind(c, name='rm_algebras_split_quaternion_kind')
      import
      real(c_double), intent(in) :: q(*)
      integer(c_int8_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_basis_product(gammas, n, i, j, sgn, idx, detail) &
      bind(c, name='rm_algebras_basis_product')
      import
      integer(c_int8_t), intent(in) :: gammas(*)
      integer(c_size_t), value :: n, i, j
      integer(c_int8_t), intent(inout) :: sgn
      integer(c_size_t), intent(inout) :: idx
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_two_term_zero_divisors(sig, n_sig, out, n_out, total, detail) &
      bind(c, name='rm_algebras_two_term_zero_divisors')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int8_t), intent(inout) :: out(6, *)
      integer(c_size_t), value :: n_out
      integer(c_size_t), intent(inout) :: total
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_zero_divisor_pair(sig, n_sig, a, n_a, b, n_b, out, detail) &
      bind(c, name='rm_algebras_is_zero_divisor_pair')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: n_a
      real(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: n_b
      integer(c_int32_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_commutative(sig, n_sig, out, detail) &
      bind(c, name='rm_algebras_is_commutative')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int32_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_associative(sig, n_sig, out, detail) &
      bind(c, name='rm_algebras_is_associative')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int32_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_alternative(sig, n_sig, out, detail) &
      bind(c, name='rm_algebras_is_alternative')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int32_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_flexible(sig, n_sig, out, detail) &
      bind(c, name='rm_algebras_is_flexible')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int32_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_is_composition(sig, n_sig, out, detail) &
      bind(c, name='rm_algebras_is_composition')
      import
      integer(c_int8_t), intent(in) :: sig(*)
      integer(c_size_t), value :: n_sig
      integer(c_int32_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    type(c_ptr) function c_version() bind(c, name='rm_algebras_version')
      import
    end function
    type(c_ptr) function c_error_kind_name(code) bind(c, name='rm_algebras_error_kind_name')
      import
      integer(c_int32_t), value :: code
    end function
  end interface

contains

  !> The signature as the C library takes it. A value out of range stays out of range.
  pure function gammas(sig) result(g)
    integer, intent(in) :: sig(:)
    integer(c_int8_t) :: g(size(sig))
    g = int(merge(sig, 2, abs(sig) <= 1), c_int8_t)
  end function

  pure function c_text(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=size(chars)) :: text
    integer :: i
    text = ''
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      text(i:i) = chars(i)
    end do
  end function

  subroutine finish(code, detail, err)
    integer(c_int32_t), intent(in) :: code
    type(c_detail), intent(in) :: detail
    type(rm_error), intent(inout) :: err
    err%code = int(code)
    if (err%code == RM_OK) return
    err%kind = mod(err%code, 256)
    err%position = err%code / 256
    err%field = c_text(detail%field)
    err%reason = c_text(detail%reason)
  end subroutine

  logical function fits(found, wanted, field, position, err)
    integer, intent(in) :: found, wanted, position
    character(len=*), intent(in) :: field
    type(rm_error), intent(inout) :: err
    fits = found == wanted
    if (fits) return
    err%code = RM_INVALID_INPUT + 256 * position
    err%kind = RM_INVALID_INPUT
    err%position = position
    err%field = field
    write (err%reason, '(a, i0, a)') 'the array must hold ', wanted, ' values'
  end function

  !> Copy a C text that ends with a 0 byte.
  function string(address) result(text)
    type(c_ptr), intent(in) :: address
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    call c_f_pointer(address, chars, [256])
    n = 0
    do while (chars(n + 1) /= c_null_char)
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    text = transfer(chars(1:n), text)
  end function

  !> Version of the C library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    text = string(c_version())
  end function

  !> Name of the error kind of a code, such as `invalid_input`.
  function rm_error_kind_name(code) result(text)
    integer, intent(in) :: code
    character(len=:), allocatable :: text
    text = string(c_error_kind_name(int(code, c_int32_t)))
  end function

  subroutine rm_mul(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_cd_mul(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      b, &
      size(b, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_conj(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_cd_conj(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_inverse(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_inverse(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_div_right(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_div_right(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      b, &
      size(b, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_div_left(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_div_left(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      b, &
      size(b, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_commutator(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_commutator(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      b, &
      size(b, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_associator(sig, a, b, c, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_associator(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      b, &
      size(b, kind=c_size_t), &
      c, &
      size(c, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_moufang_left(sig, x, y, z, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: y(:)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_moufang_left(gammas(sig), &
      size(sig, kind=c_size_t), &
      x, &
      size(x, kind=c_size_t), &
      y, &
      size(y, kind=c_size_t), &
      z, &
      size(z, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_moufang_right(sig, x, y, z, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: y(:)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_moufang_right(gammas(sig), &
      size(sig, kind=c_size_t), &
      x, &
      size(x, kind=c_size_t), &
      y, &
      size(y, kind=c_size_t), &
      z, &
      size(z, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_moufang_middle(sig, x, y, z, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: y(:)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_division_moufang_middle(gammas(sig), &
      size(sig, kind=c_size_t), &
      x, &
      size(x, kind=c_size_t), &
      y, &
      size(y, kind=c_size_t), &
      z, &
      size(z, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_exp(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_exp(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_ln(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_ln(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_sin(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_sin(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_cos(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_cos(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_sinh(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_sinh(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_cosh(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_cosh(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_left_mul_matrix(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_left_mul_matrix(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_right_mul_matrix(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_right_mul_matrix(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_powf(sig, a, p, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: p
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_powf(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      p, &
      out, &
      size(out, kind=c_size_t), &
      detail), detail, err)
  end subroutine

  subroutine rm_norm(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_cd_norm(gammas(sig), size(sig, kind=c_size_t), a, &
      size(a, kind=c_size_t), out, detail), detail, err)
  end subroutine

  subroutine rm_dual_sin(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_sin(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_cos(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_cos(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_tan(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_tan(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_sinh(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_sinh(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_cosh(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_cosh(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_tanh(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_tanh(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_atan(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_atan(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_sqrt(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_sqrt(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_powf(x, p, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: p
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_powf(x, size(x, kind=c_size_t), p, &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_asin(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_asin(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_acos(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_acos(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_asinh(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_asinh(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_acosh(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_acosh(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_atanh(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_atanh(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_exp_m1(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_exp_m1(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_dual_ln_1p(x, out, err)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    call finish(c_dual_ln_1p(x, size(x, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_split_polar(z, out, err)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(z), 2, 'z', 1, err)) return
    if (.not. fits(size(out), 2, 'out', 2, err)) return
    call finish(c_split_polar(z, out, detail), detail, err)
  end subroutine

  subroutine rm_split_sqrt(z, out, err)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(z), 2, 'z', 1, err)) return
    if (.not. fits(size(out), 2, 'out', 2, err)) return
    call finish(c_split_sqrt(z, out, detail), detail, err)
  end subroutine

  subroutine rm_split_sin(z, out, err)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(z), 2, 'z', 1, err)) return
    if (.not. fits(size(out), 2, 'out', 2, err)) return
    call finish(c_split_sin(z, out, detail), detail, err)
  end subroutine

  subroutine rm_split_cos(z, out, err)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(z), 2, 'z', 1, err)) return
    if (.not. fits(size(out), 2, 'out', 2, err)) return
    call finish(c_split_cos(z, out, detail), detail, err)
  end subroutine

  subroutine rm_to_null_basis(z, out, err)
    real(c_double), intent(in) :: z(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(z), 2, 'z', 1, err)) return
    if (.not. fits(size(out), 2, 'out', 2, err)) return
    call finish(c_to_null_basis(z, out, detail), detail, err)
  end subroutine

  subroutine rm_from_null_basis(p, out, err)
    real(c_double), intent(in) :: p(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(p), 2, 'p', 1, err)) return
    if (.not. fits(size(out), 2, 'out', 2, err)) return
    call finish(c_from_null_basis(p, out, detail), detail, err)
  end subroutine

  subroutine rm_split_quaternion_to_matrix(q, out, err)
    real(c_double), intent(in) :: q(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(q), 4, 'q', 1, err)) return
    if (.not. fits(size(out), 4, 'out', 2, err)) return
    call finish(c_split_quaternion_to_matrix(q, out, detail), detail, err)
  end subroutine

  subroutine rm_split_quaternion_from_matrix(m, out, err)
    real(c_double), intent(in) :: m(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(m), 4, 'm', 1, err)) return
    if (.not. fits(size(out), 4, 'out', 2, err)) return
    call finish(c_split_quaternion_from_matrix(m, out, detail), detail, err)
  end subroutine

  subroutine rm_cross7(u, v, out, err)
    real(c_double), intent(in) :: u(:)
    real(c_double), intent(in) :: v(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(u), 7, 'u', 1, err)) return
    if (.not. fits(size(v), 7, 'v', 2, err)) return
    if (.not. fits(size(out), 7, 'out', 3, err)) return
    call finish(c_cross7(u, v, out, detail), detail, err)
  end subroutine

  subroutine rm_split_from_polar(rho, phi, out, err)
    real(c_double), intent(in) :: rho, phi
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    if (.not. fits(size(out), 2, 'out', 3, err)) return
    call finish(c_split_from_polar(rho, phi, out, detail), detail, err)
  end subroutine

  subroutine rm_split_quaternion_kind(q, out, err)
    real(c_double), intent(in) :: q(:)
    integer, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t) :: kind
    if (.not. fits(size(q), 4, 'q', 1, err)) return
    kind = 0_c_int8_t
    call finish(c_split_quaternion_kind(q, kind, detail), detail, err)
    if (err%code == RM_OK) out = int(kind)
  end subroutine

  subroutine rm_basis_product(sig, i, j, sgn, idx, err)
    integer, intent(in) :: sig(:)
    integer, intent(in) :: i, j
    integer, intent(inout) :: sgn, idx
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t) :: c_sgn
    integer(c_size_t) :: c_idx
    c_sgn = 0_c_int8_t
    c_idx = 0_c_size_t
    call finish(c_basis_product(gammas(sig), size(sig, kind=c_size_t), &
      int(i, c_size_t), int(j, c_size_t), c_sgn, c_idx, detail), detail, err)
    if (err%code /= RM_OK) return
    sgn = int(c_sgn)
    idx = int(c_idx)
  end subroutine

  subroutine rm_two_term_zero_divisors(sig, pairs, total, err)
    integer, intent(in) :: sig(:)
    integer, intent(inout) :: pairs(:, :)
    integer, intent(inout) :: total
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: found(:, :)
    integer(c_size_t) :: count
    integer :: n
    if (.not. fits(size(pairs, 1), 6, 'pairs', 2, err)) return
    allocate (found(6, size(pairs, 2)))
    found = 0_c_int8_t
    count = 0_c_size_t
    call finish(c_two_term_zero_divisors(gammas(sig), size(sig, kind=c_size_t), &
      found, size(pairs, 2, kind=c_size_t), count, detail), detail, err)
    if (err%code /= RM_OK) return
    total = int(count)
    n = min(total, size(pairs, 2))
    pairs(:, 1:n) = int(found(:, 1:n))
  end subroutine

  subroutine rm_is_zero_divisor_pair(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: b(:)
    logical, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: flag
    flag = 0_c_int32_t
    call finish(c_is_zero_divisor_pair(gammas(sig), &
      size(sig, kind=c_size_t), &
      a, &
      size(a, kind=c_size_t), &
      b, &
      size(b, kind=c_size_t), &
      flag, &
      detail), detail, err)
    if (err%code == RM_OK) out = flag /= 0
  end subroutine

  subroutine rm_is_commutative(sig, out, err)
    integer, intent(in) :: sig(:)
    logical, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: flag
    flag = 0_c_int32_t
    call finish(c_is_commutative(gammas(sig), &
      size(sig, kind=c_size_t), &
      flag, &
      detail), detail, err)
    if (err%code == RM_OK) out = flag /= 0
  end subroutine

  subroutine rm_is_associative(sig, out, err)
    integer, intent(in) :: sig(:)
    logical, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: flag
    flag = 0_c_int32_t
    call finish(c_is_associative(gammas(sig), &
      size(sig, kind=c_size_t), &
      flag, &
      detail), detail, err)
    if (err%code == RM_OK) out = flag /= 0
  end subroutine

  subroutine rm_is_alternative(sig, out, err)
    integer, intent(in) :: sig(:)
    logical, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: flag
    flag = 0_c_int32_t
    call finish(c_is_alternative(gammas(sig), &
      size(sig, kind=c_size_t), &
      flag, &
      detail), detail, err)
    if (err%code == RM_OK) out = flag /= 0
  end subroutine

  subroutine rm_is_flexible(sig, out, err)
    integer, intent(in) :: sig(:)
    logical, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: flag
    flag = 0_c_int32_t
    call finish(c_is_flexible(gammas(sig), &
      size(sig, kind=c_size_t), &
      flag, &
      detail), detail, err)
    if (err%code == RM_OK) out = flag /= 0
  end subroutine

  subroutine rm_is_composition(sig, out, err)
    integer, intent(in) :: sig(:)
    logical, intent(inout) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int32_t) :: flag
    flag = 0_c_int32_t
    call finish(c_is_composition(gammas(sig), &
      size(sig, kind=c_size_t), &
      flag, &
      detail), detail, err)
    if (err%code == RM_OK) out = flag /= 0
  end subroutine
end module
