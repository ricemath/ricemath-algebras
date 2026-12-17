      *> Given each row of the recorded cases as the C library answers it, when the
      *> function is called from COBOL, then the status, the argument name and the bits of
      *> the result agree. The rows are the output of `fixture_results --c-api`, named by the
      *> environment variable RICEMATH_ALGEBRAS_RESULTS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ROWS ASSIGN TO DYNAMIC PATH-TXT
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  ROWS.
       01  LINE-TXT                     PIC X(100000).
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  PATH-TXT                     PIC X(4096).
       01  TAB-CH                       PIC X VALUE X"09".
       01  F-R                          PIC X(8).
       01  F-TYPE                       PIC X(32).
       01  F-NUM                        PIC X(8).
       01  F-NAME                       PIC X(64).
       01  F-CASE                       PIC X(64).
       01  SLOTS-TXT                    PIC X(8192).
       01  RES-TXT                      PIC X(75000).
       01  STAT-TXT                     PIC X(16).
       01  FLD-TXT                      PIC X(40).
       01  GOT-FLD                      PIC X(40).
       01  IN-AREA.
           05  IN-B                     PIC X(8) OCCURS 512.
       01  IN-D REDEFINES IN-AREA.
           05  IN-V                     USAGE COMP-2 OCCURS 512.
       01  IN-HEX.
           05  IN-H                     PIC X(16) OCCURS 512.
       01  WANT-AREA.
           05  WANT-B                   PIC X(8) OCCURS 4200.
       01  GOT-AREA.
           05  GOT-B                    PIC X(8) OCCURS 4200.
       01  GOT-D REDEFINES GOT-AREA.
           05  GOT-V                    USAGE COMP-2 OCCURS 4200.
       01  SEEN-TABLE.
           05  SEEN                     PIC X OCCURS 64 VALUE "N".
       01  SIG-TABLE.
           05  SIG                      USAGE BINARY-CHAR SIGNED
                                        OCCURS 7.
       01  PAIRS-TABLE.
           05  PAIR                     USAGE BINARY-CHAR SIGNED
                                        OCCURS 6000.
       01  HEX16                        PIC X(16).
       01  BYTES8                       PIC X(8).
       01  HI                           BINARY-LONG.
       01  LO                           BINARY-LONG.
       01  K                            BINARY-LONG.
       01  I                            BINARY-LONG.
       01  N                            BINARY-LONG.
       01  TXT-LEN                      BINARY-LONG.
       01  ROWS-N                       BINARY-LONG VALUE 0.
       01  BAD-N                        BINARY-LONG VALUE 0.
       01  EXPECTED-ROWS                BINARY-LONG VALUE -1.
       01  SLOT-N                       BINARY-LONG.
       01  WANT-N                       BINARY-LONG.
       01  GOT-N                        BINARY-LONG.
       01  POS                          BINARY-LONG.
       01  LEVELS                       BINARY-LONG.
       01  WH                           BINARY-LONG.
       01  WH-N                         BINARY-LONG.
       01  STATUS-WANT                  BINARY-LONG.
       01  RC                           BINARY-LONG.
       01  FUNC-NUM                     BINARY-LONG.
       01  EOF-FLAG                     PIC X VALUE "N".
       01  SIGLEN                       BINARY-DOUBLE UNSIGNED.
       01  A-OFF                        BINARY-LONG.
       01  B-OFF                        BINARY-LONG.
       01  C-OFF                        BINARY-LONG.
       01  A-LEN                        BINARY-DOUBLE UNSIGNED.
       01  B-LEN                        BINARY-DOUBLE UNSIGNED.
       01  C-LEN                        BINARY-DOUBLE UNSIGNED.
       01  OUT-LEN                      BINARY-DOUBLE UNSIGNED.
       01  I-ARG                        BINARY-DOUBLE UNSIGNED.
       01  J-ARG                        BINARY-DOUBLE UNSIGNED.
       01  TWO                          BINARY-DOUBLE UNSIGNED VALUE 2.
       01  SEVEN                        BINARY-DOUBLE UNSIGNED VALUE 7.
       01  SGN-V                        USAGE BINARY-CHAR SIGNED.
       01  IDX-V                        BINARY-DOUBLE UNSIGNED.
       01  TOTAL-V                      BINARY-DOUBLE UNSIGNED.
       01  CAP-V                        BINARY-DOUBLE UNSIGNED.
       01  FLAG-V                       BINARY-LONG.
       01  KIND-V                       USAGE BINARY-CHAR SIGNED.
       01  VALUE-V                      USAGE COMP-2.
       01  NAME-TXT                     PIC X(64).
       01  NAME-OK                      PIC X VALUE "Y".
       01  PAIRS-N                      BINARY-LONG.
       01  SHOWN                        PIC X(80).

       PROCEDURE DIVISION.
       MAIN.
           ACCEPT PATH-TXT FROM ENVIRONMENT "RICEMATH_ALGEBRAS_RESULTS"
           IF PATH-TXT = SPACES
               DISPLAY "replay: RICEMATH_ALGEBRAS_RESULTS is not set"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT ROWS
           PERFORM UNTIL EOF-FLAG = "Y"
               MOVE SPACES TO LINE-TXT
               READ ROWS
                   AT END MOVE "Y" TO EOF-FLAG
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE ROWS
           MOVE 0 TO N
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 55
               IF SEEN(I) = "N"
                   ADD 1 TO N
               END-IF
           END-PERFORM
           DISPLAY "replay: " ROWS-N " rows, " BAD-N " differ"
           IF BAD-N > 0 OR ROWS-N NOT = EXPECTED-ROWS OR N > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-ROW.
           IF LINE-TXT(100000:1) NOT = SPACE
               DISPLAY "replay: a row is too long"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           IF LINE-TXT(1:4) = "END "
               COMPUTE EXPECTED-ROWS = FUNCTION NUMVAL(LINE-TXT(5:20))
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO SLOTS-TXT RES-TXT STAT-TXT FLD-TXT
           UNSTRING LINE-TXT DELIMITED BY TAB-CH INTO
               F-R F-TYPE F-NUM F-NAME F-CASE SLOTS-TXT RES-TXT
               STAT-TXT FLD-TXT
           END-UNSTRING
           COMPUTE FUNC-NUM = FUNCTION NUMVAL(F-NUM)
           COMPUTE STATUS-WANT = FUNCTION NUMVAL(STAT-TXT)
           IF FLD-TXT = "-"
               MOVE SPACES TO FLD-TXT
           END-IF
           MOVE F-NAME TO NAME-TXT
      *> Decode the slots and the wanted result.
           PERFORM DECODE-SLOTS
           PERFORM DECODE-WANT
           MOVE LOW-VALUES TO RM-DETAIL
           MOVE 0 TO RC
           PERFORM RUN-FUNCTION
           MOVE SPACES TO GOT-FLD
           UNSTRING RM-DETAIL-FIELD DELIMITED BY LOW-VALUE
               INTO GOT-FLD
           END-UNSTRING
           ADD 1 TO ROWS-N
           MOVE "Y" TO SEEN(FUNC-NUM + 1)
           IF RC NOT = STATUS-WANT OR GOT-FLD NOT = FLD-TXT
               PERFORM REPORT-ROW
           ELSE
               IF STATUS-WANT = 0
                   IF GOT-N NOT = WANT-N
                       PERFORM REPORT-ROW
                   ELSE
                       PERFORM VARYING I FROM 1 BY 1 UNTIL I > GOT-N
                           IF GOT-B(I) NOT = WANT-B(I)
                               PERFORM REPORT-ROW
                               EXIT PERFORM
                           END-IF
                       END-PERFORM
                   END-IF
               END-IF
           END-IF.

       REPORT-ROW.
           ADD 1 TO BAD-N
           IF BAD-N <= 10
               DISPLAY "differs: " FUNCTION TRIM(F-NAME) " "
                   FUNCTION TRIM(F-CASE) " got " RC " want "
                   STATUS-WANT " " FUNCTION TRIM(GOT-FLD) "/"
                   FUNCTION TRIM(FLD-TXT)
           END-IF.

       DECODE-SLOTS.
           MOVE 0 TO SLOT-N
           IF SLOTS-TXT(1:1) NOT = "-"
               COMPUTE TXT-LEN = FUNCTION LENGTH(
                   FUNCTION TRIM(SLOTS-TXT TRAILING))
               COMPUTE SLOT-N = (TXT-LEN + 1) / 17
           END-IF
           IF SLOT-N > 500
               DISPLAY "replay: too many slots"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > SLOT-N
               MOVE SLOTS-TXT(17 * I - 16:16) TO HEX16 IN-H(I)
               PERFORM DECODE-HEX
               MOVE BYTES8 TO IN-B(I)
           END-PERFORM
      *> Cells after the last slot stay readable.
           PERFORM VARYING I FROM SLOT-N BY 1 UNTIL I > 511
               MOVE LOW-VALUES TO IN-B(I + 1)
               MOVE "0000000000000000" TO IN-H(I + 1)
           END-PERFORM.

       DECODE-WANT.
           MOVE 0 TO WANT-N
           IF RES-TXT(1:1) NOT = "-"
               COMPUTE TXT-LEN = FUNCTION LENGTH(
                   FUNCTION TRIM(RES-TXT TRAILING))
               COMPUTE WANT-N = (TXT-LEN + 1) / 17
           END-IF
           IF WANT-N > 4096
               DISPLAY "replay: too many results"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > WANT-N
               MOVE RES-TXT(17 * I - 16:16) TO HEX16
               PERFORM DECODE-HEX
               MOVE BYTES8 TO WANT-B(I)
           END-PERFORM.

      *> 16 hex digits, most significant first, become 8 bytes in memory
      *> order of a little-endian machine.
       DECODE-HEX.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 8
               COMPUTE HI = FUNCTION ORD(HEX16(2 * K - 1:1))
               COMPUTE LO = FUNCTION ORD(HEX16(2 * K:1))
               IF HI < 59
                   SUBTRACT 49 FROM HI
               ELSE
                   SUBTRACT 88 FROM HI
               END-IF
               IF LO < 59
                   SUBTRACT 49 FROM LO
               ELSE
                   SUBTRACT 88 FROM LO
               END-IF
               COMPUTE HI = HI * 16 + LO + 1
               MOVE FUNCTION CHAR(HI) TO BYTES8(9 - K:1)
           END-PERFORM.

      *> A whole number from 0 of slot I; any other value gives 64 (refused).
       WHOLE-OF.
           MOVE 64 TO WH
           IF IN-H(I) = "8000000000000000"
               MOVE 0 TO WH
               EXIT PARAGRAPH
           END-IF
           IF IN-H(I)(1:1) > "7" OR IN-H(I)(1:3) > "41d"
               EXIT PARAGRAPH
           END-IF
           COMPUTE WH-N = IN-V(I)
           IF WH-N = IN-V(I)
               MOVE WH-N TO WH
           END-IF.

       SIG-OF.
           MOVE 2 TO WH
           EVALUATE IN-H(I)
               WHEN "0000000000000000" MOVE 0 TO WH
               WHEN "8000000000000000" MOVE 0 TO WH
               WHEN "3ff0000000000000" MOVE 1 TO WH
               WHEN "bff0000000000000" MOVE -1 TO WH
           END-EVALUATE.

      *> Read the signature: a count and then that many values.
       TAKE-SIG.
           MOVE 1 TO I
           PERFORM WHOLE-OF
           MOVE WH TO N
           MOVE 1 TO POS
           MOVE N TO LEVELS
           IF SLOT-N - 1 < LEVELS
               COMPUTE LEVELS = SLOT-N - 1
           END-IF
           IF LEVELS > 7
               MOVE 7 TO LEVELS
           END-IF
           IF LEVELS < 0
               MOVE 0 TO LEVELS
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > LEVELS
               COMPUTE I = K + 1
               PERFORM SIG-OF
               MOVE WH TO SIG(K)
           END-PERFORM
           MOVE LEVELS TO SIGLEN
           COMPUTE POS = N + 1
           IF POS > SLOT-N
               MOVE SLOT-N TO POS
           END-IF.

      *> A counted list: a count at POS + 1, then that many values.
       TAKE-A.
           COMPUTE I = POS + 1
           PERFORM WHOLE-OF
           COMPUTE A-OFF = POS + 2
           MOVE WH TO A-LEN
           COMPUTE POS = POS + 1 + WH
           IF A-OFF + WH - 1 > SLOT-N
               COMPUTE WH-N = SLOT-N - A-OFF + 1
               PERFORM CLIP
               MOVE WH-N TO A-LEN
           END-IF.
       TAKE-B.
           COMPUTE I = POS + 1
           PERFORM WHOLE-OF
           COMPUTE B-OFF = POS + 2
           MOVE WH TO B-LEN
           COMPUTE POS = POS + 1 + WH
           IF B-OFF + WH - 1 > SLOT-N
               COMPUTE WH-N = SLOT-N - B-OFF + 1
               PERFORM CLIP
               MOVE WH-N TO B-LEN
           END-IF.
      *> The rest of the slots.
       CLIP.
           IF WH-N < 0
               MOVE 0 TO WH-N
           END-IF.
       REST-A.
           COMPUTE A-OFF = POS + 1
           COMPUTE WH-N = SLOT-N - POS
           PERFORM CLIP
           MOVE WH-N TO A-LEN.
       REST-B.
           COMPUTE B-OFF = POS + 1
           COMPUTE WH-N = SLOT-N - POS
           PERFORM CLIP
           MOVE WH-N TO B-LEN.
       REST-C.
           COMPUTE C-OFF = POS + 1
           COMPUTE WH-N = SLOT-N - POS
           PERFORM CLIP
           MOVE WH-N TO C-LEN.

       RUN-FUNCTION.
           MOVE 0 TO GOT-N
           EVALUATE NAME-TXT(1:5)
               WHEN "dual_"
                   PERFORM RUN-DUAL
                   EXIT PARAGRAPH
           END-EVALUATE
           EVALUATE FUNCTION TRIM(NAME-TXT)
               WHEN "cross7"
                   MOVE 7 TO GOT-N
                   CALL "rm_algebras_cross7" USING
                       BY REFERENCE IN-V(1) BY REFERENCE IN-V(8)
                       BY REFERENCE GOT-V(1) BY REFERENCE RM-DETAIL
                       RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_from_polar"
                   MOVE 2 TO GOT-N
                   CALL "rm_algebras_split_from_polar" USING
                       BY VALUE IN-V(1) BY VALUE IN-V(2)
                       BY REFERENCE GOT-V(1) BY REFERENCE RM-DETAIL
                       RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_polar"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_split_polar" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "to_null_basis"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_to_null_basis" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "from_null_basis"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_from_null_basis" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_sqrt"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_split_sqrt" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_sin"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_split_sin" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_cos"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_split_cos" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_quaternion_to_matrix"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_split_quaternion_to_matrix" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_quaternion_from_matrix"
                   MOVE SLOT-N TO GOT-N
                   CALL "rm_algebras_split_quaternion_from_matrix" USING
                       BY REFERENCE IN-V(1) BY REFERENCE GOT-V(1)
                       BY REFERENCE RM-DETAIL RETURNING RC
                   EXIT PARAGRAPH
               WHEN "split_quaternion_kind"
                   MOVE 0 TO KIND-V
                   CALL "rm_algebras_split_quaternion_kind" USING
                       BY REFERENCE IN-V(1) BY REFERENCE KIND-V
                       BY REFERENCE RM-DETAIL RETURNING RC
                   MOVE 1 TO GOT-N
                   COMPUTE GOT-V(1) = KIND-V
                   EXIT PARAGRAPH
           END-EVALUATE
           PERFORM RUN-SIG-FUNCTION.

       RUN-DUAL.
           MOVE 2 TO GOT-N
           EVALUATE FUNCTION TRIM(NAME-TXT)
               WHEN "dual_sin"
                   CALL "rm_algebras_dual_sin" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_cos"
                   CALL "rm_algebras_dual_cos" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_tan"
                   CALL "rm_algebras_dual_tan" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_sinh"
                   CALL "rm_algebras_dual_sinh" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_cosh"
                   CALL "rm_algebras_dual_cosh" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_tanh"
                   CALL "rm_algebras_dual_tanh" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_atan"
                   CALL "rm_algebras_dual_atan" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_sqrt"
                   CALL "rm_algebras_dual_sqrt" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_powf"
                   CALL "rm_algebras_dual_powf" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY VALUE IN-V(3)
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_asin"
                   CALL "rm_algebras_dual_asin" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_acos"
                   CALL "rm_algebras_dual_acos" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_asinh"
                   CALL "rm_algebras_dual_asinh" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_acosh"
                   CALL "rm_algebras_dual_acosh" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_atanh"
                   CALL "rm_algebras_dual_atanh" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_exp_m1"
                   CALL "rm_algebras_dual_exp_m1" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "dual_ln_1p"
                   CALL "rm_algebras_dual_ln_1p" USING
                       BY REFERENCE IN-V(1) BY VALUE TWO
                       BY REFERENCE GOT-V(1) BY VALUE TWO
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN OTHER
                   DISPLAY "replay: unknown dual function"
                   MOVE 2 TO RETURN-CODE
                   STOP RUN
           END-EVALUATE.

       RUN-SIG-FUNCTION.
           PERFORM TAKE-SIG
           COMPUTE OUT-LEN = 2 ** LEVELS
           EVALUATE FUNCTION TRIM(NAME-TXT)
               WHEN "basis_product"
                   COMPUTE I = POS + 1
                   PERFORM WHOLE-OF
                   MOVE WH TO I-ARG
                   COMPUTE I = POS + 2
                   PERFORM WHOLE-OF
                   MOVE WH TO J-ARG
                   MOVE 0 TO SGN-V IDX-V
                   CALL "rm_algebras_basis_product" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY VALUE I-ARG BY VALUE J-ARG
                       BY REFERENCE SGN-V BY REFERENCE IDX-V
                       BY REFERENCE RM-DETAIL RETURNING RC
                   MOVE 2 TO GOT-N
                   COMPUTE GOT-V(1) = SGN-V
                   COMPUTE GOT-V(2) = IDX-V
               WHEN "two_term_zero_divisors"
                   COMPUTE I = POS + 1
                   PERFORM WHOLE-OF
                   MOVE WH TO CAP-V
                   IF WH > 1000
                       DISPLAY "replay: capacity too large"
                       MOVE 2 TO RETURN-CODE
                       STOP RUN
                   END-IF
                   PERFORM VARYING K FROM 1 BY 1 UNTIL K > 6000
                       MOVE 0 TO PAIR(K)
                   END-PERFORM
                   MOVE 0 TO TOTAL-V
                   CALL "rm_algebras_two_term_zero_divisors" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE PAIR(1) BY VALUE CAP-V
                       BY REFERENCE TOTAL-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   COMPUTE GOT-V(1) = TOTAL-V
                   MOVE TOTAL-V TO PAIRS-N
                   IF PAIRS-N > WH
                       MOVE WH TO PAIRS-N
                   END-IF
                   COMPUTE GOT-N = 1 + 6 * PAIRS-N
                   PERFORM VARYING K FROM 1 BY 1 UNTIL K > 6 * PAIRS-N
                       COMPUTE GOT-V(K + 1) = PAIR(K)
                   END-PERFORM
               WHEN "is_commutative"
                   MOVE 0 TO FLAG-V
                   CALL "rm_algebras_is_commutative" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE FLAG-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   PERFORM FLAG-RESULT
               WHEN "is_associative"
                   MOVE 0 TO FLAG-V
                   CALL "rm_algebras_is_associative" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE FLAG-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   PERFORM FLAG-RESULT
               WHEN "is_alternative"
                   MOVE 0 TO FLAG-V
                   CALL "rm_algebras_is_alternative" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE FLAG-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   PERFORM FLAG-RESULT
               WHEN "is_flexible"
                   MOVE 0 TO FLAG-V
                   CALL "rm_algebras_is_flexible" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE FLAG-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   PERFORM FLAG-RESULT
               WHEN "is_composition"
                   MOVE 0 TO FLAG-V
                   CALL "rm_algebras_is_composition" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE FLAG-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   PERFORM FLAG-RESULT
               WHEN "is_zero_divisor_pair"
                   PERFORM TAKE-A
                   PERFORM REST-B
                   MOVE 0 TO FLAG-V
                   CALL "rm_algebras_is_zero_divisor_pair" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE FLAG-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   PERFORM FLAG-RESULT
               WHEN "norm"
                   PERFORM REST-A
                   MOVE 0 TO VALUE-V
                   CALL "rm_algebras_cd_norm" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE VALUE-V BY REFERENCE RM-DETAIL
                       RETURNING RC
                   MOVE 1 TO GOT-N
                   MOVE VALUE-V TO GOT-V(1)
               WHEN "powf"
                   PERFORM TAKE-A
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_powf" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY VALUE IN-V(POS + 1)
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "associator"
                   PERFORM TAKE-A
                   PERFORM TAKE-B
                   PERFORM REST-C
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_division_associator" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE IN-V(C-OFF) BY VALUE C-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "moufang_left"
                   PERFORM TAKE-A
                   PERFORM TAKE-B
                   PERFORM REST-C
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_division_moufang_left" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE IN-V(C-OFF) BY VALUE C-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "moufang_right"
                   PERFORM TAKE-A
                   PERFORM TAKE-B
                   PERFORM REST-C
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_division_moufang_right" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE IN-V(C-OFF) BY VALUE C-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "moufang_middle"
                   PERFORM TAKE-A
                   PERFORM TAKE-B
                   PERFORM REST-C
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_division_moufang_middle" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE IN-V(C-OFF) BY VALUE C-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "mul"
                   PERFORM TAKE-A
                   PERFORM REST-B
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_cd_mul" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "div_right"
                   PERFORM TAKE-A
                   PERFORM REST-B
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_division_div_right" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "div_left"
                   PERFORM TAKE-A
                   PERFORM REST-B
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_division_div_left" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "commutator"
                   PERFORM TAKE-A
                   PERFORM REST-B
                   MOVE OUT-LEN TO GOT-N
                   CALL "rm_algebras_division_commutator" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE IN-V(B-OFF) BY VALUE B-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN OTHER
                   PERFORM RUN-UNARY
           END-EVALUATE.

       FLAG-RESULT.
           MOVE 1 TO GOT-N
           COMPUTE GOT-V(1) = FLAG-V.

      *> The functions of the form f(sig, a, out) with a the rest of the slots.
       RUN-UNARY.
           PERFORM REST-A
           IF NAME-TXT(6:3) = "mul" OR NAME-TXT(7:3) = "mul"
               COMPUTE OUT-LEN = 4 ** LEVELS
           END-IF
           MOVE OUT-LEN TO GOT-N
           EVALUATE FUNCTION TRIM(NAME-TXT)
               WHEN "conj"
                   CALL "rm_algebras_cd_conj" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "inverse"
                   CALL "rm_algebras_division_inverse" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "exp"
                   CALL "rm_algebras_exp" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "ln"
                   CALL "rm_algebras_ln" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "sin"
                   CALL "rm_algebras_sin" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "cos"
                   CALL "rm_algebras_cos" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "sinh"
                   CALL "rm_algebras_sinh" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "cosh"
                   CALL "rm_algebras_cosh" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "left_mul_matrix"
                   CALL "rm_algebras_left_mul_matrix" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN "right_mul_matrix"
                   CALL "rm_algebras_right_mul_matrix" USING
                       BY REFERENCE SIG(1) BY VALUE SIGLEN
                       BY REFERENCE IN-V(A-OFF) BY VALUE A-LEN
                       BY REFERENCE GOT-V(1) BY VALUE OUT-LEN
                       BY REFERENCE RM-DETAIL RETURNING RC
               WHEN OTHER
                   DISPLAY "replay: unknown function " NAME-TXT
                   MOVE 2 TO RETURN-CODE
                   STOP RUN
           END-EVALUATE.
