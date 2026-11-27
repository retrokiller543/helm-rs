use super::{Rules, glob_match};

/// Port of `TestIgnore` in Helm's `pkg/ignore/rules_test.go`; `dir` mirrors what the Go test
/// stats in its `testdata` directory.
#[test]
fn ignore_matches_helm_table() {
    let cases: &[(&str, &str, bool, bool)] = &[
        ("helm.txt", "helm.txt", false, true),
        ("helm.*", "helm.txt", false, true),
        ("helm.*", "rudder.txt", false, false),
        ("*.txt", "tiller.txt", false, true),
        ("*.txt", "cargo/a.txt", false, true),
        ("cargo/*.txt", "cargo/a.txt", false, true),
        ("cargo/*.*", "cargo/a.txt", false, true),
        ("cargo/*.txt", "mast/a.txt", false, false),
        ("ru[c-e]?er.txt", "rudder.txt", false, true),
        ("templates/.?*", "templates/.dotfile", false, true),
        (".*", ".", true, false),
        (".*", "./", true, false),
        (".*", ".joonix", false, true),
        (".*", "helm.txt", false, false),
        (".*", "", true, false),
        ("cargo/", "cargo", true, true),
        ("cargo/", "cargo/", true, true),
        ("cargo/", "mast/", true, false),
        ("helm.txt/", "helm.txt", false, false),
        ("!helm.txt", "helm.txt", false, false),
        ("!helm.txt", "tiller.txt", false, true),
        ("!*.txt", "cargo", true, true),
        ("!cargo/", "mast/", true, true),
        ("/a.txt", "a.txt", false, true),
        ("/a.txt", "cargo/a.txt", false, false),
        ("/cargo/a.txt", "cargo/a.txt", false, true),
    ];

    for (pattern, name, dir, expected) in cases {
        let rules = Rules::parse(pattern).expect("pattern parses");

        assert_eq!(
            rules.ignore(name, *dir),
            *expected,
            "pattern {pattern:?} name {name:?}"
        );
    }
}

#[test]
fn parse_skips_comments_and_blank_lines() {
    let rules = Rules::parse("#ignore\n\n\t#ignore\nfoo\nbar/*\nbaz/bar/foo.txt\n\none/more\n")
        .expect("parses");

    assert_eq!(rules.patterns.len(), 4);
    assert_eq!(rules.patterns[1].glob, "bar/*");
}

#[test]
fn parse_drops_a_leading_byte_order_mark() {
    let rules = Rules::parse("\u{feff}foo\n").expect("parses");

    assert!(rules.ignore("foo", false));
}

#[test]
fn parse_rejects_bad_rules() {
    for rule in ["foo/**/bar", "[z-", "a\\", "[]a]"] {
        assert!(Rules::parse(rule).is_err(), "rule {rule:?}");
    }
}

#[test]
fn defaults_ignore_template_dotfiles() {
    let mut rules = Rules::empty();

    rules.add_defaults();

    assert_eq!(rules.patterns.len(), 1);
    assert!(rules.ignore("templates/.hidden", false));
    assert!(!rules.ignore("templates/visible.yaml", false));
}

/// Cases from Go's `path/filepath` `match_test.go`.
#[test]
fn glob_match_follows_go() {
    let cases: &[(&str, &str, Result<bool, ()>)] = &[
        ("abc", "abc", Ok(true)),
        ("*", "abc", Ok(true)),
        ("*c", "abc", Ok(true)),
        ("a*", "a", Ok(true)),
        ("a*", "abc", Ok(true)),
        ("a*", "ab/c", Ok(false)),
        ("a*/b", "abc/b", Ok(true)),
        ("a*/b", "a/c/b", Ok(false)),
        ("a*b*c*d*e*/f", "axbxcxdxe/f", Ok(true)),
        ("a*b*c*d*e*/f", "axbxcxdxexxx/f", Ok(true)),
        ("a*b*c*d*e*/f", "axbxcxdxe/xxx/f", Ok(false)),
        ("a*b?c*x", "abxbbxdbxebxczzx", Ok(true)),
        ("a*b?c*x", "abxbbxdbxebxczzy", Ok(false)),
        ("ab[c]", "abc", Ok(true)),
        ("ab[b-d]", "abc", Ok(true)),
        ("ab[e-g]", "abc", Ok(false)),
        ("ab[^c]", "abc", Ok(false)),
        ("ab[^b-d]", "abc", Ok(false)),
        ("ab[^e-g]", "abc", Ok(true)),
        ("a\\*b", "a*b", Ok(true)),
        ("a\\*b", "ab", Ok(false)),
        ("a?b", "a☺b", Ok(true)),
        ("a?b", "a/b", Ok(false)),
        ("[\\]a]", "]", Ok(true)),
        ("[-]", "-", Err(())),
        ("[x-]", "x", Err(())),
        ("[x-]", "-", Err(())),
        ("[-x]", "x", Err(())),
        ("[a-b-c]", "a", Err(())),
        ("[", "a", Err(())),
        ("[^", "a", Err(())),
        ("[^bc", "a", Err(())),
        ("a[", "a", Err(())),
        ("a[", "ab", Err(())),
        ("a[", "x", Err(())),
        ("a/b[", "x", Err(())),
        ("*x", "xxx", Ok(true)),
        ("\\", "a", Err(())),
    ];

    for (pattern, name, expected) in cases {
        let got = glob_match(pattern, name).map_err(|_| ());

        assert_eq!(&got, expected, "pattern {pattern:?} name {name:?}");
    }
}
