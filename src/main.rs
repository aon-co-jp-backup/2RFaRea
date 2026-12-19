use std::{
    env,
    io::{self, Read},
};
const MAX: usize = 1 << 20;

fn decode(data: &[u8], fmt: &str, offset: usize, batch: bool) -> Result<Vec<i128>, &'static str> {
    let (kind, le) = fmt
        .strip_suffix("le")
        .map(|s| (s, true))
        .or_else(|| fmt.strip_suffix("be").map(|s| (s, false)))
        .ok_or("expected le or be")?;
    let width = match kind {
        "i16" | "u16" => 2,
        "i32" | "u32" => 4,
        "i64" | "u64" => 8,
        _ => return Err("expected i16/u16/i32/u32/i64/u64"),
    };
    let tail = data.get(offset..).ok_or("offset outside input")?;
    if tail.is_empty() || tail.len() % width != 0 || (!batch && tail.len() != width) {
        return Err("expected complete words; use --batch for multiple values");
    }
    Ok(tail
        .chunks_exact(width)
        .map(|word| {
            let mut n = 0i128;
            for i in 0..width {
                n = (n << 8) | i128::from(word[if le { width - 1 - i } else { i }]);
            }
            let modulus = 1i128 << (width * 8);
            if kind.starts_with('i') && n >= modulus / 2 {
                n - modulus
            } else {
                n
            }
        })
        .collect())
}
fn encode(text: &str, fmt: &str, batch: bool) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    for line in text.lines() {
        if !batch && !out.is_empty() {
            return Err("use --batch for multiple values");
        }
        macro_rules! push_word {
            ($ty:ty,$order:ident) => {{
                let v = line
                    .parse::<$ty>()
                    .map_err(|_| "invalid decimal or out of range")?;
                out.extend(v.$order());
            }};
        }
        match fmt {
            "i16le" => push_word!(i16, to_le_bytes),
            "i16be" => push_word!(i16, to_be_bytes),
            "u16le" => push_word!(u16, to_le_bytes),
            "u16be" => push_word!(u16, to_be_bytes),
            "i32le" => push_word!(i32, to_le_bytes),
            "i32be" => push_word!(i32, to_be_bytes),
            "u32le" => push_word!(u32, to_le_bytes),
            "u32be" => push_word!(u32, to_be_bytes),
            "i64le" => push_word!(i64, to_le_bytes),
            "i64be" => push_word!(i64, to_be_bytes),
            "u64le" => push_word!(u64, to_le_bytes),
            "u64be" => push_word!(u64, to_be_bytes),
            _ => return Err("unsupported format"),
        }
        if out.len() > MAX {
            return Err("output exceeds 1 MiB");
        }
    }
    if out.is_empty() {
        return Err("expected decimal input");
    }
    Ok(out)
}
#[test]
fn all_formats() {
    for kind in ["i16", "u16", "i32", "u32", "i64", "u64"] {
        for order in ["le", "be"] {
            let fmt = format!("{kind}{order}");
            let input: Vec<u8> = (0..64).map(|i| (i * 197) as u8).collect();
            let rendered = decode(&input, &fmt, 0, true)
                .unwrap()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(encode(&rendered, &fmt, true).unwrap(), input);
        }
    }
    assert!(encode("-1", "u16be", false).is_err());
    assert!(encode("32768", "i16le", false).is_err());
    assert!(encode("1\n2", "i16le", false).is_err());
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mut fmt = String::from("u32le");
    let mut offset = 0;
    let mut reverse = false;
    let mut batch = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--reverse" => reverse = true,
            "--batch" => batch = true,
            "--format" => fmt = args.next().ok_or("missing format")?,
            "--offset" => offset = args.next().ok_or("missing offset")?.parse()?,
            "--help" => {
                println!("to-rfarea [--format (u|i)(16|32|64)(le|be)] [--offset BYTES] [--batch] [--reverse]");
                return Ok(());
            }
            _ => return Err("unknown option; see --help".into()),
        }
    }
    let mut bytes = Vec::new();
    let limit = if reverse { MAX * 4 } else { MAX };
    io::stdin().take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err("input too large".into());
    }
    if reverse {
        use std::io::Write;
        if offset != 0 {
            return Err("reverse cannot restore skipped bytes".into());
        }
        let data = encode(std::str::from_utf8(&bytes)?, &fmt, batch)?;
        io::stdout().lock().write_all(&data)?;
        return Ok(());
    }
    let values = decode(&bytes, &fmt, offset, batch)?;
    println!("use rfarea::{{Component, Text}};\nfn main() {{\n    for value in [");
    for v in values {
        println!("        \"{v}\",");
    }
    println!(
        r#"    ] {{ println!("{{}}", Text(value).render()); }}
}}"#
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample() {
        assert_eq!(
            decode(&[120, 86, 52, 18], "u32le", 0, false).unwrap(),
            [305419896]
        );
    }
    #[test]
    fn batch() {
        assert_eq!(
            decode(&[0, 128, 0, 0, 1], "i16be", 1, true).unwrap(),
            [-32768, 1]
        );
    }
    #[test]
    fn bounds() {
        for (data, off) in [(&[][..], 0), (&[0; 3], 0), (&[0; 4], 5), (&[0; 8], 0)] {
            assert!(decode(data, "u32le", off, false).is_err())
        }
        assert!(decode(&[1; 4], "u32xx", 0, true).is_err());
    }
    #[test]
    fn limits() {
        assert_eq!(
            decode(&[255; 8], "u64be", 0, false).unwrap(),
            [u64::MAX as i128]
        );
        assert_eq!(decode(&[255; 8], "i64le", 0, false).unwrap(), [-1]);
    }
}
