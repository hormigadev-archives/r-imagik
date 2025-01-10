use crate::config::cli::get_supported_formats;
use colored::*;

pub fn supported() {
    let formats = get_supported_formats();
    println!(
        "{}",
        "Estos son todos los formatos compatibles:".bright_blue()
    );
    for fmt in formats.iter() {
        println!("- {}", fmt.yellow());
    }
}
