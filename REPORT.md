# Assignment 1: Desugaring loops in Eta

Formal Languages & Compilers, University of Trento

## 1. Objective

Adding `for` and `do/while` to the Eta compiler. The implementation separates parsing of loop syntax from construction of the equivalent core statements. Both loop forms are lowered to existing AST nodes before name resolution and type checking.

## 2. Implementation and modified files

The token.rs file already supports the for and do keywords.

In parser.rs, we added the functions that read both types of loops. For the for loop, we read the initialization, condition, update and body. For the do/while loop, we read the body and then the condition.

We created desugar.rs and added it to lib.rs. This file converts the new loops into regular while loops.

For the for loop, we put the initialization before the while loop and the update at the end of its body. We also used separate blocks to handle variable scopes correctly.

For the do/while loop, we put the body before the while loop and a copy of it inside the loop. This makes sure the body runs at least once. We changed ast.rs to allow us to copy statements.

We did not need to change the backend because it already supports regular while loops and blocks.

## 3. Testing

We added tests to check different loop conditions, incorrect syntax, variable scopes and the order in which statements are executed.

The project was successfully built and checked. A total of 173 tests passed, and two documentation tests were ignored.

We also created six example programs and ran them using `run_examples.sh`. All six returned their expected results: 120, 13, -1, 81, 60 and 74.

## 4. Lessons learned

We learned how to add new language features by using features that already exist in the compiler. We also learned more about parsing, variable scopes and how the AST works. One limitation is that if a loop body always returns, the compiler may reject it because the generated code after the return cannot be reached. Conditional returns, however, work correctly.