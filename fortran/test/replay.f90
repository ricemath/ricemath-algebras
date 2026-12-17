!> Given each row of the fixtures as the C library answers it, when the module is called, then
!> the status, the argument name and the bits of the result agree. The rows are the output of
!> `fixture_results --c-api`, named by RICEMATH_ALGEBRAS_RESULTS.
program replay
  use, intrinsic :: iso_c_binding, only: c_double
  use, intrinsic :: iso_fortran_env, only: int64, iostat_end
  use ricemath_algebras
  implicit none
  integer, parameter :: DP = c_double, LINE_MAX = 1048576, FUNCTIONS = 55
  character(len=LINE_MAX) :: line
  character(len=4096) :: path
  character(len=64) :: name, field
  real(DP), allocatable :: slots(:), want(:), got(:)
  integer :: unit, io, status, number, rows, expected_rows, bad, at, from(10), k
  logical :: seen(0:FUNCTIONS - 1)
  type(rm_error) :: err

  call get_environment_variable('RICEMATH_ALGEBRAS_RESULTS', path, status=io)
  if (io /= 0) error stop 'replay: RICEMATH_ALGEBRAS_RESULTS is not set'
  open (newunit=unit, file=trim(path), status='old', action='read')
  rows = 0
  bad = 0
  expected_rows = -1
  seen = .false.
  do
    read (unit, '(a)', iostat=io) line
    if (io == iostat_end) exit
    if (io /= 0 .or. line(LINE_MAX:) /= ' ') then
      print *, 'replay: cannot read a row', io, rows
      error stop
    end if
    if (line(1:4) == 'END ') then
      read (line(5:), *) expected_rows
      cycle
    end if
    ! R, type, number, function, case, slots, results, status, field
    from(1) = 1
    do k = 2, 9
      at = index(line(from(k - 1):), achar(9))
      if (at == 0) error stop 'replay: bad row'
      from(k) = from(k - 1) + at
    end do
    from(10) = len_trim(line) + 2
    read (line(from(3):from(4) - 2), *) number
    name = line(from(4):from(5) - 2)
    call decode(line(from(6):from(7) - 2), slots)
    call decode(line(from(7):from(8) - 2), want)
    read (line(from(8):from(9) - 2), *) status
    field = line(from(9):from(10) - 2)
    if (field == '-') field = ''
    call run(trim(name), slots, got, err)
    rows = rows + 1
    seen(number) = .true.
    if (err%code /= status .or. trim(err%field) /= trim(field)) then
      call report('status')
    else if (status == 0) then
      if (size(got) /= size(want)) then
        call report('length')
      else if (any(transfer(got, [0_int64]) /= transfer(want, [0_int64]))) then
        call report('bits')
      end if
    end if
  end do
  close (unit)
  print '(a, i0, a, i0, a)', 'replay: ', rows, ' rows, ', bad, ' differ'
  if (bad > 0 .or. rows /= expected_rows .or. .not. all(seen)) stop 1

