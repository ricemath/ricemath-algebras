I will inspect the repository plan and the six named lint sites.
I will preserve public signatures and arithmetic order while removing suppressions.
I will shrink only the matching lint baseline entries and update the generator source hash if needed.
I will run focused checks and the declared project gate before handing back the work.
The five Go files have no suppression markers or baseline entries; direct Go lint verification is running. Ruff reproduces only S311 on the seeded oracle RNG; preserving its sequence rules out replacing it with nondeterministic security randomness.
