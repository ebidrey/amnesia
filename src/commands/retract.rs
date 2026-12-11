use std::path::Path;

pub struct RetractArgs {
    pub id: String,
    pub by: Option<String>,
}



pub fn run(
    args: RetractArgs,
    store_path: &Path,
    identity_path: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("Retract");
    Ok(())
}
