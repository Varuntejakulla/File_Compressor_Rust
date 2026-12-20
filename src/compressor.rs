
use std::io::{self, Write};
use flate2::read::GzEncoder;
use std::fs::File;
use flate2::Compression;



pub fn compress_file(input_path: &str, output_path: &str) -> io::Result<u64> {
    let mut input = File::open(input_path)?;
    let output = File::create(output_path)?;
    let mut encoder = GzEncoder::new(output, Compression::default());
    let  bytes =io::copy(&mut input, &mut encoder)?;
    encoder.flush()?;
    Ok(bytes)
}
