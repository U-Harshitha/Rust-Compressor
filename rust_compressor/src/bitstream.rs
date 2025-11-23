use std::io::{self, Write};
use std::io::{Read, BufReader};
/// Writes data one bit at a time.
pub struct BitWriter<W: Write> {
    writer: W,
    current_byte: u8,
    bit_count: u8, // Tracks how many bits are buffered in current_byte (0-7)
}

impl<W: Write> BitWriter<W> {
    pub fn new(writer: W) -> Self {
        BitWriter {
            writer,
            current_byte: 0,
            bit_count: 0,
        }
    }

    /// Writes a single bit (0 or 1).
    pub fn write_bit(&mut self, bit: bool) -> io::Result<()> {
        // Shift the bit into the current_byte
        if bit {
            // Set the bit at the position indicated by bit_count
            self.current_byte |= 1 << (7 - self.bit_count);
        }
        
        self.bit_count += 1;

        // Check if the current byte is full
        if self.bit_count == 8 {
            self.writer.write_all(&[self.current_byte])?;
            self.current_byte = 0;
            self.bit_count = 0;
        }
        Ok(())
    }
    
    /// Writes a sequence of bits (a Huffman code).
    /// The code is represented as a vector of boolean values (true=1, false=0).
    pub fn write_code(&mut self, code: &[bool]) -> io::Result<()> {
        for &bit in code {
            self.write_bit(bit)?;
        }
        Ok(())
    }

    /// Flushes the remaining buffered bits as the last byte of the file.
    pub fn flush(&mut self) -> io::Result<()> {
        if self.bit_count > 0 {
            // Write the last, partially filled byte
            self.writer.write_all(&[self.current_byte])?;
            self.current_byte = 0;
            self.bit_count = 0;
        }
        // Ensure the underlying writer is also flushed
        self.writer.flush()
    }
}

// NOTE: You would implement a BitReader (with read_bit, etc.) similarly for decompression.

// Add BitReader structure
pub struct BitReader<R: Read> {
    reader: BufReader<R>,
    current_byte: u8,
    bit_count: u8, // Tracks how many bits are already READ from current_byte (0-8)
    eof: bool, // Flag to indicate End Of File
}

impl<R: Read> BitReader<R> {
    pub fn new(reader: R) -> Self {
        // Use BufReader for efficient file reading
        BitReader {
            reader: BufReader::new(reader),
            current_byte: 0,
            bit_count: 8, // Initialize to 8 so the first read_bit triggers a byte load
            eof: false,
        }
    }

    /// Reads a single bit (true=1, false=0). Returns None on EOF.
    pub fn read_bit(&mut self) -> Option<bool> {
        if self.eof {
            return None;
        }

        // Check if we need to load a new byte
        if self.bit_count == 8 {
            let mut buf = [0u8];
            match self.reader.read_exact(&mut buf) {
                Ok(_) => {
                    self.current_byte = buf[0];
                    self.bit_count = 0;
                },
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                    self.eof = true;
                    return None; // No more bytes to read
                },
                Err(_) => {
                    // In a real app, handle other errors better
                    self.eof = true;
                    return None; 
                }
            }
        }

        // Read the bit from the current_byte
        // The bit we want is at position (7 - bit_count)
        let bit_is_set = (self.current_byte & (1 << (7 - self.bit_count))) != 0;
        self.bit_count += 1;
        
        Some(bit_is_set)
    }
}
// NOTE: You must also ensure your BitWriter handles the length of the original file 
// or the number of valid bits in the last byte during compression for perfect decoding.

// Add these to the use statement in main.rs:
// use bitstream::BitReader;