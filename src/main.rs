
use std::io;
use std::io::Write;
use std::process;


//mod 
mod decompressor;
mod compressor;


//import 
use decompressor::decompress_file;
use compressor::compress_file;


fn main(){
        
    fn prompt(label: &str) -> String {
    print!("{}", label);
    io::stdout().flush().unwrap(); // make sure the prompt shows before waiting
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("failed to read input");
    let mut s=  line.trim().to_string();

        if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
                    s = s[1..s.len() - 1].to_string();

        }
        s
    
    


                          }
    
 println!("=== Rust Compressor ===");
    println!("1) Compress");
    println!("2) Decompress");

    let choice = prompt("Choose [1/2]: ");

    let result = match choice.as_str() {
        "1" => {
            let input = prompt("Input file to compress: ");
            let output = prompt("Output file (.gz): ");
            if input.is_empty() || output.is_empty() {
                eprintln!("Error: input and output paths are required.");
                process::exit(1);
            }
            compress_file(&input, &output)
        }
        "2" => {
            let input = prompt("Input file to decompress (.gz): ");
            let output = prompt("Output file: ");
            if input.is_empty() || output.is_empty() {
                eprintln!("Error: input and output paths are required.");
                process::exit(1);
            }
            decompress_file(&input, &output)
        }
        other => {
            eprintln!("Error: invalid choice '{}'. Enter 1 or 2.", other);
            process::exit(1);
        }
    };

    match result {
        Ok(value) => println!("Done.{}",value),
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }

    




        
    }


