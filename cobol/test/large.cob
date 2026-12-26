      *> Replay tests/fixtures/large.tsv over the C library (double and float) and test invalid input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LARGE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURE ASSIGN TO DYNAMIC FIX-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  FIXTURE.
       01  FIX-LINE             PIC X(16384).
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  FIX-PATH             PIC X(1024).
       01  ENV-DIR              PIC X(1000).
       01  ENV-NAME             PIC X(32) VALUE "RICEMATH_ALGEBRAS_FIXTURES".
       01  F-FN                 PIC X(48).
       01  F-LV                 PIC X(16).
       01  F-VAR                PIC X(32).
       01  F-G                  PIC X(64).
       01  F-A                  PIC X(4096).
       01  F-B                  PIC X(4096).
       01  F-W                  PIC X(4096).
       01  TOKEN                PIC X(32).
       01  PTR                  USAGE BINARY-LONG.
       01  LV                   USAGE BINARY-DOUBLE UNSIGNED.
       01  DIM                  USAGE BINARY-DOUBLE UNSIGNED.
       01  WLEN                 USAGE BINARY-DOUBLE UNSIGNED.
       01  WANT-U               USAGE BINARY-DOUBLE UNSIGNED.
       01  GOT-U                USAGE BINARY-DOUBLE UNSIGNED.
       01  GAM                  USAGE BINARY-CHAR SIGNED OCCURS 12.
       01  VA                   USAGE COMP-2 OCCURS 1024.
       01  VB                   USAGE COMP-2 OCCURS 1024.
       01  VO                   USAGE COMP-2 OCCURS 1024.
       01  VW                   USAGE COMP-2 OCCURS 8192.
       01  V-WANT               USAGE COMP-2 OCCURS 1024.
       01  VA32                 USAGE COMP-1 OCCURS 1024.
       01  VB32                 USAGE COMP-1 OCCURS 1024.
       01  VO32                 USAGE COMP-1 OCCURS 1024.
       01  VW32                 USAGE COMP-1 OCCURS 8192.
       01  NRM                  USAGE COMP-2.
       01  NRM32                USAGE COMP-1.
       01  DIFF                 USAGE COMP-2.
       01  ROWS                 USAGE BINARY-LONG VALUE 0.
       01  AT-END               USAGE BINARY-LONG VALUE 0.
       01  RC                   USAGE BINARY-LONG.
       01  KIND                 USAGE BINARY-LONG.
       01  K                    USAGE BINARY-LONG.
       01  CNT                  USAGE BINARY-LONG.
       01  FAILED               USAGE BINARY-LONG VALUE 0.
       01  TAB-CHAR             PIC X VALUE X"09".
       PROCEDURE DIVISION.
           ACCEPT ENV-DIR FROM ENVIRONMENT ENV-NAME
           IF ENV-DIR = SPACES
               MOVE "tests/fixtures" TO ENV-DIR
           END-IF
           STRING FUNCTION TRIM(ENV-DIR) "/large.tsv" DELIMITED BY SIZE INTO FIX-PATH
           OPEN INPUT FIXTURE
           PERFORM UNTIL AT-END = 1
               READ FIXTURE
                   AT END MOVE 1 TO AT-END
                   NOT AT END
                       IF FIX-LINE NOT = SPACES AND FIX-LINE(1:1) NOT = "#"
                           AND FIX-LINE(1:8) NOT = "function"
                           PERFORM CHECK-ROW
                       END-IF
               END-READ
           END-PERFORM
           CLOSE FIXTURE
           IF ROWS NOT = 162
               DISPLAY "large: failed: expected 162 rows, got " ROWS
               MOVE 1 TO FAILED
           END-IF
      *> Invalid input test: gamma = 0 is invalid.
           MOVE 0 TO GAM(1)
           MOVE 1 TO LV
           MOVE 2 TO DIM
           MOVE 1.0 TO VA(1)
           MOVE 2.0 TO VA(2)
           MOVE 3.0 TO VB(1)
           MOVE 4.0 TO VB(2)
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_algebras_mul_large" USING
               BY REFERENCE GAM(1) BY VALUE LV
               BY REFERENCE VA(1) BY VALUE DIM
               BY REFERENCE VB(1) BY VALUE DIM
               BY REFERENCE VO(1) BY VALUE DIM
               BY REFERENCE VW(1) BY VALUE DIM
               BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_algebras_error_kind" USING BY VALUE RC RETURNING KIND
           IF KIND NOT = RM-INVALID-INPUT
               DISPLAY "large: failed: expected invalid input"
               MOVE 1 TO FAILED
           END-IF
           IF FAILED = 0
               DISPLAY "large: ok (" ROWS " rows)"
               STOP RUN RETURNING 0
           ELSE
               STOP RUN RETURNING 1
           END-IF.

       CHECK-ROW.
           UNSTRING FIX-LINE DELIMITED BY TAB-CHAR
               INTO F-FN F-LV F-VAR F-G F-A F-B F-W
           COMPUTE LV = FUNCTION NUMVAL(F-LV)
           COMPUTE DIM = 2 ** LV
           MOVE LOW-VALUES TO RM-DETAIL
           EVALUATE FUNCTION TRIM(F-FN)
               WHEN "large_work_len"
                   CALL "rm_algebras_large_work_len" USING
                       BY VALUE DIM BY REFERENCE WLEN
                       BY REFERENCE RM-DETAIL RETURNING RC
                   COMPUTE WANT-U = FUNCTION NUMVAL(F-W)
                   IF RC NOT = RM-OK OR WLEN NOT = WANT-U
                       DISPLAY "large: failed work_len"
                       MOVE 1 TO FAILED
                   END-IF
               WHEN "large_fast_multiplication_count"
                   PERFORM PARSE-GAMMAS
                   CALL "rm_algebras_large_fast_multiplication_count" USING
                       BY REFERENCE GAM(1) BY VALUE LV BY REFERENCE GOT-U
                       BY REFERENCE RM-DETAIL RETURNING RC
                   COMPUTE WANT-U = FUNCTION NUMVAL(F-W)
                   IF RC NOT = RM-OK OR GOT-U NOT = WANT-U
                       DISPLAY "large: failed fast_count"
                       MOVE 1 TO FAILED
                   END-IF
               WHEN "large_multiplication_count"
                   PERFORM PARSE-GAMMAS
                   CALL "rm_algebras_large_multiplication_count" USING
                       BY REFERENCE GAM(1) BY VALUE LV BY REFERENCE GOT-U
                       BY REFERENCE RM-DETAIL RETURNING RC
                   COMPUTE WANT-U = FUNCTION NUMVAL(F-W)
                   IF RC NOT = RM-OK OR GOT-U NOT = WANT-U
                       DISPLAY "large: failed count"
                       MOVE 1 TO FAILED
                   END-IF
               WHEN "norm_large"
                   PERFORM PARSE-GAMMAS
                   PERFORM PARSE-A
                   COMPUTE V-WANT(1) = FUNCTION NUMVAL(F-W)
                   CALL "rm_algebras_norm_large" USING
                       BY REFERENCE GAM(1) BY VALUE LV
                       BY REFERENCE VA(1) BY VALUE DIM
                       BY REFERENCE NRM BY REFERENCE RM-DETAIL RETURNING RC
                   COMPUTE DIFF = FUNCTION ABS(NRM - V-WANT(1))
                   IF RC NOT = RM-OK OR DIFF > 0.000000001
                       DISPLAY "large: failed norm_large"
                       MOVE 1 TO FAILED
                   END-IF
                   CALL "rm_algebras_norm_large_f32" USING
                       BY REFERENCE GAM(1) BY VALUE LV
                       BY REFERENCE VA32(1) BY VALUE DIM
                       BY REFERENCE NRM32 BY REFERENCE RM-DETAIL RETURNING RC
                   COMPUTE DIFF = FUNCTION ABS(NRM32 - V-WANT(1))
                   IF RC NOT = RM-OK OR DIFF > 0.001
                       DISPLAY "large: failed norm_large_f32"
                       MOVE 1 TO FAILED
                   END-IF
               WHEN "conj_large"
                   PERFORM PARSE-GAMMAS
                   PERFORM PARSE-A
                   PERFORM PARSE-WANT
                   CALL "rm_algebras_conj_large" USING
                       BY REFERENCE GAM(1) BY VALUE LV
                       BY REFERENCE VA(1) BY VALUE DIM
                       BY REFERENCE VO(1) BY VALUE DIM
                       BY REFERENCE RM-DETAIL RETURNING RC
                   IF RC NOT = RM-OK
                       MOVE 1 TO FAILED
                   END-IF
                   CALL "rm_algebras_conj_large_f32" USING
                       BY REFERENCE GAM(1) BY VALUE LV
                       BY REFERENCE VA32(1) BY VALUE DIM
                       BY REFERENCE VO32(1) BY VALUE DIM
                       BY REFERENCE RM-DETAIL RETURNING RC
                   IF RC NOT = RM-OK
                       MOVE 1 TO FAILED
                   END-IF
                   PERFORM CHECK-OUT
               WHEN OTHER
                   PERFORM PARSE-GAMMAS
                   PERFORM PARSE-A
                   PERFORM PARSE-B
                   PERFORM PARSE-WANT
                   CALL "rm_algebras_large_work_len" USING
                       BY VALUE DIM BY REFERENCE WLEN
                       BY REFERENCE RM-DETAIL RETURNING RC
                   IF FUNCTION TRIM(F-FN) = "mul_large"
                       CALL "rm_algebras_mul_large" USING
                           BY REFERENCE GAM(1) BY VALUE LV
                           BY REFERENCE VA(1) BY VALUE DIM
                           BY REFERENCE VB(1) BY VALUE DIM
                           BY REFERENCE VO(1) BY VALUE DIM
                           BY REFERENCE VW(1) BY VALUE WLEN
                           BY REFERENCE RM-DETAIL RETURNING RC
                       IF RC NOT = RM-OK MOVE 1 TO FAILED END-IF
                       CALL "rm_algebras_mul_large_f32" USING
                           BY REFERENCE GAM(1) BY VALUE LV
                           BY REFERENCE VA32(1) BY VALUE DIM
                           BY REFERENCE VB32(1) BY VALUE DIM
                           BY REFERENCE VO32(1) BY VALUE DIM
                           BY REFERENCE VW32(1) BY VALUE WLEN
                           BY REFERENCE RM-DETAIL RETURNING RC
                       IF RC NOT = RM-OK MOVE 1 TO FAILED END-IF
                   ELSE IF FUNCTION TRIM(F-FN) = "mul_large_fast"
                       CALL "rm_algebras_mul_large_fast" USING
                           BY REFERENCE GAM(1) BY VALUE LV
                           BY REFERENCE VA(1) BY VALUE DIM
                           BY REFERENCE VB(1) BY VALUE DIM
                           BY REFERENCE VO(1) BY VALUE DIM
                           BY REFERENCE VW(1) BY VALUE WLEN
                           BY REFERENCE RM-DETAIL RETURNING RC
                       IF RC NOT = RM-OK MOVE 1 TO FAILED END-IF
                       CALL "rm_algebras_mul_large_fast_f32" USING
                           BY REFERENCE GAM(1) BY VALUE LV
                           BY REFERENCE VA32(1) BY VALUE DIM
                           BY REFERENCE VB32(1) BY VALUE DIM
                           BY REFERENCE VO32(1) BY VALUE DIM
                           BY REFERENCE VW32(1) BY VALUE WLEN
                           BY REFERENCE RM-DETAIL RETURNING RC
                       IF RC NOT = RM-OK MOVE 1 TO FAILED END-IF
                   ELSE
                       CALL "rm_algebras_mul_large_direct" USING
                           BY REFERENCE GAM(1) BY VALUE LV
                           BY REFERENCE VA(1) BY VALUE DIM
                           BY REFERENCE VB(1) BY VALUE DIM
                           BY REFERENCE VO(1) BY VALUE DIM
                           BY REFERENCE RM-DETAIL RETURNING RC
                       IF RC NOT = RM-OK MOVE 1 TO FAILED END-IF
                       CALL "rm_algebras_mul_large_direct_f32" USING
                           BY REFERENCE GAM(1) BY VALUE LV
                           BY REFERENCE VA32(1) BY VALUE DIM
                           BY REFERENCE VB32(1) BY VALUE DIM
                           BY REFERENCE VO32(1) BY VALUE DIM
                           BY REFERENCE RM-DETAIL RETURNING RC
                       IF RC NOT = RM-OK MOVE 1 TO FAILED END-IF
                   END-IF
                   PERFORM CHECK-OUT
           END-EVALUATE
           ADD 1 TO ROWS.

       PARSE-GAMMAS.
           MOVE 1 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > LV
               UNSTRING F-G DELIMITED BY ALL SPACES INTO TOKEN WITH POINTER PTR
               COMPUTE GAM(K) = FUNCTION NUMVAL(TOKEN)
           END-PERFORM.

       PARSE-A.
           MOVE 1 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > DIM
               UNSTRING F-A DELIMITED BY ALL SPACES INTO TOKEN WITH POINTER PTR
               COMPUTE VA(K) = FUNCTION NUMVAL(TOKEN)
               COMPUTE VA32(K) = VA(K)
           END-PERFORM.

       PARSE-B.
           MOVE 1 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > DIM
               UNSTRING F-B DELIMITED BY ALL SPACES INTO TOKEN WITH POINTER PTR
               COMPUTE VB(K) = FUNCTION NUMVAL(TOKEN)
               COMPUTE VB32(K) = VB(K)
           END-PERFORM.

       PARSE-WANT.
           MOVE 1 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > DIM
               UNSTRING F-W DELIMITED BY ALL SPACES INTO TOKEN WITH POINTER PTR
               COMPUTE V-WANT(K) = FUNCTION NUMVAL(TOKEN)
           END-PERFORM.

       CHECK-OUT.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > DIM
               COMPUTE DIFF = FUNCTION ABS(VO(K) - V-WANT(K))
               IF DIFF > 0.000000001
                   DISPLAY "large: failed f64 " F-FN
                   MOVE 1 TO FAILED
               END-IF
               COMPUTE DIFF = FUNCTION ABS(VO32(K) - V-WANT(K))
               IF DIFF > 0.001
                   DISPLAY "large: failed f32 " F-FN
                   MOVE 1 TO FAILED
               END-IF
           END-PERFORM.
