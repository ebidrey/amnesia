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
    println!("retracting id: {}", args.id);
    match args.by {
        Some(by) => println!("by: {}", by),
        None => (),
    }
    println!("store_path: {:?}", store_path);
    println!("identity_path: {:?}", identity_path);
    Ok(())
}
