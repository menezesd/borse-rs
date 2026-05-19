pub const DOT: &str = "●";
pub const DASH: &str = "━";

pub fn morse_code(ch: char) -> Option<&'static str> {
    match ch.to_ascii_uppercase() {
        'A' => Some(".-"),
        'B' => Some("-..."),
        'C' => Some("-.-."),
        'D' => Some("-.."),
        'E' => Some("."),
        'F' => Some("..-."),
        'G' => Some("--."),
        'H' => Some("...."),
        'I' => Some(".."),
        'J' => Some(".---"),
        'K' => Some("-.-"),
        'L' => Some(".-.."),
        'M' => Some("--"),
        'N' => Some("-."),
        'O' => Some("---"),
        'P' => Some(".--."),
        'Q' => Some("--.-"),
        'R' => Some(".-."),
        'S' => Some("..."),
        'T' => Some("-"),
        'U' => Some("..-"),
        'V' => Some("...-"),
        'W' => Some(".--"),
        'X' => Some("-..-"),
        'Y' => Some("-.--"),
        'Z' => Some("--.."),
        '0' => Some("-----"),
        '1' => Some(".----"),
        '2' => Some("..---"),
        '3' => Some("...--"),
        '4' => Some("....-"),
        '5' => Some("....."),
        '6' => Some("-...."),
        '7' => Some("--..."),
        '8' => Some("---.."),
        '9' => Some("----."),
        _ => None,
    }
}

pub fn encode_char(ch: char) -> String {
    morse_code(ch)
        .map(|code| {
            code.chars()
                .map(|c| if c == '.' { DOT } else { DASH })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

pub fn encode_word(word: &str) -> String {
    word.chars()
        .filter(|c| morse_code(*c).is_some())
        .map(encode_char)
        .collect::<Vec<_>>()
        .join("     ")
}

pub fn get_display_lines(word: &str) -> Vec<String> {
    vec![encode_word(word)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_morse() {
        assert_eq!(encode_char('A'), format!("{DOT} {DASH}"));
        assert_eq!(encode_char('!'), "");
        let s = format!("{DOT} {DOT} {DOT}");
        let o = format!("{DASH} {DASH} {DASH}");
        assert_eq!(encode_word("SOS"), format!("{s}     {o}     {s}"));
    }
}
