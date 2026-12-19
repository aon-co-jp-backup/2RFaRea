# 2RFaRea

標準入力からリトルエンディアンの符号なし32ビット整数を1個読み取り、[RFaRea](https://github.com/aon-co-jp/RFaRea) で10進表示する Rust プログラムを生成します。入力はちょうど4バイトです。

```sh
printf '\170\126\064\022' | cargo run --quiet > sample.rs
```

生成プログラムには `rfarea` クレートが必要です。実行結果は `305419896` です。
