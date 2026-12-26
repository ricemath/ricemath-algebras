!> Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts
!> (dimension 2 to 4096) over the C library (capi/). Both double (c_double) and single
!> (c_float) precisions are provided.
module ricemath_algebras_large
  use, intrinsic :: iso_c_binding
  use ricemath_algebras
  implicit none
  private
  public :: rm_large_work_len, rm_mul_large, rm_mul_large_f32
  public :: rm_mul_large_fast, rm_mul_large_fast_f32
  public :: rm_mul_large_direct, rm_mul_large_direct_f32
  public :: rm_conj_large, rm_conj_large_f32
  public :: rm_norm_large, rm_norm_large_f32
  public :: rm_large_fast_multiplication_count, rm_large_multiplication_count

  interface
    integer(c_int32_t) function c_large_work_len(n, out, detail) bind(c, name='rm_algebras_large_work_len')
      import
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mul_large(g, ng, a, na, b, nb, out, no, w, nw, detail) &
      bind(c, name='rm_algebras_mul_large')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, nb, no, nw
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), intent(inout) :: out(*), w(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mul_large_f32(g, ng, a, na, b, nb, out, no, w, nw, detail) &
      bind(c, name='rm_algebras_mul_large_f32')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, nb, no, nw
      real(c_float), intent(in) :: a(*), b(*)
      real(c_float), intent(inout) :: out(*), w(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mul_large_fast(g, ng, a, na, b, nb, out, no, w, nw, detail) &
      bind(c, name='rm_algebras_mul_large_fast')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, nb, no, nw
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), intent(inout) :: out(*), w(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mul_large_fast_f32(g, ng, a, na, b, nb, out, no, w, nw, detail) &
      bind(c, name='rm_algebras_mul_large_fast_f32')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, nb, no, nw
      real(c_float), intent(in) :: a(*), b(*)
      real(c_float), intent(inout) :: out(*), w(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mul_large_direct(g, ng, a, na, b, nb, out, no, detail) &
      bind(c, name='rm_algebras_mul_large_direct')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, nb, no
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_mul_large_direct_f32(g, ng, a, na, b, nb, out, no, detail) &
      bind(c, name='rm_algebras_mul_large_direct_f32')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, nb, no
      real(c_float), intent(in) :: a(*), b(*)
      real(c_float), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_conj_large(g, ng, a, na, out, no, detail) &
      bind(c, name='rm_algebras_conj_large')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, no
      real(c_double), intent(in) :: a(*)
      real(c_double), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_conj_large_f32(g, ng, a, na, out, no, detail) &
      bind(c, name='rm_algebras_conj_large_f32')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na, no
      real(c_float), intent(in) :: a(*)
      real(c_float), intent(inout) :: out(*)
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_norm_large(g, ng, a, na, out, detail) &
      bind(c, name='rm_algebras_norm_large')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na
      real(c_double), intent(in) :: a(*)
      real(c_double), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_norm_large_f32(g, ng, a, na, out, detail) &
      bind(c, name='rm_algebras_norm_large_f32')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng, na
      real(c_float), intent(in) :: a(*)
      real(c_float), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_large_fast_count(g, ng, out, detail) &
      bind(c, name='rm_algebras_large_fast_multiplication_count')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng
      integer(c_int64_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_large_count(g, ng, out, detail) &
      bind(c, name='rm_algebras_large_multiplication_count')
      import
      integer(c_int8_t), intent(in) :: g(*)
      integer(c_size_t), value :: ng
      integer(c_int64_t), intent(inout) :: out
      type(c_detail), intent(inout) :: detail
    end function
  end interface

contains

  subroutine to_gammas(sig, g)
    integer, intent(in) :: sig(:)
    integer(c_int8_t), allocatable, intent(out) :: g(:)
    integer :: i, n
    n = size(sig)
    allocate (g(max(1, n)))
    g(1) = 0_c_int8_t
    do i = 1, n
      g(i) = int(sig(i), c_int8_t)
    end do
  end subroutine

  subroutine rm_large_work_len(n, out, err)
    integer, intent(in) :: n
    integer, intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_size_t) :: res
    res = 0_c_size_t
    if (n < 0) then
      out = 0
      err%code = RM_OK
      err%kind = RM_OK
      err%position = 0
      err%field = ''
      err%reason = ''
      return
    end if
    call finish(c_large_work_len(int(n, c_size_t), res, detail), detail, err)
    out = int(res)
  end subroutine

  subroutine rm_mul_large(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:), b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    real(c_double), allocatable :: work(:)
    integer :: wlen
    call to_gammas(sig, g)
    call rm_large_work_len(size(out), wlen, err)
    allocate (work(max(1, wlen)))
    call finish(c_mul_large(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      b, size(b, kind=c_size_t), out, size(out, kind=c_size_t), work, &
      int(size(work), c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_mul_large_f32(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_float), intent(in) :: a(:), b(:)
    real(c_float), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    real(c_float), allocatable :: work(:)
    integer :: wlen
    call to_gammas(sig, g)
    call rm_large_work_len(size(out), wlen, err)
    allocate (work(max(1, wlen)))
    call finish(c_mul_large_f32(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      b, size(b, kind=c_size_t), out, size(out, kind=c_size_t), work, &
      int(size(work), c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_mul_large_fast(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:), b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    real(c_double), allocatable :: work(:)
    integer :: wlen
    call to_gammas(sig, g)
    call rm_large_work_len(size(out), wlen, err)
    allocate (work(max(1, wlen)))
    call finish(c_mul_large_fast(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      b, size(b, kind=c_size_t), out, size(out, kind=c_size_t), work, &
      int(size(work), c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_mul_large_fast_f32(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_float), intent(in) :: a(:), b(:)
    real(c_float), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    real(c_float), allocatable :: work(:)
    integer :: wlen
    call to_gammas(sig, g)
    call rm_large_work_len(size(out), wlen, err)
    allocate (work(max(1, wlen)))
    call finish(c_mul_large_fast_f32(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      b, size(b, kind=c_size_t), out, size(out, kind=c_size_t), work, &
      int(size(work), c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_mul_large_direct(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:), b(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    call to_gammas(sig, g)
    call finish(c_mul_large_direct(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      b, size(b, kind=c_size_t), out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_mul_large_direct_f32(sig, a, b, out, err)
    integer, intent(in) :: sig(:)
    real(c_float), intent(in) :: a(:), b(:)
    real(c_float), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    call to_gammas(sig, g)
    call finish(c_mul_large_direct_f32(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      b, size(b, kind=c_size_t), out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_conj_large(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    call to_gammas(sig, g)
    call finish(c_conj_large(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_conj_large_f32(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(inout) :: out(:)
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    call to_gammas(sig, g)
    call finish(c_conj_large_f32(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), &
      out, size(out, kind=c_size_t), detail), detail, err)
  end subroutine

  subroutine rm_norm_large(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    out = 0.0_c_double
    call to_gammas(sig, g)
    call finish(c_norm_large(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), out, detail), detail, err)
  end subroutine

  subroutine rm_norm_large_f32(sig, a, out, err)
    integer, intent(in) :: sig(:)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    out = 0.0_c_float
    call to_gammas(sig, g)
    call finish(c_norm_large_f32(g, size(sig, kind=c_size_t), a, size(a, kind=c_size_t), out, detail), detail, err)
  end subroutine

  subroutine rm_large_fast_multiplication_count(sig, out, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    out = 0_c_int64_t
    call to_gammas(sig, g)
    call finish(c_large_fast_count(g, size(sig, kind=c_size_t), out, detail), detail, err)
  end subroutine

  subroutine rm_large_multiplication_count(sig, out, err)
    integer, intent(in) :: sig(:)
    integer(c_int64_t), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(c_detail) :: detail
    integer(c_int8_t), allocatable :: g(:)
    out = 0_c_int64_t
    call to_gammas(sig, g)
    call finish(c_large_count(g, size(sig, kind=c_size_t), out, detail), detail, err)
  end subroutine

end module
