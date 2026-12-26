!> Given the exact division, determinant and uncertain quotient routines, when they run on the rows of
!> coefficients.tsv and sedenion.tsv (the data of the Python tests) and on bad input, then the results
!> are equal and the errors are reported. RICEMATH_ALGEBRAS_FIXTURES names tests/fixtures.
program division_exact
  use, intrinsic :: iso_c_binding
  use ricemath_algebras
  use ricemath_algebras_hyper
  implicit none
  character(len=:), allocatable :: dir
  integer :: dlen, counted
  integer(c_int64_t) :: an(128), ad(128), bn(128), bd(128), cn(128), cd(128), on(128), od(128)
  integer(c_int64_t) :: wn(128), wd(128), qn, qd
  real(c_double) :: z4(4, 4), cov4(4, 4), o4(4), ins(1, 1), covs(1, 1, 1), ov1(1), cv1(1, 1)
  type(rm_error) :: err

  call get_environment_variable('RICEMATH_ALGEBRAS_FIXTURES', length=dlen)
  if (dlen == 0) error stop 'division_exact: RICEMATH_ALGEBRAS_FIXTURES is not set'
  allocate (character(len=dlen) :: dir)
  call get_environment_variable('RICEMATH_ALGEBRAS_FIXTURES', dir)

  call replay_coefficients()
  call replay_sedenion()

  ! A commutative algebra has a zero associator; bad input is reported.
  call rm_associator_exact([-1], [1_c_int64_t, 2_c_int64_t], [1_c_int64_t, 1_c_int64_t], &
    [3_c_int64_t, 4_c_int64_t], [1_c_int64_t, 1_c_int64_t], [5_c_int64_t, 6_c_int64_t], &
    [1_c_int64_t, 1_c_int64_t], on(1:2), od(1:2), err)
  call check(err%code == RM_OK .and. all(on(1:2) == 0), 'associator in a commutative algebra')
  call rm_left_determinant([1_c_int64_t, 2_c_int64_t, 3_c_int64_t], [1_c_int64_t, 1_c_int64_t, 1_c_int64_t], qn, qd, err)
  call check(err%kind == RM_INVALID_INPUT, 'determinant needs 16 fractions')
  call rm_zero_divisor_quartic([1_c_int64_t], [1_c_int64_t], qn, qd, err)
  call check(err%kind == RM_INVALID_INPUT, 'quartic needs 16 fractions')
  call rm_inverse_exact([-1], [0_c_int64_t, 0_c_int64_t], [1_c_int64_t, 1_c_int64_t], on(1:2), od(1:2), err)
  call check(err%kind == RM_NO_VALUE, 'zero has no inverse')

  ! Zero covariance gives zero covariance; x * x has variance 4 at x = 2 with variance 0.25.
  z4 = 0
  call rm_div_right_u([-1, -1], [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double], z4, &
    [0.5_c_double, -1.0_c_double, 2.0_c_double, 0.25_c_double], z4, o4, cov4, err)
  call check(err%code == RM_OK .and. all(cov4 == 0), 'div_right_u zero covariance')
  call rm_div_left_u([-1, -1], [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double], z4, &
    [0.5_c_double, -1.0_c_double, 2.0_c_double, 0.25_c_double], z4, o4, cov4, err)
  call check(err%code == RM_OK .and. all(cov4 == 0), 'div_left_u zero covariance')
  call rm_div_right_u([-1, -1], [1.0_c_double, 2.0_c_double, 3.0_c_double], z4, &
    [0.5_c_double, -1.0_c_double, 2.0_c_double, 0.25_c_double], z4, o4, cov4, err)
  call check(err%kind == RM_INVALID_INPUT, 'div_right_u bad size')
  ins(1, 1) = 2.0_c_double
  covs(1, 1, 1) = 0.25_c_double
  call rm_evaluate_u([integer ::], [0_c_int32_t, 0_c_int32_t, -1_c_int32_t], ins, covs, ov1, cv1, err)
  call check(err%code == RM_OK .and. abs(ov1(1) - 4) < 1.0e-15_c_double .and. abs(cv1(1, 1) - 4) < 1.0e-12_c_double, &
    'evaluate_u x * x')
  call rm_evaluate_u([integer ::], [-1_c_int32_t], ins, covs, ov1, cv1, err)
  call check(err%kind == RM_INVALID_INPUT, 'evaluate_u bad expression')
  print '(a)', 'division_exact: ok'