contains

  subroutine report(what)
    character(len=*), intent(in) :: what
    bad = bad + 1
    if (bad > 10) return
    print '(6a, i0, a, i0, 4a)', 'differs in ', what, ': ', trim(name), ' ', &
      line(from(5):from(6) - 2)//' got ', err%code, ' want ', status, ' ', trim(err%field), '/', trim(field)
  end subroutine

  !> Numbers are 16 hex digits of the bits, joined with commas; `-` is the empty list.
  subroutine decode(text, values)
    character(len=*), intent(in) :: text
    real(DP), allocatable, intent(out) :: values(:)
    integer(int64) :: bits
    integer :: i, n
    n = 0
    if (text /= '-') n = (len(text) + 1) / 17
    allocate (values(n))
    do i = 1, n
      read (text(17 * i - 16:17 * i - 1), '(z16)') bits
      values(i) = transfer(bits, values(i))
    end do
  end subroutine

  !> Take the next n values of the row.
  function take(slots, pos, n) result(values)
    real(DP), intent(in) :: slots(:)
    integer, intent(inout) :: pos
    integer, intent(in) :: n
    real(DP), allocatable :: values(:)
    values = slots(pos + 1:min(pos + n, size(slots)))
    pos = pos + n
  end function

  !> Take a count and then that many values.
  function counted(slots, pos) result(values)
    real(DP), intent(in) :: slots(:)
    integer, intent(inout) :: pos
    real(DP), allocatable :: values(:)
    integer :: n
    n = int(slots(pos + 1))
    pos = pos + 1
    values = take(slots, pos, n)
  end function

  !> An integer argument; a value that is not a whole number from 0 becomes 64 (refused).
  integer function whole(value)
    real(DP), intent(in) :: value
    whole = 64
    if (value >= 0 .and. value < 1.0e9_DP) then
      if (value == aint(value)) whole = int(value)
    end if
  end function

  subroutine run(name, slots, got, err)
    character(len=*), intent(in) :: name
    real(DP), intent(in) :: slots(:)
    real(DP), allocatable, intent(out) :: got(:)
    type(rm_error), intent(out) :: err
    integer, allocatable :: sig(:), pairs(:, :)
    real(DP), allocatable :: a(:), b(:), c(:)
    real(DP) :: value
    integer :: pos, levels, i, j, sgn, idx, total, kind
    logical :: flag

    pos = 0
    levels = 0
    value = 0
    flag = .false.
    select case (name)
    case ('cross7')
      a = take(slots, pos, 7)
      b = slots(pos + 1:)
      allocate (got(7))
      call rm_cross7(a, b, got, err)
      return
    case ('split_from_polar')
      allocate (got(2))
      call rm_split_from_polar(slots(1), slots(2), got, err)
      return
    case ('split_polar', 'to_null_basis', 'from_null_basis', 'split_sqrt', 'split_sin', &
          'split_cos', 'split_quaternion_to_matrix', 'split_quaternion_from_matrix')
      allocate (got(size(slots)))
      select case (name)
      case ('split_polar'); call rm_split_polar(slots, got, err)
      case ('to_null_basis'); call rm_to_null_basis(slots, got, err)
      case ('from_null_basis'); call rm_from_null_basis(slots, got, err)
      case ('split_sqrt'); call rm_split_sqrt(slots, got, err)
      case ('split_sin'); call rm_split_sin(slots, got, err)
      case ('split_cos'); call rm_split_cos(slots, got, err)
      case ('split_quaternion_to_matrix'); call rm_split_quaternion_to_matrix(slots, got, err)
      case default; call rm_split_quaternion_from_matrix(slots, got, err)
      end select
      return
    case ('split_quaternion_kind')
      kind = 0
      call rm_split_quaternion_kind(slots, kind, err)
      got = [real(kind, DP)]
      return
    end select

    if (name(1:5) == 'dual_') then
      a = take(slots, pos, 2)
      allocate (got(2))
      select case (name)
      case ('dual_sin'); call rm_dual_sin(a, got, err)
      case ('dual_cos'); call rm_dual_cos(a, got, err)
      case ('dual_tan'); call rm_dual_tan(a, got, err)
      case ('dual_sinh'); call rm_dual_sinh(a, got, err)
      case ('dual_cosh'); call rm_dual_cosh(a, got, err)
      case ('dual_tanh'); call rm_dual_tanh(a, got, err)
      case ('dual_atan'); call rm_dual_atan(a, got, err)
      case ('dual_sqrt'); call rm_dual_sqrt(a, got, err)
      case ('dual_powf'); call rm_dual_powf(a, slots(3), got, err)
      case ('dual_asin'); call rm_dual_asin(a, got, err)
      case ('dual_acos'); call rm_dual_acos(a, got, err)
      case ('dual_asinh'); call rm_dual_asinh(a, got, err)
      case ('dual_acosh'); call rm_dual_acosh(a, got, err)
      case ('dual_atanh'); call rm_dual_atanh(a, got, err)
      case ('dual_exp_m1'); call rm_dual_exp_m1(a, got, err)
      case ('dual_ln_1p'); call rm_dual_ln_1p(a, got, err)
      case default; error stop 'replay: unknown dual function'
      end select
      return
    end if

    ! All other rows start with the signature.
    a = counted(slots, pos)
    levels = min(size(a), 7)
    allocate (sig(levels))
    do i = 1, levels
      sig(i) = 2
      if (any(a(i) == [-1.0_DP, 0.0_DP, 1.0_DP])) sig(i) = int(a(i))
    end do

    select case (name)
    case ('basis_product')
      i = whole(slots(pos + 1))
      j = whole(slots(pos + 2))
      sgn = 0
      idx = 0
      call rm_basis_product(sig, i, j, sgn, idx, err)
      got = [real(sgn, DP), real(idx, DP)]
    case ('two_term_zero_divisors')
      allocate (pairs(6, int(slots(pos + 1))))
      pairs = 0
      total = 0
      call rm_two_term_zero_divisors(sig, pairs, total, err)
      got = [real(total, DP), real(reshape(pairs(:, 1:min(total, size(pairs, 2))), &
                                           [6 * min(total, size(pairs, 2))]), DP)]
    case ('is_commutative', 'is_associative', 'is_alternative', 'is_flexible', 'is_composition')
      select case (name)
      case ('is_commutative'); call rm_is_commutative(sig, flag, err)
      case ('is_associative'); call rm_is_associative(sig, flag, err)
      case ('is_alternative'); call rm_is_alternative(sig, flag, err)
      case ('is_flexible'); call rm_is_flexible(sig, flag, err)
      case default; call rm_is_composition(sig, flag, err)
      end select
      got = [merge(1.0_DP, 0.0_DP, flag)]
    case ('is_zero_divisor_pair')
      a = counted(slots, pos)
      b = slots(pos + 1:)
      call rm_is_zero_divisor_pair(sig, a, b, flag, err)
      got = [merge(1.0_DP, 0.0_DP, flag)]
    case ('conj', 'inverse', 'exp', 'ln', 'sin', 'cos', 'sinh', 'cosh', 'norm', &
          'left_mul_matrix', 'right_mul_matrix')
      a = slots(pos + 1:)
      if (name == 'norm') then
        call rm_norm(sig, a, value, err)
        got = [value]
        return
      end if
      if (name(max(1, len(name) - 6):) == '_matrix') then
        allocate (got(4**levels))
      else
        allocate (got(2**levels))
      end if
      select case (name)
      case ('conj'); call rm_conj(sig, a, got, err)
      case ('inverse'); call rm_inverse(sig, a, got, err)
      case ('exp'); call rm_exp(sig, a, got, err)
      case ('ln'); call rm_ln(sig, a, got, err)
      case ('sin'); call rm_sin(sig, a, got, err)
      case ('cos'); call rm_cos(sig, a, got, err)
      case ('sinh'); call rm_sinh(sig, a, got, err)
      case ('cosh'); call rm_cosh(sig, a, got, err)
      case ('left_mul_matrix'); call rm_left_mul_matrix(sig, a, got, err)
      case default; call rm_right_mul_matrix(sig, a, got, err)
      end select
    case default
      allocate (got(2**levels))
      a = counted(slots, pos)
      select case (name)
      case ('powf'); call rm_powf(sig, a, slots(pos + 1), got, err)
      case ('mul'); call rm_mul(sig, a, slots(pos + 1:), got, err)
      case ('div_right'); call rm_div_right(sig, a, slots(pos + 1:), got, err)
      case ('div_left'); call rm_div_left(sig, a, slots(pos + 1:), got, err)
      case ('commutator'); call rm_commutator(sig, a, slots(pos + 1:), got, err)
      case default
        b = counted(slots, pos)
        c = slots(pos + 1:)
        select case (name)
        case ('associator'); call rm_associator(sig, a, b, c, got, err)
        case ('moufang_left'); call rm_moufang_left(sig, a, b, c, got, err)
        case ('moufang_right'); call rm_moufang_right(sig, a, b, c, got, err)
        case ('moufang_middle'); call rm_moufang_middle(sig, a, b, c, got, err)
        case default; error stop 'replay: unknown function'
        end select
      end select
    end select
  end subroutine
end program
