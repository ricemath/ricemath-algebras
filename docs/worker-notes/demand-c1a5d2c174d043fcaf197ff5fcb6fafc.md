Continue retained C# language-gap implementation; resolve the README review finding.
Read repository rules and inspect the current coverage and documentation checks.
Keep existing functions and tests; change only what focused validation requires.
Run focused gate steps; the factory runs the full gate after this session.
Reproduced the page-check failure: the C# template uses outdated language links. Updated the source template to match the current navigation; regenerating README next.
The page check and its self-test now pass; the language checker confirms no C# gaps. C# build, format, and replay tests are running.
README regeneration and page validation pass. The first mw-test invocation rejected duplicate offline flags; reran with the configured command and exact-number feature.
mw-test passed all seven plain-API and language-parity tests. C# gap comparison confirms 22 removed and no additions; C# format and replay remain in progress.
Completed: repaired the C# navigation source and regenerated README. Page check and self-test, language coverage, seven mw-test tests, and csharp/check.sh (build, format, replay) all pass. Full gate is reserved for the factory by the session rules.
