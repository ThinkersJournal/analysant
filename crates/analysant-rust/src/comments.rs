// SPDX-License-Identifier: MIT OR Apache-2.0
//! Comment text of Rust source, by line. `syn` drops plain comments, so this is a small lexer: it skips
//! string, raw-string, byte-string and character literals (a `//` inside a literal is not a comment) and
//! reports every comment's text with the line it starts on.

/// `(line, text)` for each comment, line numbers starting at 1. A block comment is reported per line.
pub(crate) fn comment_lines(src: &str) -> Vec<(u32, String)> {
    let b: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1u32;
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c == '/' && next == Some('/') {
            let start = i;
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            out.push((line, b[start..i].iter().collect()));
        } else if c == '/' && next == Some('*') {
            let mut depth = 1;
            i += 2;
            let mut cur = String::new();
            let mut cur_line = line;
            while i < b.len() && depth > 0 {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else if b[i] == '\n' {
                    out.push((cur_line, std::mem::take(&mut cur)));
                    line += 1;
                    cur_line = line;
                    i += 1;
                } else {
                    cur.push(b[i]);
                    i += 1;
                }
            }
            out.push((cur_line, cur));
        } else if c == '"' {
            i = skip_string(&b, i + 1, &mut line);
        } else if (c == 'r' || (c == 'b' && next == Some('r'))) && is_raw_start(&b, i) {
            i = skip_raw(&b, i, &mut line);
        } else if c == 'b' && next == Some('"') {
            i = skip_string(&b, i + 2, &mut line);
        } else if c == '\'' {
            i = skip_char_or_lifetime(&b, i);
        } else {
            i += 1;
        }
    }
    out
}

