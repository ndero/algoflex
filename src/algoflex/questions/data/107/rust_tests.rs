fn main() {
    // Converts a slice of 9 row strings into the 9x9 board representation.
    fn make_board(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    // The six expected solutions, built once and borrowed as needed.
    let solution_1 = make_board(&[
        "534678912",
        "672195348",
        "198342567",
        "859761423",
        "426853791",
        "713924856",
        "961537284",
        "287419635",
        "345286179",
    ]);
    let solution_2 = make_board(&[
        "673852941",
        "281349657",
        "945761238",
        "856923174",
        "412675893",
        "397184526",
        "134598762",
        "729416385",
        "568237419",
    ]);
    let solution_3 = make_board(&[
        "137586429",
        "264971853",
        "589243176",
        "842719365",
        "795638214",
        "316452798",
        "671394582",
        "428165937",
        "953827641",
    ]);
    let solution_4 = make_board(&[
        "738945162",
        "695271438",
        "241368597",
        "976513824",
        "412897356",
        "853624971",
        "324789615",
        "587136249",
        "169452783",
    ]);
    let solution_5 = make_board(&[
        "962481735",
        "451327689",
        "873956124",
        "786219543",
        "124563978",
        "539748261",
        "648192357",
        "315674892",
        "297835416",
    ]);
    let solution_6 = make_board(&[
        "954268173",
        "873415296",
        "126739485",
        "637182549",
        "592674831",
        "418953762",
        "389541627",
        "265897314",
        "741326958",
    ]);

    let test_cases: Vec<((Vec<Vec<char>>,), Vec<Vec<char>>)> = vec![
        // Already solved board
        ((solution_1.clone(),), solution_1.clone()),
        // Only one empty cell (row 0, col 2 — the "4" in SOLUTION_1)
        (
            ({
                let mut b = solution_1.clone();
                b[0][2] = '.';
                b
            },),
            solution_1.clone(),
        ),
        // Classic example from the problem (30 given cells)
        (
            (make_board(&[
                "53..7....",
                "6..195...",
                ".98....6.",
                "8...6...3",
                "4..8.3..1",
                "7...2...6",
                ".6....28.",
                "...419..5",
                "....8..79",
            ]),),
            solution_1,
        ),
        // Easy puzzle (45 given cells)
        (
            (make_board(&[
                "6.3.5.941",
                "..1...657",
                "..5...23.",
                "85692.1..",
                "....7589.",
                "3.7184526",
                "1.45..76.",
                "72.41....",
                "5...374.9",
            ]),),
            solution_2,
        ),
        // Medium puzzle (35 given cells)
        (
            (make_board(&[
                "1.7.8....",
                "2.4.718.3",
                "5.92..1.6",
                "...7193..",
                "...6...1.",
                "3....2.9.",
                ".....458.",
                "42.1...3.",
                "9.3.27..1",
            ]),),
            solution_3,
        ),
        // Hard puzzle (30 given cells)
        (
            (make_board(&[
                "7.8.....2",
                "..52....8",
                "24.3685.7",
                ".....3..4",
                ".1....3..",
                ".53..49..",
                ".2..8..1.",
                "...1.....",
                ".6.45.7.3",
            ]),),
            solution_4,
        ),
        // Very hard puzzle (26 given cells)
        (
            (make_board(&[
                ".......3.",
                "4.132.6..",
                "87.......",
                "7...195.3",
                ".24....78",
                "..97..26.",
                "....9.3..",
                ".....4...",
                ".9...5...",
            ]),),
            solution_5,
        ),
        // Extremely sparse puzzle (24 given cells)
        (
            (make_board(&[
                "..4.68.7.",
                "..34....6",
                ".....9..5",
                "....8..4.",
                "5.2....31",
                ".1.9.....",
                ".8.5416..",
                ".6.......",
                "..1......",
            ]),),
            solution_6,
        ),
    ];

    std::process::exit(run_tests!(&test_cases, |input| {
        let mut board = input.0.clone();
        solve_sudoku(&mut board);
        board
    }));
}
