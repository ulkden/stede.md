// SPDX-License-Identifier: GPL-3.0-or-later
//! Wrapping lines into rows of cells, by display width.
//!
//! It lives in the core so scrolling (which moves by rows) and drawing agree
//! on where every row breaks: both come from one walk over the line. Wide
//! characters (CJK, emoji) take two cells, tabs stop every [`TAB_STOP`]
//! columns of the line, and control characters show as `�` so they can't
//! move the terminal's cursor.
//!
//! Lines wrap by words: a row may break after a space or tab, or on either
//! side of a wide character. A word wider than a whole row splits by cells.
//! Up to [`HANG`] spaces after a full row stay on it, past the edge (a front
//! end clips them), so a row doesn't start with the space between two words.
//! Spaces at the end of a line wrap instead, so they can be seen.
//! [`wrap_cells`] breaks at the exact cell instead, for code.

use unicode_width::UnicodeWidthChar;

/// Columns a tab advances to (a multiple of this).
pub const TAB_STOP: usize = 4;

/// Spaces that may hang past a full row: one between words, two after a
/// sentence.
pub const HANG: usize = 2;

/// Where a row may break.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Breaks {
    Words,
    Cells,
}

/// What a character is drawn as, and the cells it takes.
fn drawn(c: char) -> (char, usize) {
    let shown = if c.is_control() { '\u{FFFD}' } else { c };
    (shown, UnicodeWidthChar::width(shown).unwrap_or(0))
}

/// The cells of the word `rest` starts with: up to the next space, tab or
/// wide character. Stops counting once past `limit`, which is all the caller
/// needs to know.
fn word_width(rest: &str, limit: usize) -> usize {
    let mut total = 0;
    for c in rest.chars() {
        if c == ' ' || c == '\t' {
            break;
        }
        let (_, w) = drawn(c);
        if w > 1 {
            break;
        }
        total += w;
        if total > limit {
            break;
        }
    }
    total
}

/// Whether `rest` is only a few spaces or tabs: the end of a line, not the
/// gap before a word.
fn ends_in_spaces(rest: &str) -> bool {
    let mut chars = rest.chars();
    chars.by_ref().take(HANG).all(|c| c == ' ' || c == '\t') && chars.next().is_none()
}

/// Walks `line` as it wraps at `width`, calling `visit(row, shown, at)` for
/// each character drawn: its row, what shows, and its byte offset in `line`
/// (a tab's spaces all point at the tab). Stops when `visit` says so.
/// Returns the last row reached.
///
/// Which characters are drawn doesn't depend on the width, only the rows
/// they land on, so the count of characters before one is a place in the
/// text that survives a resize.
fn walk(
    line: &str,
    width: usize,
    breaks: Breaks,
    mut visit: impl FnMut(usize, char, usize) -> bool,
) -> usize {
    let width = width.max(1);
    let words = breaks == Breaks::Words;
    let mut row = 0;
    let mut col = 0;
    // The column in the whole line, which tab stops count from (rows wrap).
    let mut line_col = 0;
    // Whether a row may break before the next visible character.
    let mut may_break = false;
    for (at, c) in line.char_indices() {
        let (shown, w, times) = if c == '\t' {
            (' ', 1, TAB_STOP - line_col % TAB_STOP)
        } else {
            let (shown, w) = drawn(c);
            (shown, w, 1)
        };
        line_col += w * times;
        let space = words && (c == ' ' || c == '\t');
        let wide = words && w > 1;
        // Once one of a tab's cells hangs, the rest hang with it.
        let mut hanging = false;
        for _ in 0..times {
            let wraps = if col == 0 || w == 0 {
                // An empty row takes anything; a combining mark stays with
                // the character it marks.
                false
            } else if space {
                let past = col + w > width;
                // Spaces that end the line don't hang: they stay in view.
                let hangs = past
                    && col >= width
                    && (hanging || col < width + HANG)
                    && !ends_in_spaces(&line[at + c.len_utf8()..]);
                hanging |= hangs;
                past && !hangs
            } else if wide || may_break {
                // A new word (or wide character): all of it, or the next row.
                let need = if wide {
                    w
                } else {
                    word_width(&line[at..], width)
                };
                col + need > width
            } else {
                col + w > width
            };
            if wraps {
                row += 1;
                col = 0;
            }
            if !visit(row, shown, at) {
                return row;
            }
            col += w;
        }
        if w > 0 {
            may_break = space || wide;
        }
    }
    row
}

