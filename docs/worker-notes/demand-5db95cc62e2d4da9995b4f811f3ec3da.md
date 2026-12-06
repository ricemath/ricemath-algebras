I will continue the existing Perl scalar/error implementation and resolve the retained gate findings.
I will inspect repository rules and the affected Perl modules before making narrow changes.
I will preserve the existing acceptance tests, run focused Perl checks, and finish with tools/gate.sh.
Changes will remain in the authorized Perl files apart from this required worker note.
Reproduced the review failures while all 55 Perl assertions passed; fixed argument unpacking, inheritance, filehandle lifetime and final return, then perltidy and perlcritic passed. Focused prove passed again; next run the full gate.
