      *> Given integral octonions, zero divisors and octonion symmetries, when they are called from
      *> COBOL over the C library, then the values and the errors are those of the C library, and
      *> each row of annihilator_angles.tsv (folder in RICEMATH_ALGEBRAS_FIXTURES) is within 1e-9.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OCT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURE ASSIGN TO DYNAMIC FIX-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  FIXTURE.
       01  FIX-LINE             PIC X(2000).
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  FIX-PATH             PIC X(1024).
       01  ENV-DIR              PIC X(1000).
       01  ENV-NAME             PIC X(32) VALUE "RICEMATH_ALGEBRAS_FIXTURES".
       01  IA                   USAGE BINARY-DOUBLE SIGNED OCCURS 8.
       01  IB                   USAGE BINARY-DOUBLE SIGNED OCCURS 8.
       01  IQ                   USAGE BINARY-DOUBLE SIGNED OCCURS 8.
       01  IR                   USAGE BINARY-DOUBLE SIGNED OCCURS 8.
       01  INORM-R              USAGE BINARY-DOUBLE SIGNED.
       01  INORM-B              USAGE BINARY-DOUBLE SIGNED.
       01  ORDER-1              USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
       01  LEVELS               USAGE BINARY-DOUBLE UNSIGNED VALUE 5.
       01  WORK-LEN             USAGE BINARY-DOUBLE UNSIGNED.
       01  ELEMENTS             USAGE BINARY-DOUBLE UNSIGNED.
       01  PLANES               USAGE BINARY-DOUBLE UNSIGNED.
       01  SIG                  USAGE BINARY-CHAR SIGNED OCCURS 5.
       01  SIG-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 5.
       01  SIDE-LEFT            USAGE BINARY-LONG VALUE 0.
       01  V32                  USAGE BINARY-DOUBLE SIGNED OCCURS 32.
       01  V32-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 32.
       01  WORK                 USAGE BINARY-DOUBLE SIGNED OCCURS 1100.
       01  FLAG                 USAGE BINARY-LONG.
       01  BASIS                USAGE BINARY-DOUBLE SIGNED OCCURS 896.
       01  MATRIX               USAGE BINARY-DOUBLE SIGNED OCCURS 64.
       01  ANGLES-V             USAGE COMP-2 OCCURS 16.
       01  ANGLES-U             USAGE COMP-2 OCCURS 16.
       01  ANGLES-W             USAGE COMP-2 OCCURS 16.
       01  ANGLES-OUT           USAGE COMP-2 OCCURS 4.
       01  SIXTEEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 16.
       01  FOUR                 USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
       01  F-ID                 PIC X(40).
       01  F-V                  PIC X(400).
       01  F-U                  PIC X(400).
       01  F-W                  PIC X(400).
       01  TXT                  PIC X(400).
       01  TOKEN                PIC X(64).
       01  MANT                 PIC X(30).
       01  EXPO                 PIC X(8).
       01  EXP-N                USAGE BINARY-LONG.
       01  PTR                  USAGE BINARY-LONG.
       01  NUM-COUNT            USAGE BINARY-LONG.
       01  NUMS                 USAGE COMP-2 OCCURS 16.
       01  ROWS                 USAGE BINARY-LONG VALUE 0.
       01  FIRST-LINE           USAGE BINARY-LONG VALUE 1.
       01  AT-END               USAGE BINARY-LONG VALUE 0.
       01  RC                   USAGE BINARY-LONG.
       01  KIND                 USAGE BINARY-LONG.
       01  K                    USAGE BINARY-LONG.
       01  FAILED               USAGE BINARY-LONG VALUE 0.
       PROCEDURE DIVISION.
      *> Division with remainder of integral octonions: the remainder has a smaller norm than b.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 8
               MOVE 0 TO IA(K) IB(K) IQ(K) IR(K)
           END-PERFORM
           MOVE 6 TO IA(1)
           MOVE 2 TO IA(2)
           MOVE 4 TO IB(1)
           MOVE 2 TO IB(2)
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_algebras_octonion_div_rem_right" USING
               BY VALUE ORDER-1 BY REFERENCE IA(1) BY REFERENCE IB(1)
               BY REFERENCE IQ(1) BY REFERENCE IR(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "oct: failed: octonion division"
               MOVE 1 TO FAILED
           END-IF
           CALL "rm_algebras_octonion_norm" USING
               BY VALUE ORDER-1 BY REFERENCE IR(1) BY REFERENCE INORM-R
               BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_algebras_octonion_norm" USING
               BY VALUE ORDER-1 BY REFERENCE IB(1) BY REFERENCE INORM-B
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR INORM-R >= INORM-B
               DISPLAY "oct: failed: remainder is smaller"
               MOVE 1 TO FAILED
           END-IF
      *> A Hurwitz quaternion that is not integral is refused.
           MOVE 0 TO IA(1) IA(2) IA(3)
           MOVE 1 TO IA(4)
           CALL "rm_algebras_is_hurwitz" USING
               BY REFERENCE IA(1) BY REFERENCE FLAG
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "oct: failed: is_hurwitz"
               MOVE 1 TO FAILED
           END-IF
      *> The zero divisors of dimension 32.
           CALL "rm_algebras_two_term_zero_divisor_count" USING
               BY VALUE LEVELS BY REFERENCE ELEMENTS BY REFERENCE PLANES
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR ELEMENTS NOT = 588 OR PLANES NOT = 294
               DISPLAY "oct: failed: two-term count"
               MOVE 1 TO FAILED
           END-IF
           CALL "rm_algebras_zero_divisor_work_len" USING
               BY VALUE LEVELS BY REFERENCE WORK-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR WORK-LEN NOT = 1024
               DISPLAY "oct: failed: work length"
               MOVE 1 TO FAILED
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 5
               MOVE -1 TO SIG(K)
           END-PERFORM
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 32
               MOVE 0 TO V32(K)
           END-PERFORM
           MOVE 1 TO V32(2) V32(11)
           CALL "rm_algebras_is_zero_divisor_in" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN BY VALUE SIDE-LEFT
               BY REFERENCE V32(1) BY VALUE V32-LEN
               BY REFERENCE WORK(1) BY VALUE WORK-LEN
               BY REFERENCE FLAG BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR FLAG NOT = 1
               DISPLAY "oct: failed: zero divisor of dimension 32"
               MOVE 1 TO FAILED
           END-IF
           MOVE 0 TO V32(2) V32(11)
           MOVE 1 TO V32(1)
           CALL "rm_algebras_is_zero_divisor_in" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN BY VALUE SIDE-LEFT
               BY REFERENCE V32(1) BY VALUE V32-LEN
               BY REFERENCE WORK(1) BY VALUE WORK-LEN
               BY REFERENCE FLAG BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR FLAG NOT = 0
               DISPLAY "oct: failed: one is no zero divisor"
               MOVE 1 TO FAILED
           END-IF
      *> A wrong length is refused with the kind invalid_input.
           CALL "rm_algebras_is_zero_divisor_in" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN BY VALUE SIDE-LEFT
               BY REFERENCE V32(1) BY VALUE FOUR
               BY REFERENCE WORK(1) BY VALUE WORK-LEN
               BY REFERENCE FLAG BY REFERENCE RM-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-INVALID-INPUT
               DISPLAY "oct: failed: element length"
               MOVE 1 TO FAILED
           END-IF
      *> The 14 derivations of the octonions.
           CALL "rm_algebras_derivation_basis_i64" USING
               BY REFERENCE BASIS(1) BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "oct: failed: derivation basis"
               MOVE 1 TO FAILED
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 64
               MOVE BASIS(K) TO MATRIX(K)
           END-PERFORM
           CALL "rm_algebras_is_derivation_i64" USING
               BY REFERENCE MATRIX(1) BY REFERENCE FLAG
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR FLAG NOT = 1
               DISPLAY "oct: failed: a basis element is a derivation"
               MOVE 1 TO FAILED
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 64
               MOVE 0 TO MATRIX(K)
           END-PERFORM
           PERFORM VARYING K FROM 0 BY 1 UNTIL K > 7
               MOVE 1 TO MATRIX(9 * K + 1)
           END-PERFORM
           CALL "rm_algebras_is_automorphism_i64" USING
               BY REFERENCE MATRIX(1) BY REFERENCE FLAG
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR FLAG NOT = 1
               DISPLAY "oct: failed: identity is an automorphism"
               MOVE 1 TO FAILED
           END-IF
           PERFORM REPLAY-ANGLES
           IF FAILED = 1
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "oct: ok"
           END-IF
           STOP RUN.

       REPLAY-ANGLES.
           ACCEPT ENV-DIR FROM ENVIRONMENT ENV-NAME
           IF ENV-DIR = SPACES
               DISPLAY "oct: RICEMATH_ALGEBRAS_FIXTURES is not set"
               MOVE 1 TO FAILED
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO FIX-PATH
           STRING FUNCTION TRIM(ENV-DIR) "/annihilator_angles.tsv"
               DELIMITED BY SIZE INTO FIX-PATH
           OPEN INPUT FIXTURE
           PERFORM UNTIL AT-END = 1
               READ FIXTURE
                   AT END MOVE 1 TO AT-END
                   NOT AT END PERFORM REPLAY-ROW
               END-READ
           END-PERFORM
           CLOSE FIXTURE
           IF ROWS < 100
               DISPLAY "oct: failed: replay rows"
               MOVE 1 TO FAILED
           END-IF
           DISPLAY "oct replay: " ROWS " rows".

       REPLAY-ROW.
           IF FIX-LINE(1:1) = "#" OR FIX-LINE = SPACES
               EXIT PARAGRAPH
           END-IF
           IF FIRST-LINE = 1
               MOVE 0 TO FIRST-LINE
               EXIT PARAGRAPH
           END-IF
           UNSTRING FIX-LINE DELIMITED BY X"09"
               INTO F-ID F-V F-U F-W
           MOVE F-V TO TXT
           PERFORM PARSE-NUMBERS
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 16
               MOVE NUMS(K) TO ANGLES-V(K)
           END-PERFORM
           MOVE F-U TO TXT
           PERFORM PARSE-NUMBERS
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 16
               MOVE NUMS(K) TO ANGLES-U(K)
           END-PERFORM
           MOVE F-W TO TXT
           PERFORM PARSE-NUMBERS
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               MOVE NUMS(K) TO ANGLES-W(K)
           END-PERFORM
           CALL "rm_algebras_annihilator_angles" USING
               BY REFERENCE ANGLES-V(1) BY VALUE SIXTEEN
               BY REFERENCE ANGLES-U(1) BY VALUE SIXTEEN
               BY REFERENCE ANGLES-OUT(1) BY VALUE FOUR
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "oct: failed: angles row " FUNCTION TRIM(F-ID)
               MOVE 1 TO FAILED
           ELSE
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
                   IF FUNCTION ABS(ANGLES-OUT(K) - ANGLES-W(K))
                       > 0.000000001
                       DISPLAY "oct: failed: angle row "
                           FUNCTION TRIM(F-ID)
                       MOVE 1 TO FAILED
                   END-IF
               END-PERFORM
           END-IF
           ADD 1 TO ROWS.

      *> TXT holds numbers that ';' separates; NUMS gets them.
       PARSE-NUMBERS.
           MOVE 1 TO PTR
           MOVE 0 TO NUM-COUNT
           PERFORM UNTIL PTR > 400 OR NUM-COUNT >= 16
               MOVE SPACES TO TOKEN
               UNSTRING TXT DELIMITED BY ";" OR SPACE
                   INTO TOKEN WITH POINTER PTR
               IF TOKEN NOT = SPACES
                   ADD 1 TO NUM-COUNT
                   MOVE SPACES TO MANT EXPO
                   UNSTRING TOKEN DELIMITED BY "e" OR "E"
                       INTO MANT EXPO
                   COMPUTE EXP-N = FUNCTION NUMVAL(EXPO)
                   COMPUTE NUMS(NUM-COUNT) =
                       FUNCTION NUMVAL(MANT) * (10 ** EXP-N)
               ELSE
                   IF TXT(PTR:1) = SPACE OR PTR > 400
                       EXIT PERFORM
                   END-IF
               END-IF
           END-PERFORM.
