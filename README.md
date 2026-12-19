# 2RFaRea

Read one little-endian unsigned 32-bit integer from standard input and emit a Rust program that renders its decimal value with [RFaRea](https://github.com/aon-co-jp/RFaRea). Input must contain exactly four bytes.

```sh
printf '\170\126\064\022' | cargo run --quiet > sample.rs
```

The generated program needs the `rfarea` crate. Expected output is `305419896`.
