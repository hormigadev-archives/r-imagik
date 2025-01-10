use colored::*;
use std::process::exit;

pub fn error<T: std::fmt::Display>(message: &str, err: Option<T>) {
    match err {
        Some(e) => eprintln!("{} {}", message.red(), e),
        None => eprintln!("{}", message.red()),
    };
    exit(1);
}

pub fn log(message: &str) {
    println!("{}", message.green());
}
