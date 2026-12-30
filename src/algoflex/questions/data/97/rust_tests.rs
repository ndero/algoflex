fn main() {
    let test_cases: Vec<((Vec<i32>,), i32)> = vec![
        // --- Minimum size ---
        ((vec![1],), 2),
        ((vec![2],), 1),
        ((vec![0],), 1),
        ((vec![-1],), 1),
        ((vec![3],), 1),
        // --- Two elements ---
        ((vec![1, 2],), 3),
        ((vec![2, 1],), 3),
        ((vec![2, 3],), 1),
        ((vec![1, 3],), 2),
        ((vec![-1, 1],), 2),
        ((vec![0, 1],), 2),
        ((vec![0, 2],), 1),
        // --- Basic examples ---
        ((vec![1, 2, 0],), 3),
        ((vec![3, 4, -1, 1],), 2),
        ((vec![7, 8, 9, 11, 12],), 1),
        ((vec![1, 2, 3, 4, 5],), 6),
        ((vec![5, 4, 3, 2, 1],), 6),
        // --- Missing 1 ---
        ((vec![2, 3, 4, 5],), 1),
        ((vec![2, 2, 2],), 1),
        ((vec![0, 2, 3],), 1),
        ((vec![-5, -4, -3],), 1),
        ((vec![100, 101, 102],), 1),
        // --- Missing value in the middle ---
        ((vec![1, 3],), 2),
        ((vec![1, 2, 4],), 3),
        ((vec![1, 2, 3, 5],), 4),
        ((vec![1, 2, 3, 4, 6],), 5),
        ((vec![1, 2, 3, 4, 5, 7],), 6),
        // --- Duplicates ---
        ((vec![1, 1],), 2),
        ((vec![1, 1, 2],), 3),
        ((vec![1, 2, 2, 3],), 4),
        ((vec![3, 4, -1, 1, 1, 2],), 5),
        ((vec![1, 2, 2, 3, 3, 4],), 5),
        ((vec![1, 1, 1, 1, 1],), 2),
        // --- Zeros and negatives mixed with positives ---
        ((vec![0, -1, 1, 2],), 3),
        ((vec![-3, -2, -1, 0, 1],), 2),
        ((vec![-1, 0, 2, 3, 4],), 1),
        ((vec![-10, 1, 2, 3, 4],), 5),
        // --- Unordered / difficult arrangements ---
        ((vec![2, 5, 1, 4, 3],), 6),
        ((vec![4, 2, 1, 3, 6],), 5),
        ((vec![3, 1, 2, 5, 4, 7],), 6),
        // --- Very large / boundary integer values ---
        ((vec![2_147_483_647],), 1),
        ((vec![-2_147_483_648, 2_147_483_647, 1],), 2),
    ];

    std::process::exit(run_tests!(&test_cases, |input| {
        let mut v = input.0.clone();
        first_missing_positive(&mut v)
    }));
}
