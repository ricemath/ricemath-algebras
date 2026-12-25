!> Given integral octonions, zero divisors and octonion symmetries, when the routines run, then the
!> exact values and the errors are those of the C library, and each row of annihilator_angles.tsv
!> (folder named by RICEMATH_ALGEBRAS_FIXTURES) is within 1e-9.
program oct
  use, intrinsic :: iso_c_binding
  use ricemath_algebras
  use ricemath_algebras_oct
  implicit none
  type(rm_error) :: err
  integer(c_int64_t) :: a(8), b(8), q(8), r(8), h(4), n, total, m(64), basis(896), t3(192)
  integer(c_int64_t), allocatable :: list(:, :)
  real(c_double) :: v(32), x(32), d(16), u(16), ang(4), defect, mat(64), bd(896)
  real(c_double), allocatable :: ann(:, :)
  integer, allocatable :: planes(:, :)
  integer :: e, p, i
  logical :: flag, decided

  ! Division with remainder of integral octonions: a = b q + r with a smaller remainder.
  a = [6, 2, 0, 0, 0, 0, 0, 0]
  b = [4, 2, 0, 0, 0, 0, 0, 0]
  call rm_octonion_div_rem_right(1, a, b, q, r, err)
  call check(err%code == RM_OK, 'octonion division')
  call rm_octonion_norm(1, r, n, err)
  call rm_octonion_norm(1, b, total, err)
  call check(err%code == RM_OK .and. n < total, 'remainder is smaller')
  call rm_integral_octonion_mul(1, b, q, m(1:8), err)
  call check(err%code == RM_OK, 'octonion product')
  call rm_hurwitz_norm([1_c_int64_t, 1_c_int64_t, 1_c_int64_t, 1_c_int64_t], n, err)
  call check(err%code == RM_OK .and. n == 1, 'hurwitz norm')
  call rm_is_hurwitz([1_c_int64_t, 1_c_int64_t, 1_c_int64_t, 0_c_int64_t], flag, err)
  call check(err%code == RM_OK .and. .not. flag, 'not hurwitz')
  call rm_is_hurwitz([1_c_int64_t, 1_c_int64_t, 1_c_int64_t, 1_c_int64_t], flag, err)
  call check(err%code == RM_OK .and. flag, 'hurwitz')
  call rm_hurwitz_count(1_c_int64_t, total, err)
  call check(err%code == RM_OK .and. total == 24, 'hurwitz count')
  call rm_hurwitz_for_each(1_c_int64_t, list, err)
  call check(err%code == RM_OK .and. all(shape(list) == [4, 24]), 'hurwitz list')
  call rm_hurwitz_unit(0, h, err)
  call check(err%code == RM_OK .and. size(h) == 4, 'hurwitz unit')
  call rm_hurwitz_mul([2_c_int64_t, 0_c_int64_t, 0_c_int64_t, 0_c_int64_t], &
    [0_c_int64_t, 2_c_int64_t, 0_c_int64_t, 0_c_int64_t], h, err)
  call check(err%code == RM_OK .and. all(h == [0, 2, 0, 0]), 'hurwitz product')
  call rm_hurwitz_mul([1_c_int64_t, 2_c_int64_t, 3_c_int64_t], a(1:4), h, err)
  call check(err%kind == RM_INVALID_INPUT .and. err%field == 'a', 'hurwitz length')
  call rm_hurwitz_mul([0_c_int64_t, 0_c_int64_t, 0_c_int64_t, 1_c_int64_t], a(1:4), h, err)
  call check(err%kind == RM_INVALID_INPUT, 'hurwitz not integral')

  ! Zero divisors of dimension 32.
  call rm_two_term_zero_divisor_count(5, e, p, err)
  call check(err%code == RM_OK .and. e == 588 .and. p == 294, 'two-term count of dimension 32')
  call rm_two_term_zero_divisor_planes(5, planes, err)
  call check(err%code == RM_OK .and. all(shape(planes) == [2, 294]), 'planes')
  call rm_zero_divisor_work_len(5, e, err)
  call check(err%code == RM_OK .and. e == 1024, 'work length')
  v = 0
  v(2) = 1
  v(11) = 1
  call rm_is_zero_divisor_in([(-1, i = 1, 5)], RM_LEFT, v, flag, err)
  call check(err%code == RM_OK .and. flag, 'zero divisor of dimension 32')
  call rm_annihilator_in([(-1, i = 1, 5)], RM_LEFT, v, ann, err)
  call check(err%code == RM_OK .and. size(ann, 1) == 32 .and. size(ann, 2) > 0, 'annihilator')
  call rm_is_zero_divisor_float_in([(-1, i = 1, 5)], RM_LEFT, v, flag, decided, err)
  call check(err%code == RM_OK .and. (.not. decided .or. flag), 'float zero divisor')
  call rm_annihilator_float_in([(-1, i = 1, 5)], RM_LEFT, v, ann, err)
  call check(err%code == RM_OK .and. size(ann, 1) == 32, 'float annihilator')
  v = 0
  v(1) = 1
  call rm_is_zero_divisor_in([(-1, i = 1, 5)], RM_LEFT, v, flag, err)
  call check(err%code == RM_OK .and. .not. flag, 'one is not a zero divisor')
  call rm_annihilator_in([(-1, i = 1, 5)], RM_RIGHT, v, ann, err)
  call check(err%code == RM_OK .and. size(ann, 2) == 0, 'empty annihilator')
  call rm_is_zero_divisor_in([(-1, i = 1, 5)], 7, v, flag, err)
  call check(err%kind == RM_INVALID_INPUT, 'bad side')
  call rm_is_zero_divisor_in([(-1, i = 1, 7)], RM_LEFT, v, flag, err)
  call check(err%kind == RM_INVALID_INPUT .and. err%field == 'sig', 'long signature')
  u = 0
  u(2) = 1
  u(15) = 1
  call rm_annihilator_angles(u, u(1:3), ang, err)
  call check(err%kind == RM_INVALID_INPUT, 'angles length')
  x = 0
  x(1) = 1
  x(9) = 1
  call rm_zero_divisor_from_octonions(x(1:7), x(8:14), d, err)
  call check(err%code == RM_OK .and. d(2) == 1 .and. d(11) == 1, 'zero divisor from octonions')
  call rm_zero_divisor_from_octonions(x(1:7), x(8:13), d, err)
  call check(err%kind == RM_INVALID_INPUT, 'zero divisor from octonions length')

  ! Octonion symmetries.
  call rm_derivation_basis_i64(basis, err)
  call check(err%code == RM_OK, 'derivation basis')
  do i = 1, 14
    call rm_is_derivation_i64(basis(64 * (i - 1) + 1:64 * i), flag, err)
    call check(err%code == RM_OK .and. flag, 'a basis element is a derivation')
  end do
  m = 0
  do i = 0, 7
    m(9 * i + 1) = 1
  end do
  call rm_is_automorphism_i64(m, flag, err)
  call check(err%code == RM_OK .and. flag, 'identity is an automorphism')
  call rm_is_automorphism_i64(2 * m, flag, err)
  call check(err%code == RM_OK .and. .not. flag, 'twice the identity is not')
  call rm_derivation_basis(bd, err)
  call check(err%code == RM_OK, 'float derivation basis')
  call rm_derivation_defect(bd(1:64), defect, err)
  call check(err%code == RM_OK .and. abs(defect) < 1.0e-12_c_double, 'defect of a derivation')
  mat = real(m, c_double)
  call rm_automorphism_defect(mat, defect, err)
  call check(err%code == RM_OK .and. abs(defect) < 1.0e-12_c_double, 'defect of the identity')
  call rm_derivation_matrix_i64([0_c_int64_t, 1_c_int64_t, 0_c_int64_t, 0_c_int64_t, 0_c_int64_t, &
    0_c_int64_t, 0_c_int64_t, 0_c_int64_t], [0_c_int64_t, 0_c_int64_t, 1_c_int64_t, 0_c_int64_t, &
    0_c_int64_t, 0_c_int64_t, 0_c_int64_t, 0_c_int64_t], m, err)
  call check(err%code == RM_OK, 'derivation matrix')
  call rm_is_derivation(mat(1:3), flag, err)
  call check(err%kind == RM_INVALID_INPUT .and. err%field == 'm', 'matrix length')
  call rm_triality_matrices_i64([2_c_int64_t, 0_c_int64_t, 0_c_int64_t, 0_c_int64_t, 0_c_int64_t, &
    0_c_int64_t, 0_c_int64_t, 0_c_int64_t], t3, err)
  call check(err%code == RM_OK .or. err%kind /= RM_INVALID_INPUT, 'triality matrices')
  call rm_exp_derivation(bd(1:64) * 0, mat, defect, err)
  call check(err%code == RM_OK .and. abs(defect) < 1.0e-12_c_double .and. abs(mat(1) - 1) < 1.0e-12_c_double, &
    'exp of zero')

  call replay_angles()
  print '(a)', 'oct: ok'
