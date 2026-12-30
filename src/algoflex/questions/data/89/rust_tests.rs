fn main() {
    let test_cases: Vec<((Vec<i32>,), Vec<i32>)> = vec![
        // Basic cases
        ((vec![1],), vec![1]),
        ((vec![1, 1],), vec![1]),
        ((vec![1, 2],), vec![1, 2]),
        ((vec![1, 2, 3],), vec![1, 2, 3]),
        ((vec![1, 1, 2],), vec![1, 2]),
        // All duplicates
        ((vec![1, 1, 1],), vec![1]),
        ((vec![5, 5, 5, 5, 5],), vec![5]),
        ((vec![0, 0, 0, 0],), vec![0]),
        ((vec![-1, -1, -1],), vec![-1]),
        // Multiple duplicate groups
        ((vec![1, 1, 2, 2, 3, 3],), vec![1, 2, 3]),
        ((vec![1, 1, 1, 2, 2, 3],), vec![1, 2, 3]),
        ((vec![1, 2, 2, 2, 3, 3, 4],), vec![1, 2, 3, 4]),
        ((vec![1, 1, 2, 3, 3, 3, 4, 4],), vec![1, 2, 3, 4]),
        // Negative values
        ((vec![-3, -3, -2, -1, -1, 0],), vec![-3, -2, -1, 0]),
        ((vec![-5, -5, -4, -4, -4, -3],), vec![-5, -4, -3]),
        ((vec![-3, -2, -2, -1, 0, 0, 1],), vec![-3, -2, -1, 0, 1]),
        // Mixture of negative, zero, and positive
        ((vec![-2, -2, -1, 0, 1, 1, 2],), vec![-2, -1, 0, 1, 2]),
        ((vec![-5, -5, 0, 0, 5, 5],), vec![-5, 0, 5]),
        (
            (vec![-100, -100, -99, 0, 99, 100, 100],),
            vec![-100, -99, 0, 99, 100],
        ),
        // Boundary values from constraints
        ((vec![-100, -100, -99],), vec![-100, -99]),
        ((vec![99, 100, 100],), vec![99, 100]),
        ((vec![-100, -100, 100, 100],), vec![-100, 100]),
        (
            (vec![-100, -99, -98, 98, 99, 100],),
            vec![-100, -99, -98, 98, 99, 100],
        ),
        // Already unique
        (
            (vec![-3, -2, -1, 0, 1, 2, 3],),
            vec![-3, -2, -1, 0, 1, 2, 3],
        ),
        ((vec![-100, -50, 0, 50, 100],), vec![-100, -50, 0, 50, 100]),
        // Long duplicate runs
        ((vec![1i32; 10],), vec![1]),
        (
            ([vec![1i32; 5], vec![2i32; 5], vec![3i32; 5]].concat(),),
            vec![1, 2, 3],
        ),
        (
            ([
                vec![-2i32; 10],
                vec![-1i32; 3],
                vec![0i32; 7],
                vec![1i32; 4],
            ]
            .concat(),),
            vec![-2, -1, 0, 1],
        ),
        // Larger variety
        (
            (vec![1, 1, 1, 2, 3, 3, 4, 5, 5, 5, 6],),
            vec![1, 2, 3, 4, 5, 6],
        ),
        (
            (vec![-10, -10, -10, -5, -5, 0, 0, 0, 1, 2, 2, 10],),
            vec![-10, -5, 0, 1, 2, 10],
        ),
        // Maximum-ish distinct range allowed by value constraints
        (
            ((-100..=100).collect::<Vec<i32>>(),),
            (-100..=100).collect::<Vec<i32>>(),
        ),
    ];

    std::process::exit(run_tests!(&test_cases, |input| {
        let mut v = input.0.clone();
        let k = remove_duplicates(&mut v);
        v[..k].to_vec()
    }));
}
