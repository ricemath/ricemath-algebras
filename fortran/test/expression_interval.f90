!> Given generated exact rows and tests/data interval bounds, when the expression and interval
!> wrappers run, then they enclose the exact results and preserve outputs on rejected input.
program expression_interval
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_algebras
  use ricemath_algebras_hyper
  implicit none
  type(rm_error) :: err
  integer :: n, length, written, stack, seen, u, ios, rows, i, j, dim, lev, sep
  integer(c_int64_t) :: count
  integer(c_int32_t) :: word(15), left(15), saved(15), balanced(15)
  logical :: more
  character(len=1024) :: dir, data_dir
  character(len=16384) :: line, f(7), args(3), text
  integer :: sig(6), nf, na
  real(c_double) :: a(2, 64), b(2, 64), c(2, 64), out(2, 64), inputs(2, 192), want(64)
  real(c_double) :: lo, hi, bad(3, 2), empty(2, 0), sentinel(2, 64)

  ! Given n factors, the walk visits distinct trees once and terminates at the left tree.
  do n = 1, 8
    length = -1
    call rm_bracketing_length(n, length, err)
    call check(err%code == RM_OK .and. length == 2 * n - 1, 'bracketing_length')
    word = 77
    written = -1
    call rm_right_bracketing(n, word(:length), written, err)
    call check(err%code == RM_OK .and. written == length, 'right_bracketing')
    call rm_left_bracketing(n, left(:length), written, err)
    call check(err%code == RM_OK .and. written == length, 'left_bracketing')
    call rm_balanced_bracketing(n, balanced(:length), written, err)
    call check(err%code == RM_OK .and. written == length, 'balanced_bracketing')
    call check(word(1) == 0 .and. left(1) == 0, 'first input is zero')
    do i = 2, n
      call check(word(i) == i - 1, 'right tree input order')
      call check(left(2 * i - 2) == i - 1 .and. left(2 * i - 1) == -1, 'left tree shape')
    end do
    if (n > 1) call check(all(word(n + 1:length) == -1), 'right tree shape')
    if (n == 4) then
      call check(all(balanced(:length) == [0, 1, -1, 2, 3, -1, -1]), 'balanced four factors')
    end if
    call rm_check_expression(balanced(:length), n, stack, err)
    call check(err%code == RM_OK .and. stack >= 1 .and. stack <= n, 'balanced expression')
    seen = 0
    do
      call rm_check_expression(word(:length), n, stack, err)
      call check(err%code == RM_OK .and. stack >= 1 .and. stack <= n, 'check_expression')
      seen = seen + 1
      call check(seen <= 429, 'walk must terminate')
      saved = word
      more = .false.
      call rm_next_bracketing(word(:length), more, err)
      call check(err%code == RM_OK, 'next_bracketing')
      if (.not. more) exit
      call check(any(word(:length) /= saved(:length)), 'next tree changes')
    end do
    call check(all(word(:length) == saved(:length)), 'last tree unchanged')
    call check(all(word(:length) == left(:length)), 'walk ends at left tree')
    count = -1
    call rm_bracketing_count(n, count, err)
    call check(err%code == RM_OK .and. count == int(seen, c_int64_t), 'bracketing_count')
  end do

  call get_environment_variable('RICEMATH_ALGEBRAS_FIXTURES', dir)
  if (len_trim(dir) == 0) dir = '../tests/fixtures'
  open (newunit=u, file=trim(dir)//'/exact.tsv', status='old', action='read')
  rows = 0
  do
    read (u, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
    call split(trim(line), achar(9), f, nf)
    if (nf /= 7 .or. f(5) /= '-') cycle
    if (f(1) /= 'conj' .and. f(1) /= 'mul' .and. f(1) /= 'associator') cycle
    sep = index(f(3), ':')
    read (f(3)(:sep - 1), *) lev
    dim = 2**lev
    if (lev > 0) read (f(3)(sep + 1:), *) sig(:lev)
    call split(trim(f(4)), '|', args, na)
    a = 0
    b = 0
    c = 0
    call vector(args(1), a(1, :dim))
    if (na > 1) call vector(args(2), b(1, :dim))
    if (na > 2) call vector(args(3), c(1, :dim))
    call vector(f(6), want(:dim))
    ! Small integer inputs and outputs are exactly represented as binary64.
    if (maxval(abs(a)) > 2.0_c_double**40 .or. maxval(abs(b)) > 2.0_c_double**40 &
      .or. maxval(abs(c)) > 2.0_c_double**40 .or. maxval(abs(want(:dim))) > 2.0_c_double**40) cycle
    a(2, :) = a(1, :)
    b(2, :) = b(1, :)
    c(2, :) = c(1, :)
    out = -777
    select case (trim(f(1)))
    case ('conj')
      call rm_conj_interval(sig(:lev), a(:, :dim), out(:, :dim), err)
      call enclosed('conj replay')
    case ('associator')
      call rm_associator_interval(sig(:lev), a(:, :dim), b(:, :dim), c(:, :dim), out(:, :dim), err)
      call enclosed('associator replay')
      inputs(:, :dim) = a(:, :dim)
      inputs(:, dim + 1:2 * dim) = b(:, :dim)
      inputs(:, 2 * dim + 1:3 * dim) = c(:, :dim)
      call rm_product_all_orders_interval(sig(:lev), inputs(:, :3 * dim), 3, out(:, :dim), err)
      call check(err%code == RM_OK, 'three-factor all orders')
      call rm_right_bracketing(3, word(:5), written, err)
      call check(err%code == RM_OK, 'three-factor right tree')
      call rm_evaluate_interval(sig(:lev), word(:5), inputs(:, :3 * dim), 3, b(:, :dim), err)
      call check(err%code == RM_OK .and. all(out(1, :dim) <= b(1, :dim)) &
        .and. all(b(2, :dim) <= out(2, :dim)), 'all orders encloses right product')
      call rm_left_bracketing(3, word(:5), written, err)
      call check(err%code == RM_OK, 'three-factor left tree')
      call rm_evaluate_interval(sig(:lev), word(:5), inputs(:, :3 * dim), 3, c(:, :dim), err)
      call check(err%code == RM_OK .and. all(out(1, :dim) <= c(1, :dim)) &
        .and. all(c(2, :dim) <= out(2, :dim)), 'all orders encloses left product')
    case ('mul')
      inputs(:, :dim) = a(:, :dim)
      inputs(:, dim + 1:2 * dim) = b(:, :dim)
      call rm_left_bracketing(2, word(:3), written, err)
      call check(err%code == RM_OK, 'replay left')
      call rm_evaluate_interval(sig(:lev), word(:3), inputs(:, :2 * dim), 2, out(:, :dim), err)
      call enclosed('evaluate replay')
      call rm_right_bracketing(2, word(:3), written, err)
      call check(err%code == RM_OK, 'replay right')
      call rm_evaluate_interval(sig(:lev), word(:3), inputs(:, :2 * dim), 2, out(:, :dim), err)
      call enclosed('evaluate right replay')
      call rm_balanced_bracketing(2, word(:3), written, err)
      call check(err%code == RM_OK, 'replay balanced')
      call rm_evaluate_interval(sig(:lev), word(:3), inputs(:, :2 * dim), 2, out(:, :dim), err)
      call enclosed('evaluate balanced replay')
      call rm_product_all_orders_interval(sig(:lev), inputs(:, :2 * dim), 2, out(:, :dim), err)
      call enclosed('all orders replay')
    end select
    rows = rows + 1
  end do
  close (u)
  call check(rows > 100, 'exact replay rows are present')

  ! Replay the nonzero-width bounds in tests/data/plain_api.tsv without copying their values.
  data_dir = trim(dir)//'/../data'
  lo = -1
  hi = -1
  open (newunit=u, file=trim(data_dir)//'/plain_api.tsv', status='old', action='read')
  do
    read (u, '(a)', iostat=ios) line
    if (ios /= 0) exit
    sep = index(line, achar(9))
    if (line(:3) == 'lo ') read (line(sep + 1:), *) lo
    if (line(:3) == 'hi ') read (line(sep + 1:), *) hi
  end do
  close (u)
  call check(lo > 0 .and. hi > lo, 'data replay bounds')
  a(:, 1) = [lo, hi]
  a(:, 2) = [lo, hi]
  call rm_conj_interval([-1], a(:, :2), out(:, :2), err)
  call check(err%code == RM_OK .and. all(out(:, 1) == a(:, 1)) &
    .and. all(out(:, 2) == [-hi, -lo]), 'wide conjugate replay')
  inputs(:, 1:2) = a(:, 1:2)
  call rm_evaluate_interval([-1], [0_c_int32_t, -5_c_int32_t], inputs(:, :2), 1, b(:, :2), err)
  call check(err%code == RM_OK .and. all(b(:, :2) == out(:, :2)), 'conjugate step replay')
  do j = 1, 2
    inputs(:, 2 * j - 1:2 * j) = a(:, :2)
  end do
  call rm_product_all_orders_interval([-1], inputs(:, :4), 2, out(:, :2), err)
  call check(err%code == RM_OK, 'wide all orders')
  call rm_evaluate_interval([-1], [0_c_int32_t, 1_c_int32_t, -1_c_int32_t], inputs(:, :4), 2, b(:, :2), err)
  call check(err%code == RM_OK .and. all(b(:, :2) == out(:, :2)), 'wide product replay')

  ! Each rejected call leaves its output untouched, including scalar counts and flags.
  length = 71
  call rm_bracketing_length(0, length, err)
  call check(err%kind == RM_INVALID_INPUT .and. length == 71, 'zero length')
  call rm_bracketing_length(-1, length, err)
  call check(err%kind == RM_INVALID_INPUT .and. length == 71, 'negative length')
  call rm_bracketing_length(huge(n), length, err)
  call check(err%kind == RM_NO_VALUE .and. length == 71, 'length conversion overflow')
  count = 71
  call rm_bracketing_count(0, count, err)
  call check(err%kind == RM_NO_VALUE .and. count == 71, 'zero count')
  call rm_bracketing_count(1000, count, err)
  call check(err%kind == RM_NO_VALUE .and. count == 71, 'count overflow')
  call rm_bracketing_count(37, count, err)
  call check(err%code == RM_OK .and. count < 0, 'unsigned count bit pattern')
  word = 71
  written = 71
  call rm_left_bracketing(3, word(:2), written, err)
  call check(err%kind == RM_INVALID_INPUT .and. written == 71 .and. all(word == 71), 'short left')
  call rm_right_bracketing(0, word, written, err)
  call check(err%kind == RM_INVALID_INPUT .and. written == 71 .and. all(word == 71), 'zero right')
  call rm_balanced_bracketing(-1, word, written, err)
  call check(err%kind == RM_INVALID_INPUT .and. written == 71 .and. all(word == 71), 'negative balanced')
  stack = 71
  call rm_check_expression([-1_c_int32_t], 1, stack, err)
  call check(err%kind == RM_INVALID_INPUT .and. stack == 71 .and. err%field == 'steps', 'bad expression')
  call rm_check_expression([0_c_int32_t], -1, stack, err)
  call check(err%kind == RM_INVALID_INPUT .and. stack == 71, 'negative input count')
  more = .true.
  word(1) = -1
  saved = word
  call rm_next_bracketing(word(:1), more, err)
  call check(err%kind == RM_INVALID_INPUT .and. more .and. all(word == saved), 'bad next tree')
  out = -777
  sentinel = out
  bad = 0
  call rm_conj_interval([-1], bad, out(:, :2), err)
  call unchanged('conj shape')
  call rm_associator_interval([-1], a(:, :2), bad, c(:, :2), out(:, :2), err)
  call unchanged('associator shape')
  call rm_evaluate_interval([-1], [0_c_int32_t], bad, 1, out(:, :2), err)
  call unchanged('evaluate shape')
  call rm_product_all_orders_interval([-1], bad, 1, out(:, :2), err)
  call unchanged('orders shape')
  call rm_conj_interval([-1], a(:, :2), bad, err)
  call check(err%kind == RM_INVALID_INPUT .and. all(bad == 0), 'conj output shape')
  call rm_associator_interval([-1], a(:, :2), b(:, :2), bad, out(:, :2), err)
  call unchanged('associator third shape')
  call rm_evaluate_interval([-1], [0_c_int32_t], a(:, :2), 2, out(:, :2), err)
  call unchanged('evaluate count mismatch')
  call rm_product_all_orders_interval([-1], a(:, :2), 2, out(:, :2), err)
  call unchanged('orders count mismatch')
  call rm_evaluate_interval([-1], word(:0), a(:, :2), 1, out(:, :2), err)
  call unchanged('empty expression')
  call rm_evaluate_interval([-1], [-1_c_int32_t], a(:, :2), 1, out(:, :2), err)
  call unchanged('evaluate invalid steps')
  call rm_evaluate_interval([-1], [0_c_int32_t], a(:, :2), -1, out(:, :2), err)
  call unchanged('evaluate negative count')
  call rm_product_all_orders_interval([-1], empty, 0, out(:, :2), err)
  call unchanged('orders zero factors')
  call rm_conj_interval([256], a(:, :2), out(:, :2), err)
  call unchanged('invalid signature')
  call rm_conj_interval([-1], a(:, :1), out(:, :2), err)
  call unchanged('short input')
  a(:, 1) = [hi, lo]
  call rm_conj_interval([-1], a(:, :2), out(:, :2), err)
  call unchanged('reversed bounds')
  a(1, 1) = ieee_value(lo, ieee_quiet_nan)
  call rm_conj_interval([-1], a(:, :2), out(:, :2), err)
  call unchanged('nonfinite bounds')
  a = 0
  call rm_evaluate_interval([-1], [0_c_int32_t, -6_c_int32_t], a(:, :2), 1, out(:, :2), err)
  call check(err%kind == RM_NO_VALUE .and. all(out == sentinel), 'zero inverse')
  print '(a, i0, a)', 'expression_interval: ok (', rows, ' exact rows and data replay)'
contains
  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    print '(2a)', 'expression_interval: failed: ', what
    stop 1
  end subroutine

  subroutine enclosed(what)
    character(len=*), intent(in) :: what
    call check(err%code == RM_OK, what)
    call check(all(out(1, :dim) <= want(:dim)) .and. all(want(:dim) <= out(2, :dim)), what)
  end subroutine

  subroutine unchanged(what)
    character(len=*), intent(in) :: what
    call check(err%kind == RM_INVALID_INPUT .and. all(out == sentinel), what)
  end subroutine

  subroutine split(s, delim, fields, total)
    character(len=*), intent(in) :: s, delim
    character(len=*), intent(out) :: fields(:)
    integer, intent(out) :: total
    integer :: start, at
    fields = ''
    start = 1
    total = 0
    do
      at = index(s(start:), delim)
      total = total + 1
      if (at == 0) then
        fields(total) = s(start:)
        exit
      end if
      fields(total) = s(start:start + at - 2)
      start = start + at
    end do
  end subroutine

  subroutine vector(s, values)
    character(len=*), intent(in) :: s
    real(c_double), intent(out) :: values(:)
    integer :: k
    text = s
    do k = 1, len_trim(text)
      if (text(k:k) == ';') text(k:k) = ','
    end do
    read (text, *) values
  end subroutine
end program
