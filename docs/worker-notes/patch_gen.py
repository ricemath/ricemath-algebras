p = 'docs/worker-notes/gen_readme.py'
s = open(p).read()


def rep(a, b):
    global s
    assert a in s, a
    s = s.replace(a, b)


rep("1.5707963267948966, 0.0, 0.0]; // pi/2 along i", "core::f64::consts::FRAC_PI_2, 0.0, 0.0]; // pi/2 along i")
rep("split_from_polar(1.7320508075688772_f64, 0.5)", "split_from_polar(3.0_f64.sqrt(), 0.5)")
rep('''    return [f"use ricemath_algebras::{{{imports}}};"] + body + ["Ok(())"]''',
    '''    return [f"use ricemath_algebras::{{{imports}}};"] + body + (["Ok(())"] if fallible(name) else [])


def fallible(name):
    return any("?" in line for line in E[name][1])''')
rep('''        out.append(f"fn ex_{n}() -> Result<(), Error> {{")''',
    '''        out.append(f"fn ex_{n}() -> Result<(), Error> {{" if fallible(n) else f"fn ex_{n}() {{")''')
rep('''ex_{n}().unwrap();')''', '''ex_{n}(){UNW[fallible(n)]};')''')
rep('''def runner():''', '''UNW = {True: ".unwrap()", False: ""}


def runner():''')
rep('''        t.append(f"    fn ex_{n}() -> Result<(), Error> {{")''',
    '''        t.append(f"    fn ex_{n}() -> Result<(), Error> {{" if fallible(n) else f"    fn ex_{n}() {{")''')
rep('''        t.append(f'        ("{n}", ex_{n}),')''',
    '''        t.append(f'        ("{n}", ex_{n}),' if fallible(n) else f'        ("{n}", || {{ ex_{n}(); Ok(()) }}),')''')
rep('''("quick_start_2", QS2, ["main();", "Ok(())"])''', '''("quick_start_2", QS2, [])''')
rep('''        t += ["        pub(super) fn run() -> Result<(), ricemath_algebras::Error> {"] + ["            " + x for x in tail] + ["        }", "    }", ""]''',
    '''        if tail:
            t += ["        pub(super) fn run() -> Result<(), ricemath_algebras::Error> {"] + ["            " + x for x in tail] + ["        }", "    }", ""]
        else:
            t += ["        pub(super) fn run() {", "            main();", "        }", "    }", ""]''')
rep('''    t.append('        ("quick_start_2", quick_start_2::run),')''',
    '''    t.append('        ("quick_start_2", || { quick_start_2::run(); Ok(()) }),')''')
open(p, 'w').write(s)
