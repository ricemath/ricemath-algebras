!> Given input the library rejects, the caller gets a status and the program goes on.
program errors
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_algebras
  implicit none
  real(c_double) :: out(4), one(4), zero(4), short(1), value
  type(rm_error) :: err

  one = [1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double]
  zero = 0

  out = 7
  call rm_inverse([-1, -1], zero, out, err)
  call check(err%kind == RM_NO_VALUE .and. all(out == 7), 'inverse of zero')
  call rm_mul([-1, -1], one, one(1:2), out, err)
  call check(err%kind == RM_INVALID_INPUT .and. err%field == 'b' .and. err%position > 0, 'wrong length')
  call rm_norm([5], one(1:2), value, err)
  call check(err%kind == RM_INVALID_INPUT, 'signature value out of range')
  call rm_cross7(one, one, out, err)
  call check(err%kind == RM_INVALID_INPUT .and. err%field == 'u', 'cross7 length')
  call rm_split_sqrt(one, out, err)
  call check(err%kind == RM_INVALID_INPUT .and. err%field == 'z', 'split length')
  call rm_split_quaternion_to_matrix(one, short, err)
  call check(err%kind == RM_INVALID_INPUT .and. err%field == 'out', 'short output')
  call check(rm_error_kind_name(err%code) == 'invalid_input', 'kind name')
  call check(rm_version() == '0.1.1', 'version')
  call rm_inverse([-1, -1], one, out, err)
  call check(err%code == RM_OK .and. all(out == one), 'call after errors')
  print '(a)', 'errors: ok'
contains
  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    print '(2a)', 'errors: failed: ', what
    stop 1
  end subroutine
end program
