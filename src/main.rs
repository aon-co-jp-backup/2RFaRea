use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut bytes = Vec::new();
    io::stdin().take(5).read_to_end(&mut bytes)?;
    let word = bytes
        .try_into()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "expected four bytes"))?;
    let value = u32::from_le_bytes(word);
    println!(
        r#"use rfarea::{{Component, Text}};
fn main() {{ println!("{{}}", Text("{value}").render()); }}"#
    );
    Ok(())
}
