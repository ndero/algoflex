fn main() {
    let test_cases = vec![
        // Minimum length
        ((vec![1],), vec![1, 1]),
        // Two elements
        ((vec![1, 2],), vec![1, 2, 1, 2]),
        // Three elements
        ((vec![1, 2, 3],), vec![1, 2, 3, 1, 2, 3]),
        // All elements the same
        ((vec![5, 5, 5, 5],), vec![5, 5, 5, 5, 5, 5, 5, 5]),
        // Repeated pattern
        ((vec![1, 2, 1, 2],), vec![1, 2, 1, 2, 1, 2, 1, 2]),
        // Already symmetric
        ((vec![1, 2, 3, 2, 1],), vec![1, 2, 3, 2, 1, 1, 2, 3, 2, 1]),
        // Minimum and maximum allowed values
        ((vec![1, 1000],), vec![1, 1000, 1, 1000]),
        // Maximum value repeated
        (
            (vec![1000, 1000, 1000],),
            vec![1000, 1000, 1000, 1000, 1000, 1000],
        ),
        // Mixed values
        (
            (vec![7, 42, 999, 13, 500],),
            vec![7, 42, 999, 13, 500, 7, 42, 999, 13, 500],
        ),
        // Increasing sequence
        (
            (vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10],),
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        ),
        // Decreasing sequence
        (
            (vec![10, 9, 8, 7, 6, 5, 4, 3, 2, 1],),
            vec![10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1],
        ),
        // Larger input
        (
            ((1..=100).collect::<Vec<i32>>(),),
            (1..=100).chain(1..=100).collect::<Vec<i32>>(),
        ),
        // Maximum length: all minimum values
        ((vec![1i32; 1000],), vec![1i32; 2000]),
        // Maximum length: all maximum values
        ((vec![1000i32; 1000],), vec![1000i32; 2000]),
        // Maximum length: mixed values
        (
            ((0..1000).map(|i| i % 1000 + 1).collect::<Vec<i32>>(),),
            (0..1000)
                .map(|i| i % 1000 + 1)
                .chain((0..1000).map(|i| i % 1000 + 1))
                .collect::<Vec<i32>>(),
        ),
    ];

    std::process::exit(run_tests!(&test_cases, |input| concatenate(&input.0)));
}