fn skip_string(b: &[char], mut i: usize, line: &mut u32) -> usize {
    while i < b.len() {
        match b[i] {
            '\\' => {
                // A backslash before a real newline (a string continuation) still ends a line.
                if b.get(i + 1) == Some(&'\n') {
                    *line += 1;
                }
                i += 2;
            }
            '"' => return i + 1,
            '\n' => {
                *line += 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    i
}

/// `r"`, `r#"`, `br"`, `br#"` at `i`, and the `r` is not the tail of a longer identifier.
fn is_raw_start(b: &[char], i: usize) -> bool {
    if i > 0 && (b[i - 1].is_alphanumeric() || b[i - 1] == '_') {
        return false;
    }
    let mut j = i;
    if b[j] == 'b' {
        j += 1;
    }
    if b.get(j) != Some(&'r') {
        return false;
    }
    j += 1;
    while b.get(j) == Some(&'#') {
        j += 1;
    }
    b.get(j) == Some(&'"')
}

fn skip_raw(b: &[char], i: usize, line: &mut u32) -> usize {
    let mut j = i;
    if b[j] == 'b' {
        j += 1;
    }
    j += 1;
    let mut hashes = 0;
    while b.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    j += 1;
    while j < b.len() {
        if b[j] == '\n' {
            *line += 1;
        }
        if b[j] == '"' && (0..hashes).all(|k| b.get(j + 1 + k) == Some(&'#')) {
            return j + 1 + hashes;
        }
        j += 1;
    }
    j
}

/// A `'` starts a character literal (`'x'`, `'\n'`) or a lifetime (`'a`). Only the first is skipped.
fn skip_char_or_lifetime(b: &[char], i: usize) -> usize {
    if b.get(i + 1) == Some(&'\\') {
        let mut j = i + 2;
        while j < b.len() && b[j] != '\'' {
            j += 1;
        }
        return j + 1;
    }
    if b.get(i + 2) == Some(&'\'') {
        return i + 3;
    }
    i + 1
}

/// Words of a comment: maximal runs of alphanumerics and `_`, two characters or longer.
pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.chars().count() >= 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(src: &str) -> Vec<(u32, String)> {
        comment_lines(src)
    }

    fn v(rows: &[(u32, &str)]) -> Vec<(u32, String)> {
        rows.iter().map(|(n, t)| (*n, (*t).to_string())).collect()
    }

    #[test]
    fn a_line_comment_is_reported_whole_with_its_line() {
        assert_eq!(
            c("a // one\nb // two\n"),
            v(&[(1, "// one"), (2, "// two")])
        );
        assert_eq!(
            c("x;// glued\ny/z // d\n"),
            v(&[(1, "// glued"), (2, "// d")])
        );
        assert_eq!(c("a /= b\n/ x\n"), v(&[]));
        assert_eq!(c("// it's \"x\"\n"), v(&[(1, "// it's \"x\"")]));
        assert_eq!(c("//"), v(&[(1, "//")]));
    }

    #[test]
    fn a_block_comment_is_reported_per_line_without_its_delimiters() {
        assert_eq!(
            c("x /* a\nb */ y\n/* c */"),
            v(&[(1, " a"), (2, "b "), (3, " c ")])
        );
        assert_eq!(c("x;/* c */"), v(&[(1, " c ")]));
        assert_eq!(c("a */ b // x"), v(&[(1, "// x")]));
        // After a multi-line block the line count carries on.
        assert_eq!(
            c("/* a\nb */ // z"),
            v(&[(1, " a"), (2, "b "), (2, "// z")])
        );
        // Quotes and slashes inside a block are text.
        assert_eq!(c("/* \" // */ // yes"), v(&[(1, " \" // "), (1, "// yes")]));
    }

    #[test]
    fn block_comments_nest_and_may_be_left_open() {
        assert_eq!(c("/* a /* b */ c */ d"), v(&[(1, " a  b  c ")]));
        assert_eq!(c("/* abc"), v(&[(1, " abc")]));
        assert_eq!(c("/* a\nb"), v(&[(1, " a"), (2, "b")]));
    }

    #[test]
    fn a_comment_marker_inside_a_string_is_not_a_comment() {
        assert_eq!(c("let s = \"a // no\nb\"; // yes\n"), v(&[(2, "// yes")]));
        assert_eq!(c("let s = \"q\\\" // no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("b\"// no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("\"x\"\n// yes"), v(&[(2, "// yes")]));
        assert_eq!(c("\"unterminated // no"), v(&[]));
        assert_eq!(c("\"a\\"), v(&[]));
    }

    #[test]
    fn a_comment_marker_inside_a_raw_string_is_not_a_comment() {
        assert_eq!(c("r\"// no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("r#\"a \" // no\"#; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("r##\"x\"# // no\"##; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("br\"// no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("br#\"// no\"#; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("r\"a\nb\"; // yes"), v(&[(2, "// yes")]));
        assert_eq!(c("r\"// no"), v(&[]));
        assert_eq!(c("r\"// no\""), v(&[]));
    }

    #[test]
    fn an_r_ending_a_longer_word_does_not_start_a_raw_string() {
        assert_eq!(c("bar\"a\\\"b // no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("x_r\"a\\\"b // no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("let r = 1; // c"), v(&[(1, "// c")]));
        assert_eq!(c("r#type // c"), v(&[(1, "// c")]));
        assert_eq!(c("br // c"), v(&[(1, "// c")]));
    }

    #[test]
    fn a_character_literal_is_skipped_and_a_lifetime_is_not() {
        assert_eq!(c("let c = '\"'; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("let c = '\\n'; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("let c = '\\\\'; \"// no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(c("'\\''; \"// no\"; // yes"), v(&[(1, "// yes")]));
        assert_eq!(
            c("fn f<'a>() {} // one\nlet c = 'x'; // two"),
            v(&[(1, "// one"), (2, "// two")])
        );
        assert_eq!(c("let c = 'a'; let d = 'b'; // yes"), v(&[(1, "// yes")]));
        // An escape that never closes ends at the end of the text.
        assert_eq!(c("'\\x"), v(&[]));
    }

    #[test]
    fn a_raw_byte_string_hides_comment_markers_and_so_does_a_raw_string_after_code() {
        assert_eq!(c("let s = br\"a // b\"; // yes\n"), v(&[(1, "// yes")]));
        assert_eq!(c("let s = br#\"a \"// b\"#; // yes\n"), v(&[(1, "// yes")]));
        assert_eq!(c("let s = r\"// no\"; // yes\n"), v(&[(1, "// yes")]));
    }

    #[test]
    fn a_character_literal_with_an_escape_is_skipped_to_its_closing_quote() {
        assert_eq!(c("f('\\n','\"'); // yes\n"), v(&[(1, "// yes")]));
        assert_eq!(c("let q = '\\'';// yes\n"), v(&[(1, "// yes")]));
        assert_eq!(c("let q = '\\\"'; // yes\n"), v(&[(1, "// yes")]));
    }

    #[test]
    fn an_escaped_quote_at_the_start_of_a_string_does_not_end_it() {
        // The backslash is the first character after the opening quote; stepping back instead of
        // forward would underflow here.
        assert_eq!(c("\"\\\" // no\"; // yes\n"), v(&[(1, "// yes")]));
        assert_eq!(c("let s = \"a\\\" // no\"; // yes\n"), v(&[(1, "// yes")]));
    }

    #[test]
    fn a_backslash_newline_inside_a_string_still_counts_the_line() {
        // Control: a plain newline inside a string is counted.
        assert_eq!(c("let s = \"a\nb\"; // yes\n"), v(&[(2, "// yes")]));
        // The same with a string continuation (a backslash, then a real newline).
        assert_eq!(c("let s = \"a\\\nb\"; // yes\n"), v(&[(2, "// yes")]));
    }
}
