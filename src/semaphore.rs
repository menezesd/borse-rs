fn positions(ch: char) -> Option<(usize, usize)> {
    match ch.to_ascii_uppercase() {
        'A' => Some((0, 1)),
        'B' => Some((0, 2)),
        'C' => Some((0, 3)),
        'D' => Some((0, 4)),
        'E' => Some((0, 5)),
        'F' => Some((0, 6)),
        'G' => Some((0, 7)),
        'H' => Some((1, 2)),
        'I' => Some((1, 3)),
        'J' => Some((4, 6)),
        'K' => Some((1, 4)),
        'L' => Some((1, 5)),
        'M' => Some((1, 6)),
        'N' => Some((1, 7)),
        'O' => Some((2, 3)),
        'P' => Some((2, 4)),
        'Q' => Some((2, 5)),
        'R' => Some((2, 6)),
        'S' => Some((2, 7)),
        'T' => Some((3, 4)),
        'U' => Some((3, 5)),
        'V' => Some((4, 7)),
        'W' => Some((5, 6)),
        'X' => Some((5, 7)),
        'Y' => Some((3, 6)),
        'Z' => Some((6, 7)),
        _ => None,
    }
}

fn grid_cells(pos: usize) -> &'static [usize] {
    match pos {
        0 => &[24, 31],
        1 => &[23, 29],
        2 => &[16, 15, 14],
        3 => &[9, 1],
        4 => &[10, 3],
        5 => &[11, 5],
        6 => &[18, 19, 20],
        7 => &[25, 33],
        _ => &[],
    }
}

fn pos_char(pos: usize) -> char {
    match pos {
        0 | 4 => '|',
        1 | 5 => '/',
        2 | 6 => '-',
        3 | 7 => '\\',
        _ => ' ',
    }
}

pub fn encode_char(ch: char) -> Vec<String> {
    let Some((left, right)) = positions(ch) else {
        return vec![
            "       ".into(),
            "       ".into(),
            "       ".into(),
            "       ".into(),
            "       ".into(),
        ];
    };
    let mut grid = [' '; 35];
    grid[17] = 'O';
    for cell in grid_cells(left) {
        grid[*cell] = pos_char(left);
    }
    for cell in grid_cells(right) {
        grid[*cell] = pos_char(right);
    }
    grid.chunks(7)
        .map(|row| row.iter().collect::<String>())
        .collect()
}

pub fn encode_word(word: &str) -> Vec<Vec<String>> {
    word.chars()
        .filter(|c| positions(*c).is_some())
        .map(encode_char)
        .collect()
}

fn trim_char(rows: &[String]) -> Vec<String> {
    let mut min_col = 6;
    let mut max_col = 0;
    for row in rows {
        for (col, ch) in row.chars().enumerate() {
            if ch != ' ' {
                min_col = min_col.min(col);
                max_col = max_col.max(col);
            }
        }
    }
    rows.iter()
        .map(|row| {
            row.chars()
                .skip(min_col)
                .take(max_col - min_col + 1)
                .collect()
        })
        .collect()
}

pub fn get_display_lines(word: &str, compact: bool) -> Vec<String> {
    let mut chars = encode_word(word);
    if chars.is_empty() {
        return vec!["".into(), "".into(), "".into(), "".into(), "".into()];
    }
    if compact {
        chars = chars.iter().map(|c| trim_char(c)).collect();
    }
    let sep = if compact { " " } else { "  " };
    (0..5)
        .map(|row| {
            chars
                .iter()
                .map(|ch| ch[row].as_str())
                .collect::<Vec<_>>()
                .join(sep)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_semaphore() {
        let a = encode_char('A');
        assert_eq!(a.len(), 5);
        assert_eq!(a[2].chars().nth(3), Some('O'));
        assert_eq!(a[3].chars().nth(3), Some('|'));
        assert_eq!(get_display_lines("", false), vec!["", "", "", "", ""]);
        assert!(get_display_lines("IX", true)[0].len() < get_display_lines("IX", false)[0].len());
    }

    #[test]
    fn ix_display_matches_python() {
        assert_eq!(
            get_display_lines("IX", false),
            vec![
                " \\            / ",
                "  \\          /  ",
                "   O        O   ",
                "  /          \\  ",
                " /            \\ ",
            ]
        );
        assert_eq!(
            get_display_lines("IX", true),
            vec!["\\     /", " \\   / ", "  O O  ", " /   \\ ", "/     \\"]
        );
    }
}
