# 2RFaRea

Read one little-endian unsigned 32-bit integer from standard input and emit a Rust program that renders its decimal value with [RFaRea](https://github.com/aon-co-jp/RFaRea). The default mode requires exactly four bytes.

```sh
printf '\170\126\064\022' | cargo run --quiet > sample.rs
```

The generated program needs the `rfarea` crate. Expected output is `305419896`.

## Reading a sequence

The input limit is 1 MiB including the header. Combine `i` or `u`, a width of 16, 32 or 64, and `le` or `be`. This example skips one byte and renders -32768 and 1.

```sh
printf '\000\200\000\000\001' | cargo run --quiet -- --batch --offset 1 --format i16be > sample.rs
```
