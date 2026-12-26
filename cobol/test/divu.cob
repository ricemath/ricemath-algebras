      *> Given the uncertain quotient calls, dividing by the unit gives the dividend back, and dividing by zero fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIVU.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  SIG                  USAGE BINARY-CHAR SIGNED OCCURS 1.
       01  SIG-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
       01  A-V                  USAGE COMP-2 OCCURS 2.
       01  UNIT-V               USAGE COMP-2 OCCURS 2.
       01  ZERO-V               USAGE COMP-2 OCCURS 2.
       01  CA                   USAGE COMP-2 OCCURS 4.
       01  OUT                  USAGE COMP-2 OCCURS 2.
       01  COV                  USAGE COMP-2 OCCURS 4.
       01  RC                   USAGE BINARY-LONG.
       01  FAILED               PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE -1 TO SIG(1)
           MOVE 0.5 TO A-V(1)
           MOVE -1.5 TO A-V(2)
           MOVE 1 TO UNIT-V(1)
           MOVE 0 TO UNIT-V(2) ZERO-V(1) ZERO-V(2)
           MOVE 0 TO CA(1) CA(2) CA(3) CA(4)
           CALL "rm_algebras_div_right_u" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE A-V(1) BY REFERENCE CA(1)
               BY REFERENCE UNIT-V(1) BY REFERENCE CA(1)
               BY REFERENCE OUT(1) BY REFERENCE COV(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = 0 OR OUT(1) NOT = A-V(1) OR OUT(2) NOT = A-V(2)
               DISPLAY "divu: right quotient by one differs"
               MOVE 1 TO FAILED
           END-IF
           CALL "rm_algebras_div_left_u" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE A-V(1) BY REFERENCE CA(1)
               BY REFERENCE UNIT-V(1) BY REFERENCE CA(1)
               BY REFERENCE OUT(1) BY REFERENCE COV(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = 0 OR OUT(1) NOT = A-V(1) OR OUT(2) NOT = A-V(2)
               DISPLAY "divu: left quotient by one differs"
               MOVE 1 TO FAILED
           END-IF
           CALL "rm_algebras_div_right_u" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE A-V(1) BY REFERENCE CA(1)
               BY REFERENCE ZERO-V(1) BY REFERENCE CA(1)
               BY REFERENCE OUT(1) BY REFERENCE COV(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC = 0
               DISPLAY "divu: division by zero gave a value"
               MOVE 1 TO FAILED
           END-IF
           IF FAILED = 0
               DISPLAY "divu: ok"
           ELSE
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
