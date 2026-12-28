Plan: write tools/gen_php.py (headers -> declarations.h, wrappers, page table), php/gate.sh, tests, README. Mirror csharp/java approach.
- 2026-12-28T02:10:13Z launcher: no commit for 61 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-5a84b5eb69d64694b3cd93aaa53fbe20.md.
- 2026-12-28T02:11:16Z launcher: no commit for 61 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-5a84b5eb69d64694b3cd93aaa53fbe20.md.
turn15: headers read (168 fns, ratio=int128 not in FFI). writing tools/gen_php.py then php/src runtime, gate.sh, tests, README
turn23: gen_php.py + php/src runtime written, lib built; next tests, gate.sh, README
turn30: tests coverage/replay/calls/errors/loader written & mostly passing; next page.php test, gate.sh, README, ruff
turn34: README generated, check_pages passes; next page.php, gate.sh, ruff, lints
turn37: php/gate.sh green; fixing ruff findings in gen_php.py, then lints/commit
turn43: all focused checks pass (gen --check, php/gate.sh, check_pages, check_lints, check_user_text, ruff). committing.
