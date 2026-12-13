p = 'tests/doc_examples.rs'
s = open(p).read()
s = s.replace('assert_eq!(readme.matches(&format!("| `{name}` | ")).count(), 1);',
              'assert_eq!(readme.matches(&format!("| [`{name}`](#{name}) | ")).count(), 1);')
s = s.replace("    assert_eq!(count, 1);\n}", "    assert_eq!(count, readme_examples::EXAMPLES.len());\n}", 1)
s = s.replace('''            let (link, _) = tail.split_once(')').ok_or("unclosed link")?;
''', '''            let (link, _) = tail.split_once(')').ok_or("unclosed link")?;
            if link.starts_with("https://") {
                // Absolute links point to the public repository or to other public pages.
                assert!(!link.contains(' '), "{link}");
                continue;
            }
''', 1)
s = s.replace('split("](docs/guide/")',
              'split("](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/")')
open(p, 'w').write(s)
