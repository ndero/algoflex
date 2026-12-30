fn main() {
    let test_cases: Vec<((Vec<i32>, Vec<i32>), f64)> = vec![
        // Minimum total length
        ((vec![1], vec![]), 1.0),
        ((vec![], vec![1]), 1.0),
        ((vec![0], vec![]), 0.0),
        ((vec![], vec![0]), 0.0),
        ((vec![-1], vec![]), -1.0),
        ((vec![], vec![-1]), -1.0),
        // One element in each array
        ((vec![1], vec![2]), 1.5),
        ((vec![1], vec![3]), 2.0),
        ((vec![-1], vec![1]), 0.0),
        ((vec![-5], vec![5]), 0.0),
        ((vec![-10], vec![-5]), -7.5),
        ((vec![100], vec![200]), 150.0),
        // Odd total length
        ((vec![1, 3], vec![2]), 2.0),
        ((vec![1], vec![2, 3]), 2.0),
        ((vec![1, 2], vec![3, 4, 5]), 3.0),
        ((vec![1, 2, 3], vec![4, 5]), 3.0),
        ((vec![1, 2, 3], vec![4]), 2.5),
        // Even total length
        ((vec![1, 2], vec![3, 4]), 2.5),
        ((vec![1, 3], vec![2, 4]), 2.5),
        ((vec![1, 2, 3, 4], vec![5, 6]), 3.5),
        ((vec![1, 2], vec![3, 4, 5, 6]), 3.5),
        // Empty first array
        ((vec![], vec![1, 2]), 1.5),
        ((vec![], vec![1, 2, 3]), 2.0),
        ((vec![], vec![1, 2, 3, 4]), 2.5),
        ((vec![], vec![-5, -4, -3]), -4.0),
        ((vec![], vec![1, 1, 1, 1]), 1.0),
        // Empty second array
        ((vec![1, 2], vec![]), 1.5),
        ((vec![1, 2, 3], vec![]), 2.0),
        ((vec![1, 2, 3, 4], vec![]), 2.5),
        ((vec![-5, -4, -3], vec![]), -4.0),
        ((vec![1, 1, 1, 1], vec![]), 1.0),
        // Duplicate values
        ((vec![1, 1], vec![1, 1]), 1.0),
        ((vec![1, 1, 1], vec![1, 1]), 1.0),
        ((vec![0, 0], vec![0, 0, 0]), 0.0),
        ((vec![1, 2, 2], vec![2, 2, 3]), 2.0),
        ((vec![1, 1, 2], vec![2, 2, 3]), 2.0),
        ((vec![-1, -1], vec![-1, 0, 0]), -1.0),
        // Identical arrays
        ((vec![1, 2, 3], vec![1, 2, 3]), 2.0),
        ((vec![1, 2, 3, 4], vec![1, 2, 3, 4]), 2.5),
        ((vec![-3, -2, -1], vec![-3, -2, -1]), -2.0),
        ((vec![-4, -3, -2, -1], vec![-4, -3, -2, -1]), -2.5),
        // Disjoint ranges: arr1 entirely before arr2
        ((vec![1, 2, 3], vec![10, 11, 12]), 6.5),
        ((vec![1, 2], vec![10, 11, 12]), 10.0),
        ((vec![1, 2, 3, 4], vec![10, 11]), 3.5),
        ((vec![-10, -9, -8], vec![1, 2, 3]), -3.5),
        // Disjoint ranges: arr2 entirely before arr1
        ((vec![10, 11, 12], vec![1, 2, 3]), 6.5),
        ((vec![10, 11, 12], vec![1, 2]), 10.0),
        ((vec![10, 11], vec![1, 2, 3, 4]), 3.5),
        ((vec![1, 2, 3], vec![-10, -9, -8]), -3.5),
        // Interleaved arrays
        ((vec![1, 3, 5], vec![2, 4, 6]), 3.5),
        ((vec![2, 4, 6], vec![1, 3, 5]), 3.5),
        ((vec![1, 4, 7], vec![2, 3, 5, 6]), 4.0),
        ((vec![2, 5, 8], vec![1, 4, 7]), 4.5),
        ((vec![-5, -2, 3], vec![-4, 0, 2]), -1.0),
        // Negative and positive values
        ((vec![-3, -1], vec![1, 3]), 0.0),
        ((vec![-5, -3, -1], vec![1, 3, 5]), 0.0),
        ((vec![-10, -5], vec![0, 5, 10]), 0.0),
        ((vec![-100, -50, -1], vec![1, 50, 100]), 0.0),
        // Zero
        ((vec![0], vec![1, 2]), 1.0),
        ((vec![-1, 0], vec![1]), 0.0),
        ((vec![-2, -1], vec![0, 1]), -0.5),
        ((vec![-1, 0, 1], vec![0]), 0.0),
        // Unequal lengths
        ((vec![1], vec![2, 3, 4, 5, 6]), 3.5),
        ((vec![1, 2, 3], vec![4, 5, 6, 7, 8]), 4.5),
        ((vec![1, 2, 3, 4, 5], vec![6]), 3.5),
        ((vec![1, 2, 3, 4, 5, 6], vec![7]), 4.0),
        // Values around the middle
        ((vec![1, 2, 100], vec![3, 4, 5]), 3.5),
        ((vec![1, 100], vec![2, 3, 4]), 3.0),
        ((vec![1, 2, 100, 101], vec![3, 4]), 3.5),
        ((vec![-100, -1, 0], vec![1, 2, 100]), 0.5),
        // Large values near constraints
        ((vec![-1_000_000], vec![1_000_000]), 0.0),
        ((vec![-1_000_000, 0], vec![1_000_000]), 0.0),
        ((vec![-1_000_000, 1_000_000], vec![0]), 0.0),
        ((vec![-1_000_000, -999_999], vec![999_999, 1_000_000]), 0.0),
        ((vec![-1_000_000, -999_998], vec![999_998, 1_000_000]), 0.0),
        // Boundary values with same signs
        ((vec![-1_000_000, -999_999], vec![-999_998]), -999_999.0),
        ((vec![999_998], vec![999_999, 1_000_000]), 999_999.0),
        (
            (vec![-1_000_000, -999_999], vec![-999_998, -999_997]),
            -999_998.5,
        ),
        (
            (vec![999_997, 999_998], vec![999_999, 1_000_000]),
            999_998.5,
        ),
        // Negative even-length medians
        ((vec![-5, -4], vec![-3, -2]), -3.5),
        ((vec![-10, -8, -6], vec![-4, -2]), -6.0),
        ((vec![-9, -7], vec![-5, -3, -1]), -5.0),
        // Fractional medians
        ((vec![1], vec![2]), 1.5),
        ((vec![1, 2], vec![3, 4]), 2.5),
        ((vec![1, 2, 3, 4], vec![5, 6, 7, 8]), 4.5),
        ((vec![-4, -3], vec![-2, -1]), -2.5),
        ((vec![-3, -2, -1], vec![0]), -1.5),
        // Arrays where the median is at an array boundary
        ((vec![1, 2, 3], vec![4, 100]), 3.0),
        ((vec![1, 100], vec![2, 3, 4]), 3.0),
        ((vec![1, 2, 3, 100], vec![4]), 3.0),
        ((vec![1], vec![2, 3, 100]), 2.5),
        // Larger generated cases
        (
            (
                (0..100).collect::<Vec<i32>>(),
                (100..200).collect::<Vec<i32>>(),
            ),
            99.5,
        ),
        (
            (
                (0..100).collect::<Vec<i32>>(),
                (100..=200).collect::<Vec<i32>>(),
            ),
            100.0,
        ),
        (
            (
                (0..1000).collect::<Vec<i32>>(),
                (1000..2000).collect::<Vec<i32>>(),
            ),
            999.5,
        ),
        (
            (
                (0..1000).collect::<Vec<i32>>(),
                (1000..=2000).collect::<Vec<i32>>(),
            ),
            1000.0,
        ),
        // Maximum total length: 2000 elements
        (
            (
                (0..1000).collect::<Vec<i32>>(),
                (1000..2000).collect::<Vec<i32>>(),
            ),
            999.5,
        ),
        // Maximum total length, all duplicates
        ((vec![7i32; 1000], vec![7i32; 1000]), 7.0),
        // Maximum total length, negative values
        (
            (
                (-1000..=-1).collect::<Vec<i32>>(),
                (-2000..=-1001).collect::<Vec<i32>>(),
            ),
            -1000.5,
        ),
        // Maximum total length, extreme values
        ((vec![-1_000_000i32; 1000], vec![1_000_000i32; 1000]), 0.0),
    ];

    std::process::exit(run_tests!(&test_cases, |input| median(&input.0, &input.1)));
}
