# 2RFaRea

標準入力からリトルエンディアンの符号なし32ビット整数を1個読み取り、[RFaRea](https://github.com/aon-co-jp/RFaRea) で10進表示する Rust プログラムを生成します。既定の入力はちょうど4バイトです。

```sh
printf '\170\126\064\022' | cargo run --quiet > sample.rs
```

生成プログラムには `rfarea` クレートが必要です。実行結果は `305419896` です。

## 複数の値を読む

入力上限はヘッダーを含めて 1 MiB です。符号は `i` または `u`、幅は 16・32・64、バイト順は `le` または `be` を指定します。次の例は先頭1バイトを飛ばして -32768 と 1 を表示します。

```sh
printf '\000\200\000\000\001' | cargo run --quiet -- --batch --offset 1 --format i16be > sample.rs
```
