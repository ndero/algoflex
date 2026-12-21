### Sudoku Solver

Given a **9 × 9 Sudoku board**, fill the empty cells (`.`) so that the completed board satisfies all Sudoku rules.

A valid Sudoku board must satisfy the following rules:

1. Each **row** must contain the digits `1` through `9` exactly once.
2. Each **column** must contain the digits `1` through `9` exactly once.
3. Each of the nine **3 × 3 sub-boxes** must contain the digits `1` through `9` exactly once.

The board contains empty cells represented by `.`. You must fill all empty cells while preserving the digits already present on the board.

Return the completed board.

You are guaranteed that the input board is valid and has **exactly one solution**.

**Example 1**

- **Input:**
  ```python
  board = [
      ["5", "3", ".", ".", "7", ".", ".", ".", "."],
      ["6", ".", ".", "1", "9", "5", ".", ".", "."],
      [".", "9", "8", ".", ".", ".", ".", "6", "."],
      ["8", ".", ".", ".", "6", ".", ".", ".", "3"],
      ["4", ".", ".", "8", ".", "3", ".", ".", "1"],
      ["7", ".", ".", ".", "2", ".", ".", ".", "6"],
      [".", "6", ".", ".", ".", ".", "2", "8", "."],
      [".", ".", ".", "4", "1", "9", ".", ".", "5"],
      [".", ".", ".", ".", "8", ".", ".", "7", "9"],
  ]
  ```

- **Output:**
  ```python
  [
      ["5", "3", "4", "6", "7", "8", "9", "1", "2"],
      ["6", "7", "2", "1", "9", "5", "3", "4", "8"],
      ["1", "9", "8", "3", "4", "2", "5", "6", "7"],
      ["8", "5", "9", "7", "6", "1", "4", "2", "3"],
      ["4", "2", "6", "8", "5", "3", "7", "9", "1"],
      ["7", "1", "3", "9", "2", "4", "8", "5", "6"],
      ["9", "6", "1", "5", "3", "7", "2", "8", "4"],
      ["2", "8", "7", "4", "1", "9", "6", "3", "5"],
      ["3", "4", "5", "2", "8", "6", "1", "7", "9"],
  ]
  ```

- **How:** Each empty cell is filled with a digit that does not already appear in its row, column, or corresponding 3 × 3 sub-box. The completed board satisfies all three Sudoku rules.

**Constraints**

- `board.length == 9`
- `board[i].length == 9`
- Each cell contains either a digit from `"1"` to `"9"` or `"."`.
- The initial board is valid: no row, column, or 3 × 3 sub-box contains duplicate non-empty digits.
- The board has **exactly one valid solution**.