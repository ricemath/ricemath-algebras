      *> The example of cobol/README.md: multiply two quaternions, then invert zero.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. QUATERNIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  SIG                  USAGE BINARY-CHAR SIGNED OCCURS 2.
       01  SIG-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
       01  ELEM-LEN             USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
       01  A                    USAGE COMP-2 OCCURS 4.
       01  B                    USAGE COMP-2 OCCURS 4.
       01  PROD                 USAGE COMP-2 OCCURS 4.
       01  RC                   USAGE BINARY-LONG.
       01  SHOWN                PIC -(4)9.9.
       01  K                    USAGE BINARY-LONG.
       01  LINE-OUT             PIC X(80).
       01  PTR                  USAGE BINARY-LONG.
       01  REASON               PIC X(128).
       01  KIND-PTR             USAGE POINTER.
       01  KIND-TXT             PIC X(32) BASED.
       01  KIND-NAME            PIC X(32).
       PROCEDURE DIVISION.
           MOVE -1 TO SIG(1) SIG(2)
           MOVE 1 TO A(1)
           MOVE 3 TO A(2)
           MOVE -4 TO A(3)
           MOVE -3 TO A(4)
           MOVE 7 TO B(1)
           MOVE -4 TO B(2)
           MOVE -1 TO B(3)
           MOVE 3 TO B(4)
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_algebras_cd_mul" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE A(1) BY VALUE ELEM-LEN
               BY REFERENCE B(1) BY VALUE ELEM-LEN
               BY REFERENCE PROD(1) BY VALUE ELEM-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "mul failed: " RC
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           MOVE "product:" TO LINE-OUT
           MOVE 9 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               MOVE PROD(K) TO SHOWN
               STRING " " SHOWN DELIMITED BY SIZE
                   INTO LINE-OUT WITH POINTER PTR
           END-PERFORM
           DISPLAY FUNCTION TRIM(LINE-OUT TRAILING)

           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               MOVE 0 TO A(K)
           END-PERFORM
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_algebras_division_inverse" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE A(1) BY VALUE ELEM-LEN
               BY REFERENCE PROD(1) BY VALUE ELEM-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               CALL "rm_algebras_error_kind_name" USING
                   BY VALUE RC RETURNING KIND-PTR
               SET ADDRESS OF KIND-TXT TO KIND-PTR
               MOVE SPACES TO KIND-NAME REASON
               UNSTRING KIND-TXT DELIMITED BY LOW-VALUE INTO KIND-NAME
               UNSTRING RM-DETAIL-REASON DELIMITED BY LOW-VALUE
                   INTO REASON
               DISPLAY "inverse of zero: " FUNCTION TRIM(KIND-NAME)
                   ": " FUNCTION TRIM(REASON)
           END-IF
           STOP RUN.