fn collect(
    line: &str,
    width: usize,
    breaks: Breaks,
    skip: usize,
    take: usize,
) -> Vec<(String, Vec<usize>)> {
    let end = skip.saturating_add(take);
    let mut rows: Vec<(String, Vec<usize>)> = Vec::new();
    walk(line, width, breaks, |row, shown, at| {
        if row >= end {
            return false;
        }
        if row >= skip {
            if rows.len() <= row - skip {
                rows.push((String::new(), Vec::new()));
            }
            let current = rows.last_mut().expect("just pushed");
            current.0.push(shown);
            current.1.push(at);
        }
        true
    });
    // An empty line still takes a row.
    if line.is_empty() && skip == 0 && take > 0 {
        rows.push((String::new(), Vec::new()));
    }
    rows
}

/// The rows from `skip` up to `skip + take` of `line` wrapped by words to
/// `width` cells. Only those rows are built, and the scan stops after the
/// last one, so a huge single line costs only as far as the rows asked for.
pub fn wrap_rows(line: &str, width: usize, skip: usize, take: usize) -> Vec<String> {
    wrap_rows_mapped(line, width, skip, take)
        .into_iter()
        .map(|(row, _)| row)
        .collect()
}

/// [`wrap_rows`], with the byte offset in `line` of each character of each
/// row (a tab's spaces all point at the tab), so matches found in the
/// source line can be lit where they're drawn.
pub fn wrap_rows_mapped(
    line: &str,
    width: usize,
    skip: usize,
    take: usize,
) -> Vec<(String, Vec<usize>)> {
    collect(line, width, Breaks::Words, skip, take)
}

/// Every row of `line` wrapped by words to `width`. At least one: an empty
/// line takes a row.
pub fn wrap(line: &str, width: usize) -> Vec<String> {
    wrap_rows(line, width, 0, usize::MAX)
}

/// Every row of `line` broken at the exact cell, for code, where spaces
/// matter. At least one.
pub fn wrap_cells(line: &str, width: usize) -> Vec<String> {
    collect(line, width, Breaks::Cells, 0, usize::MAX)
        .into_iter()
        .map(|(row, _)| row)
        .collect()
}

/// The wrapped row (0-based) that the character at byte `at` of `line`
/// is drawn on, at `width`. Past the end, the last row.
pub fn row_at(line: &str, width: usize, at: usize) -> usize {
    walk(line, width, Breaks::Words, |_, _, byte| byte < at)
}

/// How many rows `line` takes at `width`, without building them.
pub fn row_count(line: &str, width: usize) -> usize {
    walk(line, width, Breaks::Words, |_, _, _| true) + 1
}

/// The place in the text where row `row` starts at `width`: how many drawn
/// characters come before it. [`row_of`] finds it again at any width.
pub fn row_start(line: &str, width: usize, row: usize) -> usize {
    let mut before = 0;
    walk(line, width, Breaks::Words, |r, _, _| {
        if r >= row {
            return false;
        }
        before += 1;
        true
    });
    before
}

