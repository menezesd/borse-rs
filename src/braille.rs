use std::collections::BTreeSet;

pub const FILLED: &str = "●";
pub const UNFILLED: &str = "○";

fn pattern(ch: char) -> Option<&'static [u8]> {
    match ch.to_ascii_uppercase() {
        'A' => Some(&[1]),
        'B' => Some(&[1, 2]),
        'C' => Some(&[1, 4]),
        'D' => Some(&[1, 4, 5]),
        'E' => Some(&[1, 5]),
        'F' => Some(&[1, 2, 4]),
        'G' => Some(&[1, 2, 4, 5]),
        'H' => Some(&[1, 2, 5]),
        'I' => Some(&[2, 4]),
        'J' => Some(&[2, 4, 5]),
        'K' => Some(&[1, 3]),
        'L' => Some(&[1, 2, 3]),
        'M' => Some(&[1, 3, 4]),
        'N' => Some(&[1, 3, 4, 5]),
        'O' => Some(&[1, 3, 5]),
        'P' => Some(&[1, 2, 3, 4]),
        'Q' => Some(&[1, 2, 3, 4, 5]),
        'R' => Some(&[1, 2, 3, 5]),
        'S' => Some(&[2, 3, 4]),
        'T' => Some(&[2, 3, 4, 5]),
        'U' => Some(&[1, 3, 6]),
        'V' => Some(&[1, 2, 3, 6]),
        'W' => Some(&[2, 4, 5, 6]),
        'X' => Some(&[1, 3, 4, 6]),
        'Y' => Some(&[1, 3, 4, 5, 6]),
        'Z' => Some(&[1, 3, 5, 6]),
        _ => None,
    }
}

pub fn group_contraction(seq: &str) -> Option<&'static [u8]> {
    match seq {
        "CH" => Some(&[1, 6]),
        "GH" => Some(&[1, 2, 6]),
        "SH" => Some(&[1, 4, 6]),
        "TH" => Some(&[1, 4, 5, 6]),
        "WH" => Some(&[1, 5, 6]),
        "ED" => Some(&[1, 2, 4, 6]),
        "ER" => Some(&[1, 2, 4, 5, 6]),
        "OU" => Some(&[1, 2, 5, 6]),
        "OW" => Some(&[2, 4, 6]),
        "AR" => Some(&[3, 4, 5]),
        "ST" => Some(&[3, 4]),
        "ING" => Some(&[3, 4, 6]),
        _ => None,
    }
}

pub fn word_contraction(seq: &str) -> Option<&'static [u8]> {
    match seq {
        "AND" => Some(&[1, 2, 3, 4, 6]),
        "FOR" => Some(&[1, 2, 3, 4, 5, 6]),
        "OF" => Some(&[1, 2, 3, 5, 6]),
        "THE" => Some(&[2, 3, 4, 6]),
        "WITH" => Some(&[2, 3, 4, 5, 6]),
        _ => None,
    }
}

pub fn grade2_glyphs() -> Vec<&'static str> {
    vec![
        "CH", "GH", "SH", "TH", "WH", "ED", "ER", "OU", "OW", "AR", "ST", "ING", "AND", "FOR",
        "OF", "THE", "WITH",
    ]
}

fn is_valid_onset(s: &str) -> bool {
    matches!(
        s,
        "b" | "c"
            | "d"
            | "f"
            | "g"
            | "h"
            | "j"
            | "k"
            | "l"
            | "m"
            | "n"
            | "p"
            | "q"
            | "r"
            | "s"
            | "t"
            | "v"
            | "w"
            | "x"
            | "y"
            | "z"
            | "bl"
            | "br"
            | "cl"
            | "cr"
            | "dr"
            | "dw"
            | "fl"
            | "fr"
            | "gl"
            | "gr"
            | "kl"
            | "kn"
            | "kw"
            | "pl"
            | "pr"
            | "sc"
            | "sk"
            | "sl"
            | "sm"
            | "sn"
            | "sp"
            | "sq"
            | "st"
            | "sw"
            | "tr"
            | "tw"
            | "ch"
            | "ph"
            | "sh"
            | "th"
            | "wh"
            | "scr"
            | "spl"
            | "spr"
            | "str"
            | "squ"
            | "thr"
    )
}

pub fn get_syllable_breaks(word: &str) -> BTreeSet<usize> {
    let w = word.to_ascii_lowercase();
    let chars: Vec<char> = w.chars().collect();
    let vowels: Vec<usize> = chars
        .iter()
        .enumerate()
        .filter_map(|(i, c)| "aeiou".contains(*c).then_some(i))
        .collect();
    let mut breaks = BTreeSet::new();
    for pair in vowels.windows(2) {
        let (v1, v2) = (pair[0], pair[1]);
        let cluster: String = chars[v1 + 1..v2].iter().collect();
        if cluster.is_empty() {
            continue;
        }
        let mut glide_end = 0;
        for c in cluster.chars() {
            if c == 'w' || c == 'y' {
                glide_end += 1;
            } else {
                break;
            }
        }
        let remaining: String = cluster.chars().skip(glide_end).collect();
        if remaining.is_empty() {
            continue;
        }
        for start in 0..=remaining.len() {
            let candidate = &remaining[start..];
            if candidate.is_empty() || is_valid_onset(candidate) {
                let break_pos = v1 + 1 + glide_end + start;
                if break_pos < v2 {
                    breaks.insert(break_pos);
                }
                break;
            }
        }
    }
    breaks
}

