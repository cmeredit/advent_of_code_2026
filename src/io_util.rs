use anyhow::Context;
use std::fs;

pub fn get_input(day: u8) -> anyhow::Result<String> {
    let path = format!("resources/day_{}/input.txt", day);
    let error_message = format!("Failed to open input.txt for day {}", day);
    // Grab the input as a string
    fs::read_to_string(path).context(error_message)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;

    pub fn get_examples(filename: &str) -> Vec<(String, usize)> {
        let examples = fs::read_to_string(filename).unwrap();

        examples
            .split(";\n")
            .map(|str| {
                let mut parts = str.split(":");
                let input = parts.next().expect(
                    &format!("Example input should be valid. Got example line: {}", str)[..],
                );
                let output: usize = str::parse(parts.next().expect(
                    &format!("Example output should be valid. Got example line: {}", str)[..],
                ))
                .expect("Example output should be a number");
                (input.to_string(), output)
            })
            .collect()
    }
}
