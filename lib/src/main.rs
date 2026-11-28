use std::io::{self, Write};
use std::fs::File;
use std::thread;
use std::sync::{Arc, Mutex};

fn main() {
    /*
    // std io 표준 입출력
    println!("Type ur name");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to call 'read line'");
    println!("Hello, {}!", name.trim());
    */

    // std fs 파일 시스템 상호작용
    let mut file = File::create("output.txt").expect("Failed to create file");
    file.write_all("\nFile system library in Rust".as_bytes()).expect("Failed to write to file");
}
