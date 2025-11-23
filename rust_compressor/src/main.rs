use std::fs::File;
use std::io::{self, Read, Write, BufReader, BufWriter};

mod huffman;
mod bitstream;

use huffman::{build_codes_and_map, build_from_map, read_header, write_header};
use bitstream::{BitWriter, BitReader};

const INPUT_FILE: &str = "input.txt";
const COMPRESSED_FILE: &str = "output.huff";
const DECOMPRESSED_FILE: &str = "decoded.txt";


fn main() -> io::Result<()> {
    // Run the compression
    println!("--- Compressing {} ---", INPUT_FILE);
    compress(INPUT_FILE, COMPRESSED_FILE)?;
    println!("Compression SUCCESS. Output: {}", COMPRESSED_FILE);

    // Run the decompression
    println!("\n--- Decompressing {} ---", COMPRESSED_FILE);
    decompress(COMPRESSED_FILE, DECOMPRESSED_FILE)?;
    println!("Decompression SUCCESS. Output: {}", DECOMPRESSED_FILE);    
    Ok(())
}

fn compress(input_path: &str, output_path: &str) -> io::Result<()> {
    let mut input_file = File::open(input_path)?;
    let mut data = Vec::new();
    input_file.read_to_end(&mut data)?;

    if data.is_empty() { return Ok(()); }

    // 1. Build Codes and Frequency Map
    let (root, code_table, freq_map) = build_codes_and_map(&data);
    
    // We also need the original file size for decompression stop condition
    let original_size = data.len() as u64; 

    let output_file = File::create(output_path)?;
    let mut writer = BufWriter::new(output_file);

    // 2. Write Header (Frequency Map and Original Size)
    writer.write_all(&original_size.to_le_bytes())?;
    write_header(&mut writer, &freq_map)?;

    // 3. Encode Data
    let mut bit_writer = BitWriter::new(&mut writer);
    for byte in data {
        // Handle case where root is None (single symbol file)
        if root.is_none() && code_table.is_empty() { break; } 

        if let Some(code) = code_table.get(&byte) {
            bit_writer.write_code(code)?;
        }
    }
    
    bit_writer.flush()
}

fn decompress(input_path: &str, output_path: &str) -> io::Result<()> {
    let input_file = File::open(input_path)?;
    let mut reader = BufReader::new(input_file);
    
    // 1. Read Original Size (8 bytes)
    let mut size_bytes = [0u8; 8];
    reader.read_exact(&mut size_bytes)?;
    let mut bytes_to_write = u64::from_le_bytes(size_bytes);

    // 2. Read Header (Frequency Map)
    let freq_map = read_header(&mut reader)?;

    // 3. Rebuild Huffman Tree
    let (root, _) = build_from_map(&freq_map);
    let current_node = root.as_ref();
    
    if current_node.is_none() { 
        return Ok(());
    }

    let mut output_file = File::create(output_path)?;
    let mut bit_reader = BitReader::new(reader);

    // 4. Decode Data by Traversing the Tree
    let tree_root = current_node.unwrap(); 

    while bytes_to_write > 0 {
        let mut node = tree_root;

        loop {
            let bit = match bit_reader.read_bit() {
                Some(b) => b,
                None => {
                    println!("Warning: Unexpected end of compressed stream.");
                    return Ok(()); 
                }
            };

            if bit == false {
                node = node.left.as_ref().unwrap();
            } else {
                node = node.right.as_ref().unwrap();
            }

            if let Some(byte) = node.byte {
                output_file.write_all(&[byte])?;
                bytes_to_write -= 1;
                break; 
            }
        }
    }

    Ok(())
}