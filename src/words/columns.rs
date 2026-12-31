// Copyright 2026 Roberto Leinardi.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! Text laid out in the columns of a terminal or of a monospace text: a Chinese character takes two
//! of them, a combining mark none, so nothing here counts characters.

use unicode_width::{UnicodeWidthChar as _, UnicodeWidthStr as _};

/// How many columns `text` takes.
pub(crate) fn display_width(text: &str) -> usize {
    text.width()
}

/// `text` padded with spaces to `width` columns; never cut.
pub(crate) fn padded(text: &str, width: usize) -> String {
    format!(
        "{text}{}",
        " ".repeat(width.saturating_sub(display_width(text)))
    )
}

/// The full-width punctuation that never starts a line: it closes what is before it.
const CLOSING: &str = "，。、；：？！）》」』】〉〕］｝…—・％";
/// The full-width punctuation that never ends a line: it opens what is after it.
const OPENING: &str = "（《「『【〈〔［｛";

/// Whether a line may break between `before` and `after`, with no space there: only between two wide
/// characters, as Chinese is written.
fn breaks_between(before: char, after: char) -> bool {
    let is_wide = |character: char| character.width() == Some(2);
    is_wide(before) && is_wide(after) && !OPENING.contains(before) && !CLOSING.contains(after)
}

/// `word` in the pieces a line may break between.
fn pieces(word: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut before = None;
    for (index, character) in word.char_indices() {
        if before.is_some_and(|before| breaks_between(before, character)) {
            pieces.push(&word[start..index]);
            start = index;
        }
        before = Some(character);
    }
    pieces.push(&word[start..]);
    pieces
}

/// `text` in lines of at most `width` columns, broken at spaces and between wide characters. A piece
/// longer than a line stays whole. A no-break space (U+00A0, U+202F) belongs to its word: it is kept,
/// and no line breaks at it.
pub(crate) fn wrapped(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split([' ', '\n']).filter(|word| !word.is_empty()) {
        for (index, piece) in pieces(word).into_iter().enumerate() {
            let space = usize::from(index == 0 && !line.is_empty());
            if !line.is_empty() && display_width(&line) + space + display_width(piece) > width {
                lines.push(std::mem::take(&mut line));
            } else if space > 0 {
                line.push(' ');
            }
            line.push_str(piece);
        }
    }
    lines.push(line);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_character_takes_two_columns() {
        assert_eq!(display_width("Tctl"), 4);
        assert_eq!(display_width("处理器"), 6);
        assert_eq!(display_width("73,5 °C"), 7);
        assert_eq!(padded("处理器", 8), "处理器  ");
        assert_eq!(padded("Tctl", 8), "Tctl    ");
        assert_eq!(padded("longer", 3), "longer");
    }

    #[test]
    fn lines_break_at_spaces() {
        assert_eq!(
            wrapped("one two  three\nfour", 9),
            ["one two", "three", "four"]
        );
        assert_eq!(
            wrapped("a --very-long-option b", 6),
            ["a", "--very-long-option", "b"]
        );
        assert_eq!(wrapped("", 9), [""]);
    }

    #[test]
    fn chinese_breaks_between_characters_but_not_before_its_punctuation() {
        let text = "在终端中运行一项测试或一个序列，并把它保存在历史记录中。安全选项（见下文）只对这一次运行生效，按 Ctrl+C 可以停止。";
        for width in 10..40 {
            let lines = wrapped(text, width);
            for line in &lines {
                assert!(display_width(line) <= width, "{width}: {line}");
                assert!(
                    !line.starts_with(|first| CLOSING.contains(first)),
                    "{width}: {line}"
                );
                assert!(
                    !line.ends_with(|last| OPENING.contains(last)),
                    "{width}: {line}"
                );
            }
            let kept = |text: &str| text.replace(' ', "");
            assert_eq!(kept(&lines.concat()), kept(text), "{width}");
        }
    }

    /// The spaces of French punctuation are part of the word, wherever the line's edge falls.
    #[test]
    fn a_no_break_space_is_kept_and_never_broken_at() {
        let text = "Lancer le «\u{a0}texte\u{a0}» partagé\u{202f}: une séquence\u{202f}; ou «\u{202f}rien\u{202f}»\u{202f}!";
        let count = |text: &str| {
            text.chars()
                .filter(|character| matches!(character, '\u{a0}' | '\u{202f}'))
                .count()
        };
        for width in 12..60 {
            let lines = wrapped(text, width);
            assert_eq!(lines.join(" "), text, "{width}");
            assert_eq!(lines.iter().map(|line| count(line)).sum::<usize>(), 7);
            for line in &lines {
                assert!(
                    !line.ends_with(['«', '\u{a0}', '\u{202f}']),
                    "{width}: {line}"
                );
                assert!(!line.starts_with(['»', ':', ';', '!']), "{width}: {line}");
            }
        }
    }
}
