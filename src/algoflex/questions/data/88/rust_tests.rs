fn main() {
    let test_cases: Vec<((i32,), i32)> = vec![
        // Zero / single digit
        ((0,), 0),
        ((1,), 1),
        ((-1,), -1),
        ((5,), 5),
        ((-9,), -9),
        // Basic positive integers
        ((12,), 21),
        ((123,), 321),
        ((1234,), 4321),
        ((100,), 1),
        ((120,), 21),
        // Basic negative integers
        ((-12,), -21),
        ((-123,), -321),
        ((-1234,), -4321),
        ((-100,), -1),
        ((-120,), -21),
        // Repeated digits
        ((11,), 11),
        ((111,), 111),
        ((1221,), 1221),
        ((1001,), 1001),
        ((12321,), 12321),
        // Zeros in the middle / trailing zeros
        ((10,), 1),
        ((101,), 101),
        ((1000,), 1),
        ((10500,), 501),
        ((-10500,), -501),
        // Larger values
        ((123_456_789,), 987_654_321),
        ((-123_456_789,), -987_654_321),
        ((1_534_236_469,), 0),  // reversed value overflows i32
        ((-1_534_236_469,), 0), // reversed value overflows i32
        // 32-bit boundaries
        ((i32::MAX,), 0), // reversed value overflows
        ((i32::MIN,), 0), // reversed value overflows
    ];

    std::process::exit(run_tests!(&test_cases, |input| reverse_integer(input.0)));
}
