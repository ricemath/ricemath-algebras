Will inspect the retained Perl implementation and the repository rules.
Will resolve retained lint findings and reduce the change to the 400-line budget.
Will preserve error, scalar and fixture behavior, run focused Perl checks, then the project gate.
Focused tests and perlcritic already pass; reducing redundant vertical spacing to meet the line budget, then checking formatting and the gate.
Shortened POD and split bulky grouped assertions into direct edge checks; all original edge inputs remain covered. Full gate is running.
Focused Perl checks pass (63 assertions); gate stopped at staticcheck writing a read-only cache. Rerunning with writable temporary caches.
The temporary Go cache forced a standard-library rebuild that hit disk quota; preserving the preconfigured Go cache and redirecting only lint caches next.
Gate now passes Go checks and every Perl gate step, including syntax, POD, perlcritic, perltidy and 63 assertions; wrapper checks continue.
Wrapper checks reached MATLAB (3952 replay rows, zero differences), but archive creation hit temporary disk quota. Rerunning with TMPDIR under ignored target/.
