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

## Reverse conversion

Compile the preceding example and convert its output back to binary. Supply one decimal integer per line, up to 4 MiB, using the original format. Skipped header bytes cannot be recovered.

```sh
git clone https://github.com/aon-co-jp/RFaRea.git
git -C RFaRea checkout e84ee272ab64fa921ab89c0ba4076020ddb695c7
cargo build --manifest-path RFaRea/Cargo.toml --locked --lib --no-default-features
rustc --edition=2021 sample.rs --extern rfarea=RFaRea/target/debug/librfarea.rlib -L dependency=RFaRea/target/debug/deps
./sample | cargo run --quiet -- --reverse --batch --format i16be > payload.bin
od -An -tx1 payload.bin
# 80 00 00 01
```
