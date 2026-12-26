program test_large
  use, intrinsic :: iso_c_binding
  use ricemath_algebras
  use ricemath_algebras_large
  implicit none

  character(len=512) :: fixtures, path
  character(len=16384) :: line
  integer :: u, ios, rows, lv, n, wlen, i
  integer(c_int64_t) :: cnt, want_i64
  integer, allocatable :: g(:)
  real(c_double), allocatable :: a(:), b(:), out(:), want(:)
  real(c_float), allocatable :: a32(:), b32(:), out32(:)
  real(c_double) :: nrm
  real(c_float) :: nrm32
  type(rm_error) :: err
  character(len=64) :: fn
  character(len=16384) :: f1, f2, f3, f4, f5, f6

  call get_environment_variable('RICEMATH_ALGEBRAS_FIXTURES', fixtures)
  if (len_trim(fixtures) == 0) fixtures = '../tests/fixtures'
  path = trim(fixtures) // '/large.tsv'
  open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open large.tsv'

  rows = 0
  do
    read (u, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0) cycle
    if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
    call split7(line, fn, f1, f2, f3, f4, f5, f6)
    read (f1, *) lv
    n = ishft(1, lv)
    if (trim(fn) == 'large_work_len') then
      call rm_large_work_len(n, wlen, err)
      read (f6, *) want_i64
      if (err%code /= RM_OK .or. wlen /= int(want_i64)) error stop 'large_work_len'
    else
      allocate (g(lv))
      read (f3, *) g
      if (trim(fn) == 'large_fast_multiplication_count') then
        call rm_large_fast_multiplication_count(g, cnt, err)
        read (f6, *) want_i64
        if (err%code /= RM_OK .or. cnt /= want_i64) error stop 'large_fast_count'
      else if (trim(fn) == 'large_multiplication_count') then
        call rm_large_multiplication_count(g, cnt, err)
        read (f6, *) want_i64
        if (err%code /= RM_OK .or. cnt /= want_i64) error stop 'large_count'
      else if (trim(fn) == 'norm_large') then
        allocate (a(n), a32(n), want(1))
        read (f4, *) a
        a32 = real(a, c_float)
        read (f6, *) want(1)
        call rm_norm_large(g, a, nrm, err)
        if (err%code /= RM_OK .or. abs(nrm - want(1)) > 1.0d-9) error stop 'norm_large'
        call rm_norm_large_f32(g, a32, nrm32, err)
        if (err%code /= RM_OK .or. abs(dble(nrm32) - want(1)) > 1.0d-3) error stop 'norm_large_f32'
        deallocate (a, a32, want)
      else if (trim(fn) == 'conj_large') then
        allocate (a(n), a32(n), out(n), out32(n), want(n))
        read (f4, *) a
        a32 = real(a, c_float)
        read (f6, *) want
        call rm_conj_large(g, a, out, err)
        if (err%code /= RM_OK .or. any(abs(out - want) > 1.0d-9)) error stop 'conj_large'
        call rm_conj_large_f32(g, a32, out32, err)
        if (err%code /= RM_OK .or. any(abs(dble(out32) - want) > 1.0d-3)) error stop 'conj_large_f32'
        deallocate (a, a32, out, out32, want)
      else
        allocate (a(n), b(n), a32(n), b32(n), out(n), out32(n), want(n))
        read (f4, *) a
        read (f5, *) b
        a32 = real(a, c_float)
        b32 = real(b, c_float)
        read (f6, *) want
        if (trim(fn) == 'mul_large') then
          call rm_mul_large(g, a, b, out, err)
          if (err%code /= RM_OK .or. any(abs(out - want) > 1.0d-9)) error stop 'mul_large'
          call rm_mul_large_f32(g, a32, b32, out32, err)
          if (err%code /= RM_OK .or. any(abs(dble(out32) - want) > 1.0d-3)) error stop 'mul_large_f32'
        else if (trim(fn) == 'mul_large_fast') then
          call rm_mul_large_fast(g, a, b, out, err)
          if (err%code /= RM_OK .or. any(abs(out - want) > 1.0d-9)) error stop 'mul_large_fast'
          call rm_mul_large_fast_f32(g, a32, b32, out32, err)
          if (err%code /= RM_OK .or. any(abs(dble(out32) - want) > 1.0d-3)) error stop 'mul_large_fast_f32'
        else
          call rm_mul_large_direct(g, a, b, out, err)
          if (err%code /= RM_OK .or. any(abs(out - want) > 1.0d-9)) error stop 'mul_large_direct'
          call rm_mul_large_direct_f32(g, a32, b32, out32, err)
          if (err%code /= RM_OK .or. any(abs(dble(out32) - want) > 1.0d-3)) error stop 'mul_large_direct_f32'
        end if
        deallocate (a, b, a32, b32, out, out32, want)
      end if
      deallocate (g)
    end if
    rows = rows + 1
  end do
  close (u)
  if (rows /= 162) error stop 'expected 162 rows'

  ! Invalid input check
  allocate (g(1), a(2), b(2), out(2))
  g = [0]
  a = [1.0_c_double, 2.0_c_double]
  b = [3.0_c_double, 4.0_c_double]
  call rm_mul_large(g, a, b, out, err)
  if (err%kind /= RM_INVALID_INPUT) error stop 'expected invalid input'
  i = rows
  print '(A,I0,A)', 'large: ok (', i, ' rows)'

contains

  subroutine split7(s, c0, c1, c2, c3, c4, c5, c6)
    character(len=*), intent(in) :: s
    character(len=*), intent(out) :: c0, c1, c2, c3, c4, c5, c6
    integer :: p(6), k, pos, idx
    pos = 1
    do k = 1, 6
      idx = index(s(pos:), achar(9))
      if (idx == 0) error stop 'bad tsv row'
      p(k) = pos + idx - 1
      pos = p(k) + 1
    end do
    c0 = s(1:p(1) - 1)
    c1 = s(p(1) + 1:p(2) - 1)
    c2 = s(p(2) + 1:p(3) - 1)
    c3 = s(p(3) + 1:p(4) - 1)
    c4 = s(p(4) + 1:p(5) - 1)
    c5 = s(p(5) + 1:p(6) - 1)
    c6 = s(p(6) + 1:)
  end subroutine

end program
