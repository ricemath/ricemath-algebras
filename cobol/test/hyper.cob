      *> Given big fractions, intervals, fast products, octonion tables and rotations with
      *> uncertainty, when they are called from COBOL over the C library, then the results are
      *> the known values and the errors are reported. Exact fractions of 128 bits are not called
      *> directly (COBOL cannot align a 128-bit integer): use the big fractions, which are text.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HYPER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  SIG                  USAGE BINARY-CHAR SIGNED OCCURS 2.
       01  ZERO-LEN             USAGE BINARY-DOUBLE UNSIGNED VALUE 0.
       01  SIG-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
       01  ONE-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
       01  FOUR-LEN             USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
       01  A                    USAGE COMP-2 OCCURS 4.
       01  B                    USAGE COMP-2 OCCURS 4.
       01  OUT                  USAGE COMP-2 OCCURS 4.
       01  IV-A                 USAGE COMP-2 OCCURS 2.
       01  IV-B                 USAGE COMP-2 OCCURS 2.
       01  IV-OUT               USAGE COMP-2 OCCURS 2.
       01  Q                    USAGE COMP-2 OCCURS 4.
       01  V                    USAGE COMP-2 OCCURS 3.
       01  VOUT                 USAGE COMP-2 OCCURS 3.
       01  C0                   USAGE COMP-2 OCCURS 9.
       01  C1                   USAGE COMP-2 OCCURS 9.
       01  C2                   USAGE COMP-2 OCCURS 9.
       01  AXIS                 USAGE COMP-2 OCCURS 3.
       01  ANGLE                USAGE COMP-2.
       01  SIGN-OUT             USAGE BINARY-CHAR SIGNED.
       01  INDEX-OUT            USAGE BINARY-DOUBLE UNSIGNED.
       01  TABLE-NO             USAGE BINARY-LONG VALUE 0.
       01  I-IDX                USAGE BINARY-DOUBLE UNSIGNED.
       01  J-IDX                USAGE BINARY-DOUBLE UNSIGNED.
       01  X-TXT                PIC X(16).
       01  Y-TXT                PIC X(16).
       01  R-TXT                PIC X(64).
       01  CAP                  USAGE BINARY-DOUBLE UNSIGNED VALUE 64.
       01  NEEDED               USAGE BINARY-DOUBLE UNSIGNED.
       01  RC                   USAGE BINARY-LONG.
       01  KIND                 USAGE BINARY-LONG.
       01  K                    USAGE BINARY-LONG.
       01  FAILED               USAGE BINARY-LONG VALUE 0.
       PROCEDURE DIVISION.
           MOVE -1 TO SIG(1) SIG(2)

      *> The fast quaternion product: i * j = k.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               MOVE 0 TO A(K) B(K) OUT(K)
           END-PERFORM
           MOVE 1 TO A(2)
           MOVE 1 TO B(3)
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_algebras_quaternion_mul" USING
               BY REFERENCE A(1) BY VALUE FOUR-LEN
               BY REFERENCE B(1) BY VALUE FOUR-LEN
               BY REFERENCE OUT(1) BY VALUE FOUR-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR OUT(4) NOT = 1 OR OUT(1) NOT = 0
               DISPLAY "hyper: failed: quaternion product"
               MOVE 1 TO FAILED
           END-IF
      *> A short input is refused.
           CALL "rm_algebras_quaternion_mul" USING
               BY REFERENCE A(1) BY VALUE ONE-LEN
               BY REFERENCE B(1) BY VALUE FOUR-LEN
               BY REFERENCE OUT(1) BY VALUE FOUR-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-INVALID-INPUT
               DISPLAY "hyper: failed: short quaternion"
               MOVE 1 TO FAILED
           END-IF

      *> The octonion table: e1 e1 = -1 and e0 e5 = e5 in both tables.
           PERFORM VARYING TABLE-NO FROM 0 BY 1 UNTIL TABLE-NO > 1
               MOVE 1 TO I-IDX
               MOVE 1 TO J-IDX
               CALL "rm_algebras_octonion_table_product" USING
                   BY VALUE TABLE-NO BY VALUE I-IDX BY VALUE J-IDX
                   BY REFERENCE SIGN-OUT BY REFERENCE INDEX-OUT
                   BY REFERENCE RM-DETAIL RETURNING RC
               IF RC NOT = RM-OK OR SIGN-OUT NOT = -1 OR INDEX-OUT NOT = 0
                   DISPLAY "hyper: failed: octonion table e1 e1"
                   MOVE 1 TO FAILED
               END-IF
           END-PERFORM
           MOVE 8 TO I-IDX
           MOVE 0 TO J-IDX
           CALL "rm_algebras_octonion_table_product" USING
               BY VALUE TABLE-NO BY VALUE I-IDX BY VALUE J-IDX
               BY REFERENCE SIGN-OUT BY REFERENCE INDEX-OUT
               BY REFERENCE RM-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-INVALID-INPUT
               DISPLAY "hyper: failed: octonion table index"
               MOVE 1 TO FAILED
           END-IF

      *> The interval product of [1, 2] and [-3, 4] holds every product.
           MOVE 1 TO IV-A(1)
           MOVE 2 TO IV-A(2)
           MOVE -3 TO IV-B(1)
           MOVE 4 TO IV-B(2)
           CALL "rm_algebras_interval_mul" USING
               BY REFERENCE SIG(1) BY VALUE ZERO-LEN
               BY REFERENCE IV-A(1) BY VALUE ONE-LEN
               BY REFERENCE IV-B(1) BY VALUE ONE-LEN
               BY REFERENCE IV-OUT(1) BY VALUE ONE-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR IV-OUT(1) > -6 OR IV-OUT(2) < 8
               DISPLAY "hyper: failed: interval product"
               MOVE 1 TO FAILED
           END-IF
      *> The inverse of an interval that holds 0 has no value.
           MOVE -1 TO IV-A(1)
           MOVE 1 TO IV-A(2)
           CALL "rm_algebras_interval_inverse" USING
               BY REFERENCE SIG(1) BY VALUE ZERO-LEN
               BY REFERENCE IV-A(1) BY VALUE ONE-LEN
               BY REFERENCE IV-OUT(1) BY VALUE ONE-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-NO-VALUE
               DISPLAY "hyper: failed: interval inverse of zero"
               MOVE 1 TO FAILED
           END-IF

      *> Big fractions are text that ends with a 0 byte.
           MOVE SPACES TO X-TXT Y-TXT
           STRING "6/4" X"00" DELIMITED BY SIZE INTO X-TXT
           MOVE SPACES TO R-TXT
           CALL "rm_algebras_big_ratio_normalize" USING
               BY REFERENCE X-TXT BY REFERENCE R-TXT BY VALUE CAP
               BY REFERENCE NEEDED BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR R-TXT(1:3) NOT = "3/2" OR R-TXT(4:1) NOT = X"00"
               DISPLAY "hyper: failed: big normalize"
               MOVE 1 TO FAILED
           END-IF
           STRING "1" X"00" DELIMITED BY SIZE INTO X-TXT
           STRING "0" X"00" DELIMITED BY SIZE INTO Y-TXT
           CALL "rm_algebras_big_ratio_quotient" USING
               BY REFERENCE X-TXT BY REFERENCE Y-TXT BY REFERENCE R-TXT
               BY VALUE CAP BY REFERENCE NEEDED BY REFERENCE RM-DETAIL
               RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-NO-VALUE
               DISPLAY "hyper: failed: big quotient by zero"
               MOVE 1 TO FAILED
           END-IF

      *> A turn of a quarter about z takes x to y; with a zero covariance the result keeps 0.
           MOVE 0 TO AXIS(1) AXIS(2)
           MOVE 1 TO AXIS(3)
           COMPUTE ANGLE = FUNCTION PI / 2
           CALL "rm_algebras_from_axis_angle" USING
               BY REFERENCE AXIS(1) BY VALUE ANGLE BY REFERENCE Q(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "hyper: failed: axis angle"
               MOVE 1 TO FAILED
           END-IF
           MOVE 1 TO V(1)
           MOVE 0 TO V(2) V(3)
           CALL "rm_algebras_rotate" USING
               BY REFERENCE Q(1) BY REFERENCE V(1) BY REFERENCE VOUT(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR FUNCTION ABS(VOUT(2) - 1) > 0.000000000001
               OR FUNCTION ABS(VOUT(1)) > 0.000000000001
               DISPLAY "hyper: failed: rotate"
               MOVE 1 TO FAILED
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 9
               MOVE 0 TO C0(K) C1(K) C2(K)
           END-PERFORM
           CALL "rm_algebras_rotate_u" USING
               BY REFERENCE Q(1) BY REFERENCE C0(1) BY REFERENCE V(1)
               BY REFERENCE C2(1) BY REFERENCE VOUT(1) BY REFERENCE C1(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "hyper: failed: rotate_u"
               MOVE 1 TO FAILED
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 9
               IF FUNCTION ABS(C1(K)) > 0.000000000000001
                   DISPLAY "hyper: failed: rotate_u covariance"
                   MOVE 1 TO FAILED
               END-IF
           END-PERFORM
           IF FAILED = 1
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "hyper: ok"
           END-IF
           STOP RUN.
