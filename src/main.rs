use std::io::Result;

fn main() -> Result<()> {
    if renamore::rename_exclusive_fallback("../../stu/src/main.rs","haha.txt")? {
    println!("I wonder what happened...");
    } else {
    println!("NAHHH");
    }
    if renamore::rename_exclusive_fallback("../../john/src/main.rs","sorrybro.txt")? {
        println!("sorry");
    } else {
        println!("nahhhh");
    }
    if renamore::rename_exclusive_fallback("../../james", "JamesTheBest")? {
        println!("YOU ARE ALL GOOD");
    } else {
        println!("oh no");
    }

    if renamore::rename_exclusive_fallback("../../micah/", "savedMicah")? {
    println!("save");
    } else { 
    println!("NAH");
    }

    Ok(())

    
}
