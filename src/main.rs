use std::io::Result;

fn main() -> Result<()> {
    if renamore::rename_exclusive_fallback("../../stu/src/main.rs","haha.txt")? {
    println!("I wonder what happened...");
    } else {
    println!("NAHHH");
    }
    Ok(())

    
}
