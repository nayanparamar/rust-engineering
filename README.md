# Rust engineering practice

Small Rust 2024 programs for learning backend and systems programming. The server and database exercises simulate behavior locally.

## Run an exercise

From the directory containing Cargo.toml, use a Rust toolchain that supports edition 2024.

```sh
cargo check --examples
cargo run --example server_tuple
cargo run --example request_statistics
```

Each file in [examples](examples) runs independently. Use its filename without the .rs extension after `cargo run --example`. Running `cargo run` alone starts the original [login exercise](src/main.rs).

| Week | Example | Practice |
| --- | --- | --- |
| 1 | [fundamentals](examples/fundamentals.rs) | Bindings, types, mutation and shadowing |
| 1 | [learning_tracker](examples/learning_tracker.rs) | Constants, conversions and weekly study hours |
| 1 | [conditions](examples/conditions.rs) | Grades, temperature and nested PIN checks |
| 1 | [request_checks](examples/request_checks.rs) | Boolean logic, capacity limits and short-circuit evaluation |
| 1 | [counting_loops](examples/counting_loops.rs) | Count up, count down, print even and odd numbers |
| 1 | [retries](examples/retries.rs) | Bounded attempts with while loops |
| 1 | [request_statistics](examples/request_statistics.rs) | Skip invalid requests and verify that the counts add up |
| 1 | [server_loops](examples/server_loops.rs) | Nested loops, loop results and labeled breaks |
| 1 | [functions](examples/functions.rs) | Function calls, typed parameters and return values |
| 2 | [server_tuple](examples/server_tuple.rs) | Read server details by position |
| 2 | [tuple_patterns](examples/tuple_patterns.rs) | Destructure, update and return tuples |

## Check your understanding

- In `request_statistics`, ten requests with one invalid ID should produce nine successes and one rejection. Move the invalid ID outside the batch and predict the counts.
- In `server_loops`, replace the labeled break with an ordinary break and see which servers get checked.
- In `server_tuple`, change the port and check which output line changes.
