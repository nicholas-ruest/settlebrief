//! Prints the sample view so the TypeScript contract can be checked for drift.
fn main() -> Result<(), sb_kernel::DomainError> {
    let mut session = sb_app::Session::default();
    let view = session.apply(r#"{"type":"sample"}"#)?;
    println!("{}", sb_app::encode(&view));
    Ok(())
}
