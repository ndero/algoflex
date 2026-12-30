fn main() {
    let test_cases: Vec<((Vec<i32>,), Vec<i32>)> = vec![
        // No zeroes
        ((vec![1],), vec![1]),
        ((vec![-1],), vec![-1]),
        ((vec![1, 2, 3],), vec![1, 2, 3]),
        ((vec![-3, -2, -1],), vec![-3, -2, -1]),
        ((vec![1, -2, 3, -4],), vec![1, -2, 3, -4]),
        // Single zero
        ((vec![0],), vec![0]),
        ((vec![1, 0],), vec![1, 0]),
        ((vec![0, 1],), vec![1, 0]),
        ((vec![-1, 0],), vec![-1, 0]),
        ((vec![0, -1],), vec![-1, 0]),
        // Multiple zeroes
        ((vec![0, 0],), vec![0, 0]),
        ((vec![1, 0, 0],), vec![1, 0, 0]),
        ((vec![0, 0, 1],), vec![1, 0, 0]),
        ((vec![0, 1, 0],), vec![1, 0, 0]),
        ((vec![1, 0, 2, 0, 3],), vec![1, 2, 3, 0, 0]),
        // Zeroes interspersed
        ((vec![0, 1, 0, 2, 0, 3],), vec![1, 2, 3, 0, 0, 0]),
        ((vec![1, 0, 2, 0, 3, 0, 4],), vec![1, 2, 3, 4, 0, 0, 0]),
        ((vec![4, 0, 5, 0, 6, 0, 7],), vec![4, 5, 6, 7, 0, 0, 0]),
        (
            (vec![0, 1, 2, 0, 3, 4, 0, 5],),
            vec![1, 2, 3, 4, 5, 0, 0, 0],
        ),
        // Negative values
        ((vec![0, -1, 0, -2, 0, -3],), vec![-1, -2, -3, 0, 0, 0]),
        ((vec![-1, 0, -2, 0, -3],), vec![-1, -2, -3, 0, 0]),
        ((vec![0, -1, -2, 0, -3, -4],), vec![-1, -2, -3, -4, 0, 0]),
        // Duplicates and zeroes
        ((vec![1, 1, 0, 1],), vec![1, 1, 1, 0]),
        ((vec![0, 1, 1, 0, 1],), vec![1, 1, 1, 0, 0]),
        ((vec![2, 0, 2, 0, 2],), vec![2, 2, 2, 0, 0]),
        ((vec![0, 0, -1, -1, 0],), vec![-1, -1, 0, 0, 0]),
        // All zeroes
        ((vec![0, 0, 0, 0],), vec![0, 0, 0, 0]),
        ((vec![0i32; 10],), vec![0i32; 10]),
        // Large 32-bit boundary values
        ((vec![i32::MAX, 0, i32::MIN],), vec![i32::MAX, i32::MIN, 0]),
        // Larger mixed case
        (
            (vec![0, 1, 0, -1, 2, 0, -2, 3, 0, 4, 0],),
            vec![1, -1, 2, -2, 3, 4, 0, 0, 0, 0, 0],
        ),
    ];

    std::process::exit(run_tests!(&test_cases, |input| {
        let mut v = input.0.clone();
        move_zeroes(&mut v);
        v
    }));
}
