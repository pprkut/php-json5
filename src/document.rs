// SPDX-FileCopyrightText: Copyright 2026 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

//! Changes to the document that some flags need, as the parser doesn't support them

use std::iter;

/// Replaces each byte that isn't part of a valid UTF-8 character with U+FFFD
///
/// Also returns the offsets of the replaced bytes in the new document.
pub fn substitute_invalid_utf8(document: &[u8]) -> (String, Vec<usize>) {
    let mut result = String::with_capacity(document.len());
    let mut offsets = Vec::new();

    for chunk in document.utf8_chunks() {
        result.push_str(chunk.valid());

        for _ in chunk.invalid() {
            offsets.push(result.len());
            result.push('\u{FFFD}');
        }
    }

    (result, offsets)
}

/// Removes the characters at the offsets, which have to be sorted, from the strings in the document
///
/// The document has to be valid. Just leaving out the characters could change the meaning of the
/// ones around them, like in an escape sequence. An escaped line break has no such effect and isn't
/// part of the string either.
pub fn remove_from_strings(document: &str, offsets: &[usize]) -> String {
    let mut result = String::with_capacity(document.len());
    let mut start = 0;

    for token in tokens(document) {
        if token.starts_with(['"', '\'']) {
            let mut is_escaped = false;

            for (offset, c) in token.char_indices() {
                if offsets.binary_search(&(start + offset)).is_ok() {
                    result.push_str(if is_escaped { "\n" } else { "\\\n" });
                    is_escaped = false;
                } else {
                    result.push(c);
                    is_escaped = c == '\\' && !is_escaped;
                }
            }
        } else {
            result.push_str(token);
        }

        start += token.len();
    }

    result
}

/// Turns integers that are too big for PHP into strings
///
/// The document has to be valid.
pub fn quote_big_integers(document: &str) -> String {
    let mut result = String::with_capacity(document.len());

    for token in tokens(document) {
        match big_integer(token) {
            Some(integer) => {
                result.push('"');
                result.push_str(&integer);
                result.push('"');
            }
            None => result.push_str(token),
        }
    }

    result
}

/// Splits a document into strings, comments, words and other characters
///
/// Words are numbers, literals and unquoted keys.
fn tokens(document: &str) -> impl Iterator<Item = &str> {
    let mut rest = document;

    iter::from_fn(move || {
        let (token, remaining) = rest.split_at(token_len(rest));
        rest = remaining;

        (!token.is_empty()).then_some(token)
    })
}

/// Returns the length of the token the document starts with
fn token_len(document: &str) -> usize {
    let is_line_end = |c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
    let is_word = |c: char| {
        !c.is_whitespace()
            && !matches!(
                c,
                '{' | '}' | '[' | ']' | ':' | ',' | '"' | '\'' | '/' | '\u{FEFF}'
            )
    };

    let first = document.chars().next().map_or(0, char::len_utf8);

    match document.as_bytes() {
        [quote @ (b'"' | b'\''), ..] => string_len(document, *quote),
        [b'/', b'*', ..] => document[2..].find("*/").map(|end| end + 4),
        [b'/', ..] => document.find(is_line_end),
        _ if document.starts_with(is_word) => document.find(|c| !is_word(c)),
        _ => Some(first),
    }
    .unwrap_or(document.len())
}

/// Returns the length of the string the document starts with, including the quotes
fn string_len(document: &str, quote: u8) -> Option<usize> {
    let mut bytes = document.bytes().enumerate().skip(1);

    while let Some((offset, byte)) = bytes.next() {
        if byte == quote {
            return Some(offset + 1);
        }

        if byte == b'\\' {
            bytes.next();
        }
    }

    None
}

/// Returns the integer as a decimal number if it's too big for PHP
fn big_integer(word: &str) -> Option<String> {
    let (sign, digits) = match word.strip_prefix('-') {
        Some(digits) => ("-", digits),
        None => ("", word.strip_prefix('+').unwrap_or(word)),
    };
    let hex = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"));

    let integer = if let Some(hex) = hex {
        // The parser doesn't support more than 128 bits either
        format!("{sign}{}", u128::from_str_radix(hex, 16).ok()?)
    } else if digits.starts_with(|c: char| c.is_ascii_digit())
        && digits.bytes().all(|b| b.is_ascii_digit())
    {
        format!("{sign}{digits}")
    } else {
        return None;
    };

    integer.parse::<i64>().is_err().then_some(integer)
}