/// The row at `width` holding the drawn character with `before` characters
/// ahead of it (see [`row_start`]).
pub fn row_of(line: &str, width: usize, before: usize) -> usize {
    let mut seen = 0;
    walk(line, width, Breaks::Words, |_, _, _| {
        let found = seen == before;
        seen += 1;
        !found
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_by_display_width_with_tabs_and_controls() {
        assert_eq!(wrap("", 5), vec![""]);
        assert_eq!(wrap("abcdefg", 3), vec!["abc", "def", "g"]);
        // A wide character that doesn't fit moves to the next row whole.
        assert_eq!(wrap("ab日本", 3), vec!["ab", "日", "本"]);
        assert_eq!(wrap("\tx", 8), vec!["    x"]);
        assert_eq!(wrap("a\u{7}b", 8), vec!["a\u{FFFD}b"]);
        // Tab stops count from the start of the line, not of the row.
        assert_eq!(wrap("abcdefg\tx", 6), vec!["abcdef", "g x"]);
    }

    #[test]
    fn wraps_by_words() {
        assert_eq!(wrap("the quick brown fox", 9), ["the quick ", "brown fox"]);
        // The space between two words hangs; two after a sentence do too.
        assert_eq!(wrap("abc def", 3), ["abc ", "def"]);
        assert_eq!(wrap("end.  Next", 4), ["end.  ", "Next"]);
        // Spaces that end the line wrap into view, as a match on them must.
        assert_eq!(wrap("abc  ", 3), ["abc", "  "]);
        assert_eq!(wrap("abc ", 3), ["abc", " "]);
        // Past that, spaces wrap like anything else.
        assert_eq!(wrap("abc    d", 3), ["abc  ", "  d"]);
        // A word wider than a row starts on its own, then splits by cells.
        assert_eq!(wrap("a bcdefgh i", 3), ["a ", "bcd", "efg", "h i"]);
        // A row may break on either side of a wide character.
        assert_eq!(wrap("ab 日本語", 5), ["ab 日", "本語"]);
        assert_eq!(wrap("日本abcd", 6), ["日本", "abcd"]);
        // A combining mark stays with its letter, even past a full row.
        assert_eq!(wrap("ab e\u{301}f", 4), ["ab ", "e\u{301}f"]);
        // A tab at a full row hangs whole: no stray spaces start the next.
        assert_eq!(wrap("abcd\tx", 4), ["abcd    ", "x"]);
        assert_eq!(wrap("abcde\tx", 5), ["abcde   ", "x"]);
        // Tabs are spaces a row may break after.
        assert_eq!(wrap("ab\tcdef", 5), ["ab  ", "cdef"]);
        // Code breaks at the cell.
        assert_eq!(wrap_cells("the quick", 6), ["the qu", "ick"]);
    }

    #[test]
    fn a_place_in_the_text_survives_a_resize() {
        let line = "alpha beta gamma delta epsilon zeta eta theta\tiota kappa";
        let rows = wrap(line, 12);
        for row in 0..rows.len() {
            let before = row_start(line, 12, row);
            assert_eq!(row_of(line, 12, before), row, "row {row} comes back");
            // At another width, the same character leads or sits inside its row.
            for width in [1, 5, 20, 80] {
                let there = row_of(line, width, before);
                assert!(row_start(line, width, there) <= before);
                assert!(
                    there + 1 == row_count(line, width)
                        || row_start(line, width, there + 1) > before
                );
            }
        }
        assert_eq!(row_of("", 5, 0), 0);
    }

    #[test]
    fn a_window_of_rows_and_counts_agree() {
        let line = "the quick brown fox jumps over the lazy dog";
        let all = wrap(line, 7);
        assert_eq!(row_count(line, 7), all.len());
        assert_eq!(wrap_rows(line, 7, 2, 3), all[2..5].to_vec());
        assert_eq!(wrap_rows(line, 7, 5, 99), all[5..].to_vec());
        assert!(wrap_rows(line, 7, 99, 3).is_empty());
        let lines = [
            "",
            "ab日本",
            "\t\tx",
            "abcdefg\tx",
            "a  bb   ccc    dddd     ",
            "日本 語abc\u{301} 🎉🎉 x",
        ];
        for l in lines {
            for w in 1..12 {
                let rows = wrap_rows_mapped(l, w, 0, usize::MAX);
                assert_eq!(row_count(l, w), rows.len(), "{l:?} at {w}");
                // Every byte is on the row `row_at` says.
                for (r, (_, offsets)) in rows.iter().enumerate() {
                    // A tab can span rows: its first cell's row counts.
                    for &at in offsets {
                        let first = rows.iter().position(|(_, o)| o.contains(&at));
                        assert_eq!(Some(row_at(l, w, at)), first, "{l:?} {w} {r}");
                    }
                }
            }
        }
    }

    #[test]
    fn rows_map_back_to_source_bytes() {
        let rows = wrap_rows_mapped("a\tb日c", 4, 0, 9);
        assert_eq!(rows[0], ("a   ".to_owned(), vec![0, 1, 1, 1]));
        assert_eq!(rows[1], ("b日c".to_owned(), vec![2, 3, 6]));
        assert_eq!(row_at("abcdefg", 3, 0), 0);
        assert_eq!(row_at("abcdefg", 3, 3), 1);
        assert_eq!(row_at("abcdefg", 3, 6), 2);
        // A wide character that wraps whole is on the next row.
        assert_eq!(row_at("ab日", 3, 2), 1);
    }

    #[test]
    fn a_huge_line_stops_early() {
        for line in ["x".repeat(10_000_000), "word ".repeat(2_000_000)] {
            let start = std::time::Instant::now();
            assert_eq!(wrap_rows(&line, 80, 0, 5).len(), 5);
            assert!(start.elapsed() < std::time::Duration::from_millis(50));
        }
    }
}
