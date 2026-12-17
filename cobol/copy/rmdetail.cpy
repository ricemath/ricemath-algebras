      *> Struct RmAlgebrasErrorDetail of the C header (208 bytes). Pass it BY REFERENCE
      *> as the last argument. Set it to LOW-VALUES before a call.
       01  RM-DETAIL.
           05  RM-DETAIL-CODE           USAGE BINARY-LONG SIGNED.
           05  RM-DETAIL-SET            USAGE BINARY-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED-N     USAGE BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-FOUND-N        USAGE BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-INDEX-N        USAGE BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-EXPECTED-VAL   USAGE COMP-2.
           05  RM-DETAIL-FOUND-VAL      USAGE COMP-2.
           05  RM-DETAIL-FIELD          PIC X(32).
           05  RM-DETAIL-REASON         PIC X(128).
