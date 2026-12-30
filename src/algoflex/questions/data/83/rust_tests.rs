fn main() {
    // Builds an LSF (least-significant-first) linked list from a slice,
    // mirroring Python's `array_to_list`.
    fn to_list(vals: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &v in vals.iter().rev() {
            head = Some(Box::new(ListNode { val: v, next: head }));
        }
        head
    }

    // [8] + [9] * 99 + [1]  (result of 999...9 + 999...9 for 100-digit inputs)
    let nine_99s_8 = {
        let mut v = vec![8i32];
        v.extend(std::iter::repeat(9).take(99));
        v.push(1);
        v
    };

    let test_cases = vec![
        // Basic cases
        (
            (to_list(&[2, 4, 3]), to_list(&[5, 6, 4])),
            to_list(&[7, 0, 8]),
        ),
        ((to_list(&[0]), to_list(&[0])), to_list(&[0])),
        ((to_list(&[1]), to_list(&[2])), to_list(&[3])),
        ((to_list(&[5]), to_list(&[5])), to_list(&[0, 1])),
        ((to_list(&[9]), to_list(&[1])), to_list(&[0, 1])),
        // Single-digit numbers
        ((to_list(&[1]), to_list(&[1])), to_list(&[2])),
        ((to_list(&[4]), to_list(&[5])), to_list(&[9])),
        ((to_list(&[8]), to_list(&[1])), to_list(&[9])),
        ((to_list(&[9]), to_list(&[9])), to_list(&[8, 1])),
        // Carry propagation
        ((to_list(&[9, 9]), to_list(&[1])), to_list(&[0, 0, 1])),
        ((to_list(&[9, 9, 9]), to_list(&[1])), to_list(&[0, 0, 0, 1])),
        (
            (to_list(&[9, 9, 9, 9]), to_list(&[1])),
            to_list(&[0, 0, 0, 0, 1]),
        ),
        (
            (to_list(&[9, 9, 9, 9, 9]), to_list(&[1])),
            to_list(&[0, 0, 0, 0, 0, 1]),
        ),
        (
            (to_list(&[9, 9, 9]), to_list(&[9, 9, 9])),
            to_list(&[8, 9, 9, 1]),
        ),
        // Different lengths
        ((to_list(&[1]), to_list(&[9, 9])), to_list(&[0, 0, 1])),
        ((to_list(&[1]), to_list(&[9, 9, 9])), to_list(&[0, 0, 0, 1])),
        ((to_list(&[5]), to_list(&[5, 5])), to_list(&[0, 6])),
        ((to_list(&[2, 4]), to_list(&[5, 6, 4])), to_list(&[7, 0, 5])),
        ((to_list(&[2, 4, 3]), to_list(&[5])), to_list(&[7, 4, 3])),
        ((to_list(&[1, 2, 3]), to_list(&[9, 9])), to_list(&[0, 2, 4])),
        // One number is zero
        ((to_list(&[0]), to_list(&[1])), to_list(&[1])),
        ((to_list(&[0]), to_list(&[9])), to_list(&[9])),
        ((to_list(&[0]), to_list(&[1, 2, 3])), to_list(&[1, 2, 3])),
        ((to_list(&[1, 2, 3]), to_list(&[0])), to_list(&[1, 2, 3])),
        // Zeros inside the numbers
        ((to_list(&[0, 1]), to_list(&[0, 1])), to_list(&[0, 2])),
        (
            (to_list(&[0, 0, 1]), to_list(&[0, 0, 1])),
            to_list(&[0, 0, 2]),
        ),
        (
            (to_list(&[1, 0, 1]), to_list(&[9, 0, 9])),
            to_list(&[0, 1, 0, 1]),
        ),
        ((to_list(&[1, 0, 0]), to_list(&[9, 9])), to_list(&[0, 0, 1])),
        ((to_list(&[0, 0, 1]), to_list(&[9, 9])), to_list(&[9, 9, 1])),
        // Alternating digits
        (
            (to_list(&[1, 2, 1]), to_list(&[3, 4, 3])),
            to_list(&[4, 6, 4]),
        ),
        (
            (to_list(&[9, 0, 9]), to_list(&[1, 0, 1])),
            to_list(&[0, 1, 0, 1]),
        ),
        (
            (to_list(&[8, 1, 8]), to_list(&[2, 9, 2])),
            to_list(&[0, 1, 1, 1]),
        ),
        // Multiple carries but not all 9s
        (
            (to_list(&[5, 6, 7]), to_list(&[4, 5, 6])),
            to_list(&[9, 1, 4, 1]),
        ),
        (
            (to_list(&[7, 8, 9]), to_list(&[3, 2, 1])),
            to_list(&[0, 1, 1, 1]),
        ),
        (
            (to_list(&[9, 8, 7]), to_list(&[1, 2, 3])),
            to_list(&[0, 1, 1, 1]),
        ),
        (
            (to_list(&[6, 9, 9]), to_list(&[4, 0, 1])),
            to_list(&[0, 0, 1, 1]),
        ),
        // Same-length numbers
        ((to_list(&[1, 1]), to_list(&[2, 2])), to_list(&[3, 3])),
        ((to_list(&[1, 2]), to_list(&[3, 4])), to_list(&[4, 6])),
        (
            (to_list(&[4, 3, 2]), to_list(&[1, 2, 3])),
            to_list(&[5, 5, 5]),
        ),
        (
            (to_list(&[9, 8, 7]), to_list(&[1, 1, 1])),
            to_list(&[0, 0, 9]),
        ),
        (
            (to_list(&[5, 5, 5, 5]), to_list(&[4, 4, 4, 4])),
            to_list(&[9, 9, 9, 9]),
        ),
        // Larger numbers
        (
            (to_list(&[3, 4, 5, 6, 7]), to_list(&[7, 6, 5, 4, 3])),
            to_list(&[0, 1, 1, 1, 1, 1]),
        ),
        (
            (to_list(&[9, 8, 7, 6, 5, 4]), to_list(&[1, 2, 3, 4, 5, 6])),
            to_list(&[0, 1, 1, 1, 1, 1, 1]),
        ),
        // Maximum digit values
        (
            (to_list(&[9i32; 10]), to_list(&[9i32; 10])),
            to_list(&[8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 1]),
        ),
        // Maximum-length lists: all 1s
        (
            (to_list(&[1i32; 100]), to_list(&[1i32; 100])),
            to_list(&[2i32; 100]),
        ),
        // Maximum-length lists: 9s + 1
        (
            (to_list(&[9i32; 100]), to_list(&[1])),
            to_list(&{
                let mut v = vec![0i32; 100];
                v.push(1);
                v
            }),
        ),
        // Maximum-length lists: 1 + 999...999
        (
            (to_list(&[1]), to_list(&[9i32; 100])),
            to_list(&{
                let mut v = vec![0i32; 100];
                v.push(1);
                v
            }),
        ),
        // Maximum-length lists: all 9s
        (
            (to_list(&[9i32; 100]), to_list(&[9i32; 100])),
            to_list(&nine_99s_8),
        ),
        // Maximum-length lists with alternating digits
        (
            (
                to_list(&vec![1i32, 2].repeat(50)),
                to_list(&vec![3i32, 4].repeat(50)),
            ),
            to_list(&vec![4i32, 6].repeat(50)),
        ),
    ];

    std::process::exit(run_tests!(&test_cases, |input| {
        add_two_numbers(input.0.clone(), input.1.clone())
    }));
}