contains
  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    print '(2a)', 'division_exact: failed: ', what
    stop 1
  end subroutine

  !> Splits line at the tabs into fields of at most 4096 characters.
  subroutine fields(line, f, nf)
    character(len=*), intent(in) :: line
    character(len=4096), intent(out) :: f(8)
    integer, intent(out) :: nf
    integer :: s, t
    nf = 0
    f = ''
    s = 1
    do while (nf < 8)
      t = index(line(s:), achar(9))
      nf = nf + 1
      if (t == 0) then
        f(nf) = line(s:)
        return
      end if
      f(nf) = line(s:s + t - 2)
      s = s + t
    end do
  end subroutine

  !> The real parts of "re/den,im/den;..." as fractions; ok is false for a part with an imaginary
  !> part or a part that does not fit 64 bits.
  subroutine parse_vec(text, num, den, n, ok)
    character(len=*), intent(in) :: text
    integer(c_int64_t), intent(out) :: num(:), den(:)
    integer, intent(out) :: n
    logical, intent(out) :: ok
    integer :: s, t, c, sl, ios
    character(len=:), allocatable :: comp, re, im
    ok = .true.
    n = 0
    s = 1
    do
      t = index(text(s:len_trim(text)), ';')
      if (t == 0) then
        comp = text(s:len_trim(text))
      else
        comp = text(s:s + t - 2)
      end if
      c = index(comp, ',')
      if (c == 0) then
        re = comp
        im = '0/1'
      else
        re = comp(:c - 1)
        im = comp(c + 1:)
      end if
      if (im /= '0/1') ok = .false.
      sl = index(re, '/')
      n = n + 1
      if (n > size(num)) then
        ok = .false.
        return
      end if
      read (re(:sl - 1), *, iostat=ios) num(n)
      if (ios /= 0) ok = .false.
      read (re(sl + 1:), *, iostat=ios) den(n)
      if (ios /= 0) ok = .false.
      if (t == 0) exit
      s = s + t
    end do
  end subroutine

  subroutine parse_sig(text, sig, n)
    character(len=*), intent(in) :: text
    integer, intent(out) :: sig(6)
    integer, intent(out) :: n
    integer :: s, t
    n = 0
    sig = 0
    if (trim(text) == '-') return
    s = 1
    do
      t = index(text(s:len_trim(text)), ',')
      n = n + 1
      if (t == 0) then
        read (text(s:len_trim(text)), *) sig(n)
        exit
      end if
      read (text(s:s + t - 2), *) sig(n)
      s = s + t
    end do
  end subroutine

  subroutine replay_coefficients()
    character(len=8192) :: line
    character(len=4096) :: f(8)
    integer :: u, ios, nf, ns, na, nb, nw, sig(6)
    logical :: oka, okb, okw
    counted = 0
    open (newunit=u, file=dir // '/coefficients.tsv', status='old', action='read')
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
      call fields(trim(line), f, nf)
      if (nf < 6 .or. trim(f(2)) /= '0') cycle
      if (trim(f(1)) /= 'inverse_exact' .and. trim(f(1)) /= 'div_right_exact' &
        .and. trim(f(1)) /= 'div_left_exact') cycle
      call parse_sig(f(3), sig, ns)
      call parse_vec(trim(f(4)), an, ad, na, oka)
      call parse_vec(trim(f(5)), bn, bd, nb, okb)
      if (.not. (oka .and. okb) .or. na /= 2**ns) cycle
      if (trim(f(6)) == 'NoValue') then
        call run_row(trim(f(1)), sig(:ns), na, nb)
        call check(err%kind == RM_NO_VALUE, 'no value row ' // trim(f(1)))
      else
        call parse_vec(trim(f(6)), wn, wd, nw, okw)
        if (.not. okw) cycle
        call run_row(trim(f(1)), sig(:ns), na, nb)
        call check(err%code == RM_OK, 'row ' // trim(f(1)))
        call check(all(on(:nw) == wn(:nw)) .and. all(od(:nw) == wd(:nw)), 'value ' // trim(f(1)))
      end if
      counted = counted + 1
    end do
    close (u)
    call check(counted > 10, 'enough coefficient rows')
  end subroutine

  subroutine run_row(name, sig, na, nb)
    character(len=*), intent(in) :: name
    integer, intent(in) :: sig(:)
    integer, intent(in) :: na, nb
    on = 0
    od = 1
    select case (name)
    case ('inverse_exact')
      call rm_inverse_exact(sig, bn(:nb), bd(:nb), on(:na), od(:na), err)
    case ('div_right_exact')
      call rm_div_right_exact(sig, an(:na), ad(:na), bn(:nb), bd(:nb), on(:na), od(:na), err)
    case default
      call rm_div_left_exact(sig, an(:na), ad(:na), bn(:nb), bd(:nb), on(:na), od(:na), err)
    end select
  end subroutine

  subroutine replay_sedenion()
    character(len=8192) :: line
    character(len=4096) :: f(8)
    integer :: u, ios, nf, nv, k
    logical :: ok
    integer(c_int64_t) :: want
    counted = 0
    open (newunit=u, file=dir // '/sedenion.tsv', status='old', action='read')
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
      call fields(trim(line), f, nf)
      if (nf < 6) cycle
      if (trim(f(1)) /= 'zero_divisor_quartic' .and. trim(f(1)) /= 'left_determinant') cycle
      ! The coefficients are whole numbers; add the denominator 1 to each.
      ok = .true.
      nv = 1 + count([(f(4)(k:k) == ';', k=1, len_trim(f(4)))])
      call parse_vec(trim(fraction_text(f(4))), an, ad, nv, ok)
      read (f(6), *, iostat=ios) want
      if (.not. ok .or. ios /= 0) cycle
      if (trim(f(1)) == 'zero_divisor_quartic') then
        call rm_zero_divisor_quartic(an(:nv), ad(:nv), qn, qd, err)
      else
        call rm_left_determinant(an(:nv), ad(:nv), qn, qd, err)
      end if
      call check(err%code == RM_OK .and. qn == want .and. qd == 1, 'sedenion ' // trim(f(1)))
      counted = counted + 1
    end do
    close (u)
    call check(counted > 10, 'enough sedenion rows')
  end subroutine

  !> "1;2;3" becomes "1/1;2/1;3/1".
  function fraction_text(text) result(r)
    character(len=*), intent(in) :: text
    character(len=:), allocatable :: r
    integer :: k
    r = ''
    do k = 1, len_trim(text)
      if (text(k:k) == ';') then
        r = r // '/1;'
      else
        r = r // text(k:k)
      end if
    end do
    r = r // '/1'
  end function
end program
