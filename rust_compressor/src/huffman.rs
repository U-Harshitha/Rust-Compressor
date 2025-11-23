use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;
use std::io::{self, Write, Read};

/// Helper type for the frequency map
pub type FreqMap = HashMap<u8, u64>;
// A code is a sequence of bits (true=1, false=0)
pub type HuffmanCode = Vec<bool>;
// The encoding map: Byte -> Huffman Code
pub type CodeTable = HashMap<u8, HuffmanCode>;

/// Node structure for the Huffman Tree.
#[derive(Eq, PartialEq)]
pub struct HuffmanNode {
    pub freq: u64, // Frequency/weight of the node
    pub byte: Option<u8>, // The byte if this is a leaf node
    pub left: Option<Box<HuffmanNode>>,
    pub right: Option<Box<HuffmanNode>>,
}

// Implement a custom comparison for the Min-Heap.
// Note: BinaryHeap is a Max-Heap by default, so we invert the comparison.
impl Ord for HuffmanNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare frequencies: greater frequency means lower priority (Max-Heap behavior)
        // We want a MIN-Heap on frequency, so we reverse the order.
        other.freq.cmp(&self.freq)
            .then_with(|| self.byte.cmp(&other.byte)) // Tie-breaker
    }
}

impl PartialOrd for HuffmanNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl HuffmanNode {
    /// Creates a Leaf node.
    pub fn leaf(byte: u8, freq: u64) -> Self {
        HuffmanNode {
            freq,
            byte: Some(byte),
            left: None,
            right: None,
        }
    }

    /// Creates an Internal node, merging two children.
    pub fn merge(n1: HuffmanNode, n2: HuffmanNode) -> Self {
        let total_freq = n1.freq + n2.freq;
        
        // Ensure consistent tree structure for canonical implementation (e.g., smaller freq on left)
        let (left, right) = if n1.freq <= n2.freq {
            (Box::new(n1), Box::new(n2))
        } else {
            (Box::new(n2), Box::new(n1))
        };

        HuffmanNode {
            freq: total_freq,
            byte: None,
            left: Some(left),
            right: Some(right),
        }
    }
}

/// Recursively traverses the tree to generate codes.
fn generate_codes_recursive(
    node: &HuffmanNode,
    current_code: HuffmanCode,
    table: &mut CodeTable,
) {
    if let Some(byte) = node.byte {
        // Leaf node reached
        table.insert(byte, current_code);
        return;
    }

    // Internal node: go left (0) and right (1)
    if let Some(ref left) = node.left {
        let mut left_code = current_code.clone();
        left_code.push(false); // false for 0
        generate_codes_recursive(left, left_code, table);
    }

    if let Some(ref right) = node.right {
        let mut right_code = current_code;
        right_code.push(true); // true for 1
        generate_codes_recursive(right, right_code, table);
    }
}

// --- Header Writing ---
/// Writes the frequency map to the start of the compressed file.
pub fn write_header<W: Write>(writer: &mut W, freq_map: &FreqMap) -> io::Result<()> {
    // 1. Write the count of unique symbols (usize -> u32)
    let symbol_count = freq_map.len() as u32;
    writer.write_all(&symbol_count.to_le_bytes())?;

    // 2. Write each (byte, frequency) pair
    for (&byte, &freq) in freq_map.iter() {
        // Write the byte (u8)
        writer.write_all(&[byte])?;
        // Write the frequency (u64)
        writer.write_all(&freq.to_le_bytes())?;
    }
    Ok(())
}


// --- Header Reading ---
/// Reads the frequency map from the start of the compressed file.
pub fn read_header<R: Read>(reader: &mut R) -> io::Result<FreqMap> {
    let mut freq_map = FreqMap::new();
    
    // 1. Read the count of unique symbols (4 bytes)
    let mut count_bytes = [0u8; 4];
    reader.read_exact(&mut count_bytes)?;
    let symbol_count = u32::from_le_bytes(count_bytes);

    // 2. Read each (byte, frequency) pair
    for _ in 0..symbol_count {
        // Read the byte (1 byte)
        let mut byte_buf = [0u8; 1];
        reader.read_exact(&mut byte_buf)?;
        let byte = byte_buf[0];

        // Read the frequency (8 bytes)
        let mut freq_bytes = [0u8; 8];
        reader.read_exact(&mut freq_bytes)?;
        let freq = u64::from_le_bytes(freq_bytes);

        freq_map.insert(byte, freq);
    }
    
    Ok(freq_map)
}

// Update the build_codes signature to return the FreqMap as well
pub fn build_codes_and_map(data: &[u8]) -> (Option<HuffmanNode>, CodeTable, FreqMap) {
    // 1. Frequency Counting
    let mut freq_map: FreqMap = HashMap::new();
    for &byte in data {
        *freq_map.entry(byte).or_insert(0) += 1;
    }
    // ... rest of the tree and code generation logic remains the same ...
    
    // Placeholder to reuse existing logic:
    let (root, code_table) = {
        // Re-implement the tree and code generation here using freq_map
        // (The logic from the previous step 2.2 and 2.3)
        // For now, let's assume we call a helper function from the map:
        build_from_map(&freq_map)
    };
    
    (root, code_table, freq_map)
}

/// Helper function to build the tree and table from a frequency map
pub fn build_from_map(freq_map: &FreqMap) -> (Option<HuffmanNode>, CodeTable) {
    // (Implementation of Step 2.2 and 2.3 goes here)
    // ...
    if freq_map.is_empty() { return (None, HashMap::new()); }

    let mut heap = BinaryHeap::new();
    for (&byte, &freq) in freq_map.iter() {
        heap.push(HuffmanNode::leaf(byte, freq));
    }

    while heap.len() > 1 {
        let n1 = heap.pop().unwrap();
        let n2 = heap.pop().unwrap();
        heap.push(HuffmanNode::merge(n1, n2));
    }
    
    let root = heap.pop();
    let mut code_table = HashMap::new();
    if let Some(ref r) = root {
        generate_codes_recursive(r, vec![], &mut code_table);
    }

    (root, code_table)
}