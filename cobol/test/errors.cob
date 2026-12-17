      *> Given input the library rejects, the caller gets a status and the program goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ERRORS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  SIG                  USAGE BINARY-CHAR SIGNED OCCURS 2.
       01  SIG-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
       01  ONE-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
       01  TWO-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
       01  ELEM-LEN             USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
       01  ONE                  USAGE COMP-2 OCCURS 4.
       01  ZERO-V               USAGE COMP-2 OCCURS 4.
       01  OUT                  USAGE COMP-2 OCCURS 4.
       01  BAD-Z                USAGE COMP-2 OCCURS 2.
       01  RC                   USAGE BINARY-LONG.
       01  KIND                 USAGE BINARY-LONG.
       01  FIELD-TXT            PIC X(32).
       01  FAILED               PIC 9 VALUE 0.
       01  VERSION-PTR          USAGE POINTER.
       01  VERSION-TXT          PIC X(16) BASED.
       01  VERSION-OUT          PIC X(16).
       PROCEDURE DIVISION.
           MOVE -1 TO SIG(1) SIG(2)
           MOVE 1 TO ONE(1)
           MOVE 0 TO ONE(2) ONE(3) ONE(4) ZERO-V(1) ZERO-V(2)
           MOVE 0 TO ZERO-V(3) ZERO-V(4)
           MOVE 0 TO BAD-Z(1)
           MOVE 1 TO BAD-Z(2)

      *> The inverse of zero has no value, and the output stays as it was.
           PERFORM CLEAR-OUT
           CALL "rm_algebras_division_inverse" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE ZERO-V(1) BY VALUE ELEM-LEN
               BY REFERENCE OUT(1) BY VALUE ELEM-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM SPLIT-CODE
           IF KIND NOT = RM-NO-VALUE OR OUT(1) NOT = 7
               DISPLAY "errors: failed: inverse of zero"
               MOVE 1 TO FAILED
           END-IF

      *> An input of the wrong length names its argument.
           PERFORM CLEAR-OUT
           CALL "rm_algebras_cd_mul" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE ONE(1) BY VALUE ELEM-LEN
               BY REFERENCE ONE(1) BY VALUE TWO-LEN
               BY REFERENCE OUT(1) BY VALUE ELEM-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM SPLIT-CODE
           IF KIND NOT = RM-INVALID-INPUT OR FIELD-TXT NOT = "b"
               OR RC < 256
               DISPLAY "errors: failed: wrong length"
               MOVE 1 TO FAILED
           END-IF

      *> A signature value out of range is refused.
           PERFORM CLEAR-OUT
           MOVE 5 TO SIG(1)
           CALL "rm_algebras_cd_norm" USING
               BY REFERENCE SIG(1) BY VALUE ONE-LEN
               BY REFERENCE ONE(1) BY VALUE TWO-LEN
               BY REFERENCE OUT(1) BY REFERENCE RM-DETAIL
               RETURNING RC
           PERFORM SPLIT-CODE
           IF KIND NOT = RM-INVALID-INPUT
               DISPLAY "errors: failed: signature value"
               MOVE 1 TO FAILED
           END-IF
           MOVE -1 TO SIG(1)

      *> A split function with a value that has no result gives a status.
           PERFORM CLEAR-OUT
           CALL "rm_algebras_split_polar" USING
               BY REFERENCE BAD-Z(1) BY REFERENCE OUT(1)
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC = RM-OK
               DISPLAY "errors: failed: split polar"
               MOVE 1 TO FAILED
           END-IF

      *> The version text ends with a 0 byte.
           CALL "rm_algebras_version" RETURNING VERSION-PTR
           SET ADDRESS OF VERSION-TXT TO VERSION-PTR
           MOVE SPACES TO VERSION-OUT
           UNSTRING VERSION-TXT DELIMITED BY LOW-VALUE INTO VERSION-OUT
           IF VERSION-OUT = SPACES
               DISPLAY "errors: failed: version"
               MOVE 1 TO FAILED
           END-IF

      *> The program goes on: a good call after the errors succeeds.
           PERFORM CLEAR-OUT
           CALL "rm_algebras_division_inverse" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE ONE(1) BY VALUE ELEM-LEN
               BY REFERENCE OUT(1) BY VALUE ELEM-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK OR OUT(1) NOT = 1
               DISPLAY "errors: failed: call after errors"
               MOVE 1 TO FAILED
           END-IF
           IF FAILED = 1
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "errors: ok"
           END-IF
           STOP RUN.

       CLEAR-OUT.
           MOVE LOW-VALUES TO RM-DETAIL
           MOVE 7 TO OUT(1) OUT(2) OUT(3) OUT(4).

       SPLIT-CODE.
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           MOVE SPACES TO FIELD-TXT
           UNSTRING RM-DETAIL-FIELD DELIMITED BY LOW-VALUE
               INTO FIELD-TXT.
