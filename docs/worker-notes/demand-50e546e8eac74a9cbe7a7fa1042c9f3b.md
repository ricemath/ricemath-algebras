# Worker notes ALGEBRAS-CPAN-PUBLISH-WORKFLOW

- Plan: add .github/workflows/cpan.yml (triggers v* and perl-v*, test job, publish job gated on tag push, MetaCPAN duplicate check).
- Update docs/perl.md ## Install with cpanm line and MetaCPAN link.
- Update README.md Perl install note.
- Add workflow check test in perl/t/00-dist.t (skip outside clone).
- Run tools/gate.sh; last line must be GATE GREEN.
