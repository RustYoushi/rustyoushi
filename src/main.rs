use rustyoushi::{Action, Reader, Source};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = std::env::args().skip(1);
    let usage = "Usage: rustyoushi <source> <language> <action JSON>";
    let source: Source = serde_json::from_value(args.next().ok_or(usage)?.into())?;
    let language = args.next().ok_or(usage)?;
    let action: Action = serde_json::from_str(&args.next().ok_or(usage)?)?;
    if args.next().is_some() {
        return Err(usage.into());
    }
    println!("{}", Reader::new()?.execute(source, &language, action)?);
    Ok(())
}