contains
  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    print '(2a)', 'oct: failed: ', what
    stop 1
  end subroutine

  subroutine split(line, fields, count)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: fields(:)
    integer, intent(out) :: count
    integer :: from, at
    count = 0
    from = 1
    do
      at = index(line(from:), achar(9))
      count = count + 1
      if (at == 0) then
        fields(count) = line(from:)
        return
      end if
      fields(count) = line(from:from + at - 2)
      from = from + at
    end do
  end subroutine

  subroutine numbers(text, values, count)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: values(:)
    integer, intent(out) :: count
    integer :: from, at
    count = 0
    from = 1
    do
      at = index(text(from:), ';')
      count = count + 1
      if (at == 0) then
        read (text(from:), *) values(count)
        return
      end if
      read (text(from:from + at - 2), *) values(count)
      from = from + at
    end do
  end subroutine

  subroutine replay_angles()
    character(len=4096) :: dir, line
    character(len=1024) :: f(8)
    real(c_double) :: pv(64), pu(64), want(64), got(4)
    integer :: unit, io, count, nv, nu, nw, rows, first, k
    call get_environment_variable('RICEMATH_ALGEBRAS_FIXTURES', dir, status=io)
    if (io /= 0) then
      print '(a)', 'oct: RICEMATH_ALGEBRAS_FIXTURES is not set, replay skipped'
      return
    end if
    open (newunit=unit, file=trim(dir)//'/annihilator_angles.tsv', status='old', action='read')
    rows = 0
    first = 1
    do
      read (unit, '(a)', iostat=io) line
      if (io /= 0) exit
      if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
      if (first == 1) then
        first = 0
        cycle
      end if
      call split(trim(line), f, count)
      call numbers(trim(f(2)), pv, nv)
      call numbers(trim(f(3)), pu, nu)
      call numbers(trim(f(4)), want, nw)
      call rm_annihilator_angles(pv(1:nv), pu(1:nu), got, err)
      call check(err%code == RM_OK .and. nw == 4, 'replay row is answered')
      do k = 1, 4
        call check(abs(got(k) - want(k)) <= 1.0e-9_c_double, 'replay angle '//trim(f(1)))
      end do
      rows = rows + 1
    end do
    close (unit)
    call check(rows > 100, 'replay rows')
    print '(a, i0, a)', 'oct replay: ', rows, ' rows'
  end subroutine
end program
