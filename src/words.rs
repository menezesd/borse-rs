use crate::python_rng::PythonRng;

pub const WORDS: &str = include_str!("WORDS.txt");
pub const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

pub fn common_words() -> Vec<&'static str> {
    WORDS.lines().filter(|line| !line.is_empty()).collect()
}

pub fn random_word(rng: &mut PythonRng) -> String {
    let words = common_words();
    words[rng.choice_index(words.len())].to_string()
}

pub fn random_letter(rng: &mut PythonRng) -> String {
    let ch = LETTERS[rng.choice_index(LETTERS.len())] as char;
    ch.to_string()
}

pub fn random_word_or_letter(
    single_letter_probability: f64,
    extra_glyphs: &[&str],
    rng: &mut PythonRng,
) -> String {
    if rng.random() < single_letter_probability {
        let pool_len = LETTERS.len() + extra_glyphs.len();
        let idx = rng.choice_index(pool_len);
        if idx < LETTERS.len() {
            (LETTERS[idx] as char).to_string()
        } else {
            extra_glyphs[idx - LETTERS.len()].to_string()
        }
    } else {
        random_word(rng)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_braille_seed_matches_python_first_word() {
        let mut rng = PythonRng::seeded("2026-05-18-braille-grade1-v0");
        assert_eq!(random_word_or_letter(0.3, &[], &mut rng), "relates");
    }

    #[test]
    fn next_braille_seed_matches_python_first_word() {
        let mut rng = PythonRng::seeded("2026-05-18-braille-grade1-v1");
        assert_eq!(random_word_or_letter(0.3, &[], &mut rng), "basket");
    }
}
