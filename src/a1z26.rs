pub fn encode_char(ch: char) -> String {
    let upper = ch.to_ascii_uppercase();
    if upper.is_ascii_alphabetic() {
        ((upper as u8 - b'A' + 1) as u32).to_string()
    } else {
        String::new()
    }
}

pub fn encode_word(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(encode_char)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn get_display_lines(word: &str) -> Vec<String> {
    vec![encode_word(word)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_words() {
        assert_eq!(encode_char('A'), "1");
        assert_eq!(encode_char('z'), "26");
        assert_eq!(encode_char('1'), "");
        assert_eq!(encode_word("CAT"), "3 1 20");
        assert_eq!(get_display_lines("HI"), vec!["8 9"]);
    }
}
