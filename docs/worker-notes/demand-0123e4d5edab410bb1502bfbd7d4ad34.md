Plan: fix python sdist gate step (patch path vendor missing in sdist); also check Go funlen/FractionInverse.
sdist: added ricemath-core path dep to python/pyo3/Cargo.toml so maturin copies vendor; checking go
Go tests+lint ok; sdist now holds vendor (maturin sdist verified). Done.
