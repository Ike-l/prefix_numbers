use std::collections::HashMap;

pub fn radix_test(first_array: &[u32], second_array: &[u32]) -> u32 {
    let mut radix: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, b) in second_array.iter().enumerate() {
        let str_b = b.to_string();
        let mut current = String::new();
        for char in str_b.chars() {
            current.push(char);
            radix.entry(current.clone()).or_default().push(index);
        }
    }

    let mut largest = 0;
    for a in first_array {
        let str_a = a.to_string();
        let mut current = str_a;
        if radix.contains_key(&current) {
            if current.len() > largest {
                largest = current.len();
            } 
        }

        while let Some(_) = current.pop() {
            if radix.contains_key(&current) {
                if current.len() > largest {
                    largest = current.len();
                    break;
                } 
            }
        }
    }


    largest as u32
}