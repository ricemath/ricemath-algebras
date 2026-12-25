!> Given exact fractions, big fractions, intervals, fast products, rotations and octonion tables,
!> when they are called, then the results are the known values and the errors are reported.
program hyper
  use, intrinsic :: iso_c_binding
  use ricemath_algebras
  use ricemath_algebras_hyper
  implicit none
  type(rm_error) :: err
  integer(c_int64_t) :: n, d, an(4), ad(4), bn(4), bd(4), on(4), od(4)
  character(len=:), allocatable :: text
  real(c_double) :: ia(2, 1), ib(2, 1), io(2, 1), q(4), p(4), o4(4), o8(8), r8(8), pr(8), ov(3)
  real(c_double) :: z3(3, 3), cov(3, 3), m(9), z4(4, 4), cov4(4, 4), angle
  integer :: sign, index
  logical :: locked

  call rm_ratio_inverse(-3_c_int64_t, 8_c_int64_t, n, d, err)
  call check(err%code == RM_OK .and. n == -8 .and. d == 3, 'exact inverse')
  call rm_ratio_new(2_c_int64_t, -4_c_int64_t, n, d, err)
  call check(err%code == RM_OK .and. n == -1 .and. d == 2, 'normalize')
  call rm_ratio_inverse(0_c_int64_t, 1_c_int64_t, n, d, err)
  call check(err%kind == RM_NO_VALUE, 'inverse of zero')
  call rm_ratio_new(1_c_int64_t, 0_c_int64_t, n, d, err)
  call check(err%kind == RM_INVALID_INPUT, 'zero denominator')

  an = [0, 1, 0, 0]
  ad = 1
  bn = [0, 0, 1, 0]
  bd = 1
  call rm_exact_mul([-1, -1], an, ad, bn, bd, on, od, err)
  call check(err%code == RM_OK .and. all(on == [0, 0, 0, 1]) .and. all(od == 1), 'exact i*j = k')
  call rm_exact_conj([-1, -1], an, ad, on, od, err)
  call check(err%code == RM_OK .and. all(on == [0, -1, 0, 0]), 'exact conjugate')
  an = 1
  ad = 2
  call rm_exact_norm([-1, -1], an, ad, n, d, err)
  call check(err%code == RM_OK .and. n == 1 .and. d == 1, 'exact norm')
  call rm_exact_mul([-1, -1], an, ad, bn(1:3), bd(1:3), on, od, err)
  call check(err%kind == RM_INVALID_INPUT, 'exact length')

  call rm_big_ratio_normalize('6/4', text, err)
  call check(err%code == RM_OK .and. text == '3/2', 'big normalize')
  call rm_big_ratio_quotient('1/3', '2/3', text, err)
  call check(err%code == RM_OK .and. text == '1/2', 'big quotient')
  call rm_big_ratio_quotient('1', '0', text, err)
  call check(err%kind == RM_NO_VALUE, 'big quotient by zero')

  ia(:, 1) = [1.0_c_double, 2.0_c_double]
  ib(:, 1) = [-3.0_c_double, 4.0_c_double]
  call rm_interval_mul([integer ::], ia, ib, io, err)
  call check(err%code == RM_OK .and. io(1, 1) <= -6 .and. io(2, 1) >= 8, 'interval product')
  ia(:, 1) = [-1.0_c_double, 1.0_c_double]
  call rm_interval_inverse([integer ::], ia, io, err)
  call check(err%kind == RM_NO_VALUE, 'interval inverse holds zero')
  ia(:, 1) = [2.0_c_double, 4.0_c_double]
  call rm_interval_inverse([integer ::], ia, io, err)
  call check(err%code == RM_OK .and. io(1, 1) <= 0.25_c_double .and. io(2, 1) >= 0.5_c_double, &
    'interval inverse')
  call rm_interval_norm([integer ::], ia, io(:, 1), err)
  call check(err%code == RM_OK .and. io(1, 1) <= 4 .and. io(2, 1) >= 16, 'interval norm')

  q = [1, 2, 3, 4]
  p = [-2.0_c_double, 0.5_c_double, 1.0_c_double, 3.0_c_double]
  call rm_quaternion_mul(q, p, o4, err)
  call rm_mul([-1, -1], q, p, ov(1:1), err)
  call check(err%kind == RM_INVALID_INPUT, 'general product length is checked')
  call rm_mul([-1, -1], q, p, pr(1:4), err)
  call check(err%code == RM_OK .and. all(abs(pr(1:4) - o4) < 1.0e-12_c_double), 'quaternion fast product')
  o8 = [1, 2, 3, 4, 5, 6, 7, 8]
  r8 = [8, -7, 6, -5, 4, -3, 2, -1]
  call rm_octonion_mul(o8, r8, pr, err)
  call check(err%code == RM_OK, 'octonion product')
  call rm_split_octonion_mul(o8, r8, pr, err)
  call check(err%code == RM_OK, 'split octonion product')
  call rm_quaternion_mul(q(1:2), p, o4, err)
  call check(err%kind == RM_INVALID_INPUT, 'fast product length')

  call rm_octonion_table_product(0, 1, 1, sign, index, err)
  call check(err%code == RM_OK .and. sign == -1 .and. index == 0, 'table e1 e1')
  call rm_octonion_table_product(1, 0, 5, sign, index, err)
  call check(err%code == RM_OK .and. sign == 1 .and. index == 5, 'table e0 e5')
  call rm_octonion_table_product(0, 8, 0, sign, index, err)
  call check(err%kind == RM_INVALID_INPUT, 'table index out of range')

  call rm_from_axis_angle([0.0_c_double, 0.0_c_double, 1.0_c_double], acos(-1.0_c_double) / 2, q, err)
  call check(err%code == RM_OK, 'axis angle')
  call rm_rotate(q, [1.0_c_double, 0.0_c_double, 0.0_c_double], ov, err)
  call check(err%code == RM_OK .and. abs(ov(2) - 1) < 1.0e-12_c_double .and. abs(ov(1)) < 1.0e-12_c_double, &
    'quarter turn')
  call rm_rotation_to_matrix(q, m, err)
  call check(err%code == RM_OK .and. abs(m(4) - 1) < 1.0e-12_c_double, 'rotation matrix')
  z3 = 0
  call rm_rotate_u(q, z3, [1.0_c_double, 0.0_c_double, 0.0_c_double], z3, ov, cov, err)
  call check(err%code == RM_OK .and. all(abs(cov) < 1.0e-15_c_double), 'zero covariance stays zero')
  z3 = 0
  z3(1, 1) = 0.01_c_double
  z3(2, 2) = 0.01_c_double
  z3(3, 3) = 0.01_c_double
  call rm_rotate_u(q, z3, [1.0_c_double, 0.0_c_double, 0.0_c_double], z3 * 0, ov, cov, err)
  call check(err%code == RM_OK .and. any(cov > 0), 'covariance grows')
  call rm_compose_u([1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], z3 * 0, &
    [1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], z3 * 0, o4, cov, err)
  call check(err%code == RM_OK .and. abs(o4(1) - 1) < 1.0e-15_c_double, 'compose identity')
  call rm_inverse_rotation_u([1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], z3 * 0, o4, cov, err)
  call check(err%code == RM_OK .and. abs(o4(1) - 1) < 1.0e-15_c_double, 'inverse identity')
  call rm_angle_between([1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], q, angle, err)
  call check(err%code == RM_OK .and. abs(angle - acos(-1.0_c_double) / 2) < 1.0e-12_c_double, 'angle')
  call rm_slerp([1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], q, 0.0_c_double, o4, err)
  call check(err%code == RM_OK .and. abs(o4(1) - 1) < 1.0e-12_c_double, 'slerp at 0')
  z4 = 0
  call rm_mul_u([-1, -1], [0.0_c_double, 1.0_c_double, 0.0_c_double, 0.0_c_double], z4, &
    [0.0_c_double, 0.0_c_double, 1.0_c_double, 0.0_c_double], z4, o4, cov4, err)
  call check(err%code == RM_OK .and. abs(o4(4) - 1) < 1.0e-15_c_double .and. all(cov4 == 0), 'mul_u')
  ! Conversions: known values, round trips and invalid input.
  call rm_from_rotation_vector([acos(-1.0_c_double), 0.0_c_double, 0.0_c_double], o4, err)
  call check(err%code == RM_OK .and. abs(o4(2) - 1) < 1.0e-12_c_double .and. abs(o4(1)) < 1.0e-12_c_double, &
    'from_rotation_vector pi about x')
  call rm_to_rotation_vector(o4, ov, err)
  call check(err%code == RM_OK .and. abs(ov(1) - acos(-1.0_c_double)) < 1.0e-12_c_double, 'to_rotation_vector')
  call rm_from_euler([0.3_c_double, 0.7_c_double, -1.2_c_double], 0, o4, err)
  call check(err%code == RM_OK .and. abs(o4(1) - 0.737658583388436_c_double) < 1.0e-14_c_double, 'from_euler xyz')
  call rm_to_euler(o4, 0, ov, locked, err)
  call check(err%code == RM_OK .and. .not. locked .and. abs(ov(2) - 0.7_c_double) < 1.0e-12_c_double, 'to_euler')
  call rm_to_axis_angle([cos(0.25_c_double), 0.0_c_double, sin(0.25_c_double), 0.0_c_double], ov, angle, err)
  call check(err%code == RM_OK .and. abs(angle - 0.5_c_double) < 1.0e-12_c_double .and. abs(ov(2) - 1) < 1.0e-12_c_double, &
    'to_axis_angle')
  call rm_from_euler([0.1_c_double, 0.2_c_double, 0.3_c_double], 0, o4, err)
  call rm_rotation_to_matrix(o4, m, err)
  call rm_rotation_from_matrix(m, q, err)
  call check(err%code == RM_OK .and. all(abs(q - o4) < 1.0e-12_c_double), 'matrix round trip')
  call rm_mean_rotation(reshape([o4, o4], [4, 2]), [1.0_c_double, 2.0_c_double], q, err)
  call check(err%code == RM_OK .and. all(abs(abs(q) - abs(o4)) < 1.0e-12_c_double), 'mean of equal rotations')
  call rm_from_euler([0.1_c_double, 0.2_c_double, 0.3_c_double], 12, o4, err)
  call check(err%code == RM_INVALID_INPUT .or. err%kind == RM_INVALID_INPUT, 'bad order is invalid input')
  call rm_mean_rotation(reshape([o4, o4], [4, 2]), [1.0_c_double], q, err)
  call check(err%kind == RM_INVALID_INPUT, 'mean needs one weight each')
  print '(a)', 'hyper: ok'
contains
  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    print '(2a)', 'hyper: failed: ', what
    stop 1
  end subroutine
end program
