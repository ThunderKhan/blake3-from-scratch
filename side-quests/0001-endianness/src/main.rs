fn decode_little_endian(bytes: &[u8; 4]) -> u32 {
    let mut total: u32 = 0;

    for (i, &byte) in bytes.iter().enumerate() {
        total |= (byte as u32) << (i * 8);
    }

    return total;
}

fn main() {
    let bytes: [u8; 4] = [0x78, 0x56, 0x34, 0x12];
    let decoded_value = decode_little_endian(&bytes);
    println!("Decoded value: {}", decoded_value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_zeroes() {
        let bytes: [u8; 4] = [0x00, 0x00, 0x00, 0x00];
        assert_eq!(decode_little_endian(&bytes), 0x00000000);
    }

    #[test]
    fn test_maximum_value() {
        let bytes: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
        assert_eq!(decode_little_endian(&bytes), 0xFFFFFFFF);
    }

    #[test]
    fn test_normal_input() {
        let bytes: [u8; 4] = [0x78, 0x56, 0x34, 0x12];
        assert_eq!(decode_little_endian(&bytes), 0x12345678);
    }

   #[test]
    fn test_most_significant_byte() {
        let bytes: [u8; 4] = [0x00, 0x00, 0x00, 0x01];
        assert_eq!(decode_little_endian(&bytes), 0x01000000);
    }

    #[test]
    fn test_least_significant_byte() {
        let bytes: [u8; 4] = [0x01, 0x00, 0x00, 0x00];
        assert_eq!(decode_little_endian(&bytes), 0x00000001);
    }

    #[test]
    fn test_highest_bit_set() {
        let bytes: [u8; 4] = [0x00, 0x00, 0x00, 0x80];
        assert_eq!(decode_little_endian(&bytes), 0x80000000);
    }

    #[test]
    fn test_ascii_bytes() {
        let bytes: [u8; 4] = [0x41, 0x42, 0x43, 0x44];
        assert_eq!(decode_little_endian(&bytes), 0x44434241);
    }
}