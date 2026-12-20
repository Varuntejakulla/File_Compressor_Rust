use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};

use flate2::read::GzDecoder;



pub fn decompress_file(input_path:&str,output_path:&str)-> io::Result<u64>{
        let input= File::open(input_path)?;
        let buffer_reader = BufReader::new(input);
        let mut decoder = GzDecoder::new(buffer_reader);
        let  output_file  = File::create(output_path)?;
        let mut buffer_output=BufWriter::new(output_file);
        
        let bytes = io::copy(&mut decoder, &mut buffer_output)?;
        buffer_output.flush()?;
        Ok(bytes)
}

