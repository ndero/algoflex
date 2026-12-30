fn main() {
    // Long inputs are built once and referenced as &str, so the fixture type
    // stays `((&str,), usize)` and no clones are needed in the closure.
    let long_a = "a".repeat(50_000);
    let long_alpha = "abcdefghijklmnopqrstuvwxyz".repeat(2_000);

    let test_cases: Vec<((&str,), usize)> = vec![
        // Empty / single character
        (("",), 0),
        (("a",), 1),
        ((" ",), 1),
        (("1",), 1),
        (("@",), 1),
        // Simple repetitions
        (("aa",), 1),
        (("aaa",), 1),
        (("aaaaa",), 1),
        (("ab",), 2),
        (("aba",), 2),
        (("abba",), 2),
        (("abcabcbb",), 3),
        (("bbbbb",), 1),
        (("pwwkew",), 3),
        // All unique
        (("abcdef",), 6),
        (("abcdefghijklmnopqrstuvwxyz",), 26),
        (("0123456789",), 10),
        (("!@#$%^&*()",), 10),
        // Spaces are valid characters
        (("a b",), 3),
        (("  ",), 1),
        (("a  b",), 2),
        (("abc def",), 7),
        (("a b c a",), 3),
        // Mixed letters, digits, symbols
        (("a1b2c3",), 6),
        (("a1a2",), 3),
        (("a!b@c#",), 6),
        (("a!a@b",), 4),
        (("Aa",), 2),
        (("A a",), 3),
        // Repetition occurring after a long unique substring
        (("abcdefga",), 7),
        (("abcdeafgh",), 8),
        (("dvdf",), 3),
        // Repeated pattern
        (("abcabcabc",), 3),
        (("abcdabc",), 4),
        // Long input
        ((long_a.as_str(),), 1),
        ((long_alpha.as_str(),), 26),
    ];

    std::process::exit(run_tests!(&test_cases, |input| longest_substring(input.0)));
}
