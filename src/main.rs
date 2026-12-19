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
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mut fmt = String::from("u32le");
    let mut offset = 0;
    let mut batch = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--batch" => batch = true,
            "--format" => fmt = args.next().ok_or("missing format")?,
            "--offset" => offset = args.next().ok_or("missing offset")?.parse()?,
            "--help" => {
                println!("to-rfarea [--format (u|i)(16|32|64)(le|be)] [--offset BYTES] [--batch] < input.bin > sample.rs");
                return Ok(());
            }
            _ => return Err("unknown option; see --help".into()),
        }
    }
    let mut bytes = Vec::new();
    io::stdin().take(MAX as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX {
        return Err("input exceeds 1 MiB".into());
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
