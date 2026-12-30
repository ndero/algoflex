fn main() {
    let test_cases: Vec<((Vec<i32>,), Vec<Vec<i32>>)> = vec![
        // Classic examples
        (
            (vec![-1, 0, 1, 2, -1, -4],),
            vec![vec![-1, -1, 2], vec![-1, 0, 1]],
        ),
        ((vec![0, 1, 1],), vec![]),
        ((vec![0, 0, 0],), vec![vec![0, 0, 0]]),
        // Minimum-length arrays
        ((vec![-1, 0, 1],), vec![vec![-1, 0, 1]]),
        ((vec![1, 2, -3],), vec![vec![-3, 1, 2]]),
        ((vec![1, 1, -2],), vec![vec![-2, 1, 1]]),
        ((vec![1, 1, 1],), vec![]),
        ((vec![-1, -1, -1],), vec![]),
        // Exactly one solution
        ((vec![-2, 0, 2],), vec![vec![-2, 0, 2]]),
        ((vec![-2, 1, 1],), vec![vec![-2, 1, 1]]),
        ((vec![-3, 1, 2],), vec![vec![-3, 1, 2]]),
        ((vec![-5, 2, 3],), vec![vec![-5, 2, 3]]),
        ((vec![-10, 1, 9],), vec![vec![-10, 1, 9]]),
        // No solution
        ((vec![1, 2, 3, 4, 5],), vec![]),
        ((vec![-5, -4, -3, -2, -1],), vec![]),
        ((vec![1, 1, 2, 2, 3, 3],), vec![]),
        ((vec![-10, -5, 1, 2, 3],), vec![vec![-5, 2, 3]]),
        // Multiple solutions
        (
            (vec![-2, -1, 0, 1, 2, 3],),
            vec![vec![-2, -1, 3], vec![-2, 0, 2], vec![-1, 0, 1]],
        ),
        (
            (vec![-4, -2, -1, 0, 1, 2, 3, 5],),
            vec![
                vec![-4, -1, 5],
                vec![-4, 1, 3],
                vec![-2, -1, 3],
                vec![-2, 0, 2],
                vec![-1, 0, 1],
            ],
        ),
        // All zeros
        ((vec![0, 0, 0, 0],), vec![vec![0, 0, 0]]),
        ((vec![0, 0, 0, 0, 0],), vec![vec![0, 0, 0]]),
        ((vec![0i32; 10],), vec![vec![0, 0, 0]]),
        // Duplicates
        ((vec![-2, -2, 0, 2, 2],), vec![vec![-2, 0, 2]]),
        ((vec![-2, -2, 1, 1, 2],), vec![vec![-2, 1, 1]]),
        // Repeated values that could generate duplicate triplets
        ((vec![-2, -2, -2, 1, 1, 1],), vec![vec![-2, 1, 1]]),
        ((vec![-1, -1, -1, 0, 1, 1, 1],), vec![vec![-1, 0, 1]]),
        ((vec![-1, -1, 0, 0, 1, 1],), vec![vec![-1, 0, 1]]),
        // Symmetric values
        (
            (vec![-3, -2, -1, 0, 1, 2, 3],),
            vec![
                vec![-3, 0, 3],
                vec![-3, 1, 2],
                vec![-2, -1, 3],
                vec![-2, 0, 2],
                vec![-1, 0, 1],
            ],
        ),
        (
            (vec![-4, -3, -2, -1, 0, 1, 2, 3, 4],),
            vec![
                vec![-4, 0, 4],
                vec![-4, 1, 3],
                vec![-3, -1, 4],
                vec![-3, 0, 3],
                vec![-3, 1, 2],
                vec![-2, -1, 3],
                vec![-2, 0, 2],
                vec![-1, 0, 1],
            ],
        ),
        // Large magnitude values
        ((vec![-100000, 0, 100000],), vec![vec![-100000, 0, 100000]]),
        (
            (vec![-100000, 50000, 50000],),
            vec![vec![-100000, 50000, 50000]],
        ),
        (
            (vec![-99999, 49999, 50000],),
            vec![vec![-99999, 49999, 50000]],
        ),
        // 100001 is outside constraints but tests arithmetic
        (
            (vec![-100000, -1, 100001],),
            vec![vec![-100000, -1, 100001]],
        ),
        // Boundary values without a solution
        ((vec![-100000, -99999, -99998],), vec![]),
        ((vec![99998, 99999, 100000],), vec![]),
        ((vec![-100000, 1, 1],), vec![]),
        ((vec![-1, -1, 100000],), vec![]),
        // Values near zero
        ((vec![-2, -1, 3],), vec![vec![-2, -1, 3]]),
        ((vec![-2, 0, 2],), vec![vec![-2, 0, 2]]),
        ((vec![-1, 0, 1],), vec![vec![-1, 0, 1]]),
        ((vec![-1, 1, 1],), vec![]),
        ((vec![-1, -1, 1],), vec![]),
        // Several zeros
        ((vec![-2, 0, 0, 0, 2],), vec![vec![-2, 0, 2], vec![0, 0, 0]]),
        ((vec![-3, 0, 0, 0, 3],), vec![vec![-3, 0, 3], vec![0, 0, 0]]),
        // Larger input with a known solution
        (
            ({
                let mut v = vec![0i32; 300];
                v[0] = -100000;
                v[299] = 100000;
                v
            },),
            vec![vec![-100000, 0, 100000], vec![0, 0, 0]],
        ),
        // Maximum-size input: all zeros
        ((vec![0i32; 3000],), vec![vec![0, 0, 0]]),
        // Maximum-size input: no possible triplet
        ((vec![1i32; 3000],), vec![]),
        // Maximum-size input: all negative
        ((vec![-1i32; 3000],), vec![]),
        // Maximum-size input: all positive
        ((vec![100000i32; 3000],), vec![]),
    ];

    std::process::exit(run_tests!(&test_cases, |input| three_sum(input.0.clone())));
}