pub fn spans_break(start: usize, end: usize, breaks: &BTreeSet<usize>) -> bool {
    breaks.iter().any(|b| start < *b && *b < end)
}

pub fn apply_grade2(word: &str) -> Vec<(String, Vec<u8>)> {
    let w = word.to_ascii_uppercase();
    let breaks = get_syllable_breaks(word);
    let mut result = Vec::new();
    let contractions: [(&str, bool); 17] = [
        ("WITH", false),
        ("AND", false),
        ("FOR", false),
        ("THE", false),
        ("ING", true),
        ("CH", true),
        ("GH", true),
        ("SH", true),
        ("TH", true),
        ("WH", true),
        ("ED", true),
        ("ER", true),
        ("OU", true),
        ("OW", true),
        ("AR", true),
        ("ST", true),
        ("OF", false),
    ];
    let mut i = 0;
    while i < w.len() {
        let mut matched = false;
        for (seq, check_break) in contractions {
            let end = i + seq.len();
            if end <= w.len()
                && &w[i..end] == seq
                && (!check_break || !spans_break(i, end, &breaks))
            {
                let dots = word_contraction(seq)
                    .or_else(|| group_contraction(seq))
                    .unwrap()
                    .to_vec();
                result.push((seq.to_string(), dots));
                i = end;
                matched = true;
                break;
            }
        }
        if !matched {
            let ch = w.as_bytes()[i] as char;
            if let Some(dots) = pattern(ch) {
                result.push((ch.to_string(), dots.to_vec()));
            }
            i += 1;
        }
    }
    result
}

fn dots_to_cell(dots: &[u8]) -> Vec<String> {
    [(1, 4), (2, 5), (3, 6)]
        .into_iter()
        .map(|(left, right)| {
            format!(
                "{} {}",
                if dots.contains(&left) {
                    FILLED
                } else {
                    UNFILLED
                },
                if dots.contains(&right) {
                    FILLED
                } else {
                    UNFILLED
                }
            )
        })
        .collect()
}

pub fn encode_char(ch: char) -> Vec<String> {
    pattern(ch)
        .map(dots_to_cell)
        .unwrap_or_else(|| vec!["   ".into(), "   ".into(), "   ".into()])
}

pub fn encode_word(word: &str) -> Vec<Vec<String>> {
    word.chars()
        .filter(|c| pattern(*c).is_some())
        .map(encode_char)
        .collect()
}

pub fn get_display_lines(word: &str, grade: u8) -> Vec<String> {
    let cells = if grade == 2 {
        apply_grade2(word)
            .into_iter()
            .map(|(_, dots)| dots_to_cell(&dots))
            .collect::<Vec<_>>()
    } else {
        encode_word(word)
    };
    if cells.is_empty() {
        return vec!["".into(), "".into(), "".into(), "".into(), "".into()];
    }
    let mut lines = Vec::new();
    for row in 0..3 {
        lines.push(
            cells
                .iter()
                .map(|cell| cell[row].as_str())
                .collect::<Vec<_>>()
                .join("   "),
        );
        if row < 2 {
            lines.push(String::new());
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_grade1_and_grade2() {
        assert_eq!(encode_char('A')[0], format!("{FILLED} {UNFILLED}"));
        assert!(get_syllable_breaks("freedom").contains(&4));
        assert!(
            !apply_grade2("freedom")
                .iter()
                .any(|(label, _)| label == "ED")
        );
        assert!(
            apply_grade2("other")
                .iter()
                .any(|(label, _)| label == "THE")
        );
        assert_eq!(
            get_display_lines("CH", 2)[0],
            format!("{FILLED} {UNFILLED}")
        );
    }

    #[test]
    fn basket_display_matches_python() {
        assert_eq!(
            get_display_lines("basket", 1),
            vec![
                "● ○   ● ○   ○ ●   ● ○   ● ○   ○ ●",
                "",
                "● ○   ○ ○   ● ○   ○ ○   ○ ●   ● ●",
                "",
                "○ ○   ○ ○   ● ○   ● ○   ○ ○   ● ○",
            ]
        );
    }

    #[test]
    fn representative_displays_match_python() {
        assert_eq!(
            get_display_lines("relates", 1),
            vec![
                "● ○   ● ○   ● ○   ● ○   ○ ●   ● ○   ○ ●",
                "",
                "● ●   ○ ●   ● ○   ○ ○   ● ●   ○ ●   ● ○",
                "",
                "● ○   ○ ○   ● ○   ○ ○   ● ○   ○ ○   ● ○",
            ]
        );
        assert_eq!(
            get_display_lines("other", 2),
            vec![
                "● ○   ○ ●   ● ○",
                "",
                "○ ●   ● ○   ● ●",
                "",
                "● ○   ● ●   ● ○",
            ]
        );
    }
}
