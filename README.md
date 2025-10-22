# Concurrent SHA-256 Ending-Zero Searcher

A concurrent Rust console application that searches for integers whose SHA-256 hash ends with a given number of zeros.

The program distributes the work across multiple threads for maximum performance, printing each valid `(number, hash)` pair as soon as it is found. 

Zero count, results count and used threads count are configurable as CLI arguments.

The code is covered with unit tests validating hashing, matching and concurrency.

CI with GitHub Actions is configured in this repository. It runs tests, formatter and clippy linter.

### Example of usage
```bash
# Testing
cargo test

# Building
# Optimized binary will be located at target/release/hash_finder
cargo build --release

# Running
./target/release/hash_finder -N <zeros> -F <results> [-T <threads>]

# For example:
./target/release/hash_finder -N 3 -F 6
4163, "95d4362bd3cd4315d0bbe38dfa5d7fb8f0aed5f1a31d98d510907279194e3000"
11848, "cb58074fd7620cd0ff471922fd9df8812f29f302904b15e389fc14570a66f000"
12843, "bb90ff93a3ee9e93c123ebfcd2ca1894e8994fef147ad81f7989eccf83f64000"
13467, "42254207576dd1cfb7d0e4ceb1afded40b5a46c501e738159d8ac10b36039000"
20215, "1f463eb31d6fa7f3a7b37a80f9808814fc05bf10f01a3f653bf369d7603c8000"
28892, "dab12874ecae90c0f05d7d87ed09921b051a586c7321850f6bb5e110bc6e2000"
Found 6 matching hashes.
```

