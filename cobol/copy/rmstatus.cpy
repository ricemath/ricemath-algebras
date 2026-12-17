      *> Status codes of ricemath-algebras (header ricemath_algebras.h).
      *> A call returns 0, or kind + 256 * (position + 1). Kind = code mod 256.
       78  RM-OK                        VALUE 0.
       78  RM-INVALID-INPUT             VALUE 1.
       78  RM-NO-VALUE                  VALUE 2.
       78  RM-NULL-POINTER              VALUE 3.
       78  RM-PANIC                     VALUE 4.
       78  RM-UNKNOWN-ERROR             VALUE 5.
      *> Bits of RM-DETAIL-SET.
       78  RM-DETAIL-EXPECTED           VALUE 1.
       78  RM-DETAIL-FOUND              VALUE 2.
       78  RM-DETAIL-INDEX              VALUE 4.
       78  RM-DETAIL-EXPECTED-VALUE     VALUE 8.
       78  RM-DETAIL-FOUND-VALUE        VALUE 16.
