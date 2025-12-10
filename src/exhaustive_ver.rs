pub fn prefix(str_a: &str, str_b: &str) -> u32 {
    let mut prefix_size = 0;
    for (char_a, char_b) in str_a.chars().zip(str_b.chars()) {
        if char_a != char_b {
            return prefix_size;
        }

        prefix_size += 1;
    }

    prefix_size
}

pub fn exhaustive_test(first_array: &[u32], second_array: &[u32]) -> u32 {
    let mut largest = 0;
    for a in first_array {
        let str_a = a.to_string();
        for b in second_array {
            let str_b = b.to_string();
            let prefix_size = prefix(&str_a, &str_b);
            if prefix_size > largest {
                largest = prefix_size;
            }
        }
    }
    
    largest
}