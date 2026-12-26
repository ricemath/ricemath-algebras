# Methods of src/signature.rs

A `Signature` holds up to `MAX_LEVELS` (6) gammas `g_k` in {-1, 0, 1}, one for each doubling of the Cayley-Dickson construction, and the number of doublings.

## Signature::new

**What it calculates:** the signature of the gammas `g_1, ..., g_m`.

**Steps the code does:** more than 6 values give InvalidInput (`gammas`); a value outside -1, 0, 1 gives InvalidInput (`gammas`); the values are copied into a 6-slot array padded with 0; the length is the number of levels.

**Range and errors:** 0 to 6 values, each -1, 0 or 1.

**Definition:** a signature is the list of its gammas and its length; no formula is used.

## Signature::standard

**What it calculates:** the signature of `levels` doublings with every gamma -1.

**Steps the code does:** `levels` above 6 gives InvalidInput (`levels`); the first `levels` slots are set to -1, the others stay 0.

**Range and errors:** `levels` in 0 to 6.

**Definition:** the standard signature has `g_k = -1` for each level by definition.

## Signature::gammas

**What it calculates:** the gammas of the active levels.

**Steps the code does:** returns the first `levels` slots as a slice (an empty slice if the slice cannot be taken).

**Range and errors:** no error.

**Definition:** the accessor returns the stored gammas.

## Signature::levels

**What it calculates:** the number of doublings.

**Steps the code does:** returns the stored count.

**Range and errors:** 0 to 6; no error.

**Definition:** the accessor returns the stored count.

## Signature::dim

**What it calculates:** the number of coefficients of an element, `2^levels`.

**Steps the code does:** the shift `1 << levels`.

**Range and errors:** 1 to 64; no error.

**Definition:** each doubling doubles the dimension, so the dimension is `2^levels` by construction.
