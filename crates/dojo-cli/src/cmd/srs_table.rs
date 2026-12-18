use crate::USAGE;
use dojo_core::srs::srs_table_json;

pub(crate) fn run_srs_table(args: &[String]) -> Result<u8, String> {
    if !args.is_empty() {
        return Err(USAGE.to_string());
    }
    let text = serde_json::to_string_pretty(&srs_table_json())
        .map_err(|e| format!("cannot serialize srs table: {e}"))?;
    println!("{text}");
    Ok(0)
}
