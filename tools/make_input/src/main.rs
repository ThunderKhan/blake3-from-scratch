use std::env;
use std::fs;

fn generate_input(length: usize) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(length);

    for i in 0..length {
        let byte = (i % 251) as u8;
        result.push(byte);
    }

    return result;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let length = args.get(1);

    match length {
        Some(value) => {
            let parsed_length = value.parse::<usize>();

            match parsed_length {
                Ok(len) => {
                    let result = generate_input(len);

                    match fs::write(&format!("input_{}.bin", len), &result) {
                        Ok(()) => {
                            println!("Successfully wrote {} bytes to input_{}.bin", len, len);
                        }
                        Err(error) => {
                            eprintln!("Error: Failed to write output file: {}", error);
                            std::process::exit(1);
                        }
                    }
                }
                Err(error) => {
                    eprintln!("Error: Please provide a valid input length: {}", error);
                    std::process::exit(1);
                }
            }
        }
        None => {
            eprintln!("Error: Please provide an input length.");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_vector() {
        let result = generate_input(0);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_single_byte_vector() {
        let result = generate_input(1);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], 0);
    }

    #[test]
    fn test_small_input() {
        let result = generate_input(5);
        assert_eq!(result.len(), 5);
        assert_eq!(result, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_before_cycle_boundary() {
        let result = generate_input(250);
        assert_eq!(result.len(), 250);
        assert_eq!(result[249], 249);
    }

    #[test]
    fn test_after_cycle_boundary() {
        let result = generate_input(252);
        assert_eq!(result.len(), 252);
        assert_eq!(result[250], 250);
        assert_eq!(result[251], 0);
    }

    #[test]
    fn test_exact_cycle_boundary() {
        let result = generate_input(251);
        assert_eq!(result.len(), 251);
        assert_eq!(result[250], 250);
    }

    #[test]
    fn test_multiple_cycles() {
        let result = generate_input(503);

        assert_eq!(result.len(), 503);

        let first_cycle = &result[0..251];
        let second_cycle = &result[251..502];

        let expected: Vec<u8> = (0..=250).collect();

        assert_eq!(first_cycle, expected.as_slice());
        assert_eq!(first_cycle, second_cycle);
        assert_eq!(result[502], 0);
    }

    #[test]
    fn test_chunk_boundary() {
        let result = generate_input(1024);
        assert_eq!(result.len(), 1024);
        assert_eq!(result[1023], 19);
    }

    #[test]
    fn test_beyond_chunk_boundary() {
        let result = generate_input(1025);
        assert_eq!(result.len(), 1025);
        assert_eq!(result[1024], 20);
    }
}
