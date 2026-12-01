//! Lexical checks for the XML 1.0 subset accepted by the component loader.
use super::{xml_space, ConstructionError, Token};

pub(super) fn legal_char(c: char) -> bool {
    matches!(c, '\t' | '\r' | '\n' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

fn name_start(c: char) -> bool {
    matches!(c, '_' | 'A'..='Z' | 'a'..='z' | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}' | '\u{f8}'..='\u{2ff}' |
        '\u{370}'..='\u{37d}' | '\u{37f}'..='\u{1fff}' | '\u{200c}'..='\u{200d}' | '\u{2070}'..='\u{218f}' |
        '\u{2c00}'..='\u{2fef}' | '\u{3001}'..='\u{d7ff}' | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}' | '\u{10000}'..='\u{effff}')
}

pub(super) fn check_name(token: &Token) -> Result<(), ConstructionError> {
    let parts = token.spelling.split(':');
    if parts.clone().count() > 2 || !parts.into_iter().all(|part| {
        let mut chars = part.chars();
        chars.next().is_some_and(name_start) && chars.all(|c| name_start(c) || matches!(c, '-' | '.' | '0'..='9' | '\u{b7}' | '\u{300}'..='\u{36f}' | '\u{203f}'..='\u{2040}'))
    }) {
        return Err(token.error("invalid XML qualified name"));
    }
    Ok(())
}

pub(super) fn decode(raw: &str, token: &Token) -> Result<String, ConstructionError> {
    let mut decoded = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some((literal, reference)) = rest.split_once('&') {
        decoded.push_str(literal);
        let (entity, suffix) = reference
            .split_once(';')
            .ok_or_else(|| token.error("unterminated XML entity"))?;
        let scalar = match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            numeric if numeric.starts_with('#') => {
                let (digits, radix) = match numeric.strip_prefix("#x") {
                    Some(hex) => (hex, 16),
                    None => (&numeric[1..], 10),
                };
                let value = digits.chars().try_fold(0u32, |value, digit| {
                    value
                        .checked_mul(radix)?
                        .checked_add(digit.to_digit(radix)?)
                });
                value
                    .and_then(char::from_u32)
                    .filter(|c| legal_char(*c))
                    .ok_or_else(|| token.error("illegal XML character reference"))?
            }
            _ => return Err(token.error(format!("unknown XML entity '&{entity};'"))),
        };
        decoded.push(scalar);
        rest = suffix;
    }
    decoded.push_str(rest);
    Ok(decoded)
}

pub(super) struct Attribute<'a> {
    pub key: &'a str,
    pub token: Token,
    pub raw: &'a str,
}

// Work on the exact slice between the element name and closing delimiter. Advancing
// by borrowed UTF-8 substrings keeps offsets correct even for repeated literals.
pub(super) fn attributes(
    mut tail: &str,
    end: usize,
) -> Result<Vec<Attribute<'_>>, ConstructionError> {
    let mut result = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    while !tail.is_empty() {
        let separated = tail.starts_with(xml_space);
        tail = tail.trim_start_matches(xml_space);
        if tail.is_empty() {
            break;
        }
        let count = tail
            .find(|c| xml_space(c) || c == '=')
            .unwrap_or(tail.len());
        let key = &tail[..count];
        let token = Token::new(key, end - tail.len());
        if !separated {
            return Err(token.error("expected whitespace before attribute"));
        }
        check_name(&token)?;
        if !seen.insert(key) {
            return Err(token.error("duplicate attribute"));
        }
        tail = tail[count..].trim_start_matches(xml_space);
        tail = tail
            .strip_prefix('=')
            .ok_or_else(|| token.error("expected '=' and a quoted value"))?
            .trim_start_matches(xml_space);
        let quote = tail
            .chars()
            .next()
            .filter(|c| matches!(c, '\'' | '"'))
            .ok_or_else(|| token.error("expected quoted attribute value"))?;
        tail = &tail[1..];
        let length = tail
            .find(quote)
            .ok_or_else(|| token.error("missing closing quote"))?;
        let raw = &tail[..length];
        if raw.contains('<') {
            return Err(token.error("raw '<' in attribute value"));
        }
        result.push(Attribute { key, token, raw });
        tail = &tail[length + 1..];
    }
    Ok(result)
}

pub(super) fn declaration(raw: &str) -> Result<(), ConstructionError> {
    let fields = attributes(&raw[5..raw.len() - 2], raw.len() - 2)?;
    let mut fields = fields.iter();
    if !fields
        .next()
        .is_some_and(|a| a.key == "version" && a.raw == "1.0")
    {
        return Err(Token::new("xml", 2).error("expected XML version='1.0' first"));
    }
    let mut rest = fields.peekable();
    if rest.peek().is_some_and(|a| a.key == "encoding") {
        let encoding = rest.next().unwrap();
        if !encoding.raw.eq_ignore_ascii_case("UTF-8") {
            return Err(encoding.token.error("expected UTF-8 encoding"));
        }
    }
    if rest.peek().is_some_and(|a| a.key == "standalone") {
        let flag = rest.next().unwrap();
        if !matches!(flag.raw, "yes" | "no") {
            return Err(flag.token.error("expected 'yes' or 'no'"));
        }
    }
    if let Some(extra) = rest.next() {
        return Err(extra.token.error("unexpected declaration field"));
    }
    Ok(())
}
