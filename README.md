# Assignment 1: Loops in Eta

This assignment adds two new types of loops to Eta: `for` and `do/while`. Both loops are converted into regular `while` loops and blocks so that the compiler can handle them using features that already exist.

## Loop Syntax

### For Loop

```eta
for i: int = 0; i < n; i = i + 1 {
    total = total + i
}
```

The for loop has three parts:

- Initialization: runs once at the beginning.
- Condition: checked before every iteration.
- Update: runs after each iteration.

The three parts are optional, but the two semicolons must still be included. If there is no condition then it will be treated as true. Variables declared in the initialization can only be used inside the loop.

### Do/While Loop

```eta
do {
    n = n - 1
} while (n > 0)
```

The do/while loop runs the body at least once before checking the condition. If the condition is true, it continues running.

Both types of loops require a Boolean condition.

## How to Build and Run

Make sure Rust and Cargo are installed. Bash is also needed to run the example script. On Windows, Git Bash can be used.

To build the project:

```bash
cargo build --workspace
```

To run all six examples:

```bash
bash ./run_examples.sh
```

The script runs each example and checks whether the result matches the expected value.

To run an example separately:

```bash
cargo run -p rwetac -- examples/01_factorial.eta
cargo run -p runtime -- examples/01_factorial.wat
```

Replace `01_factorial` with the name of the example you want to run.

## Examples

Six example programs are included to test the new loops.

| Example | Description | Expected result |
|---|---|---:|
| 01_factorial | Calculates the factorial of 5 | 120 |
| 02_digit_count | Counts digits in a range of numbers | 13 |
| 03_array_maximum | Finds the largest number in an array | -1 |
| 04_integer_power | Calculates 3 to the power of 4 | 81 |
| 05_nested_loops | Tests loops inside other loops | 60 |
| 06_loop_boundaries | Tests different loop conditions and variable scopes | 74 |

## Testing

To check the project and run the tests:

```bash
cargo check --workspace
cargo test --workspace
```

A total of 173 tests passed, two documentation tests were ignored, and all six examples produced the expected results.

## Project Structure

| File or Folder | Description |
|---|---|
| `token.rs` | Contains the keywords for the new loops. |
| `parser.rs` | Handles the syntax of the new loops. |
| `desugar.rs` | Converts the new loops into existing statements. |
| `ast.rs` | Defines the structure of the statements. |
| `rwetac/tests/` | Contains compiler tests. |
| `runtime/` | Used to run the compiled programs. |
| `examples/` | Contains the six example programs. |
| `run_examples.sh` | Runs and checks all six examples. |
| `A1.md` | Assignment instructions. |
| `REPORT.md` / `REPORT.pdf` | Assignment report. |