program quaternions
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_algebras
  implicit none
  integer, parameter :: sig(2) = [-1, -1]
  real(c_double) :: a(4), b(4), product(4)
  type(rm_error) :: err

  a = real([1, 3, -4, -3], c_double)
  b = real([7, -4, -1, 3], c_double)
  call rm_mul(sig, a, b, product, err)
  if (err%code /= RM_OK) stop 1
  print '(a, 4f7.1)', 'product:', product

  a = 0
  call rm_inverse(sig, a, product, err)
  if (err%code /= RM_OK) then
    print '(4a)', 'inverse of zero: ', rm_error_kind_name(err%code), ': ', trim(err%reason)
  end if
end program
