use super::TextInputMode;
use std::ops::Range;

pub(super) fn normalize_text_for_mode(text: &str, mode: TextInputMode) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    if mode.is_multiline() {
        normalized
    } else {
        normalized.replace('\n', " ")
    }
}

pub(super) fn clamp_offset_to_text(text: &str, mut offset: usize) -> usize {
    offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

pub(super) fn clamp_range_to_text(text: &str, range: Range<usize>) -> Range<usize> {
    let start = clamp_offset_to_text(text, range.start.min(range.end));
    let end = clamp_offset_to_text(text, range.end.max(range.start));
    start..end
}

pub(super) fn utf8_offset_from_utf16(text: &str, offset: usize) -> usize {
    let mut utf8_offset = 0;
    let mut utf16_count = 0;
    for character in text.chars() {
        if utf16_count >= offset {
            break;
        }
        utf16_count += character.len_utf16();
        utf8_offset += character.len_utf8();
    }
    utf8_offset
}

pub(super) fn utf16_offset_from_utf8(text: &str, offset: usize) -> usize {
    let mut utf16_offset = 0;
    let mut utf8_count = 0;
    for character in text.chars() {
        if utf8_count >= offset {
            break;
        }
        utf8_count += character.len_utf8();
        utf16_offset += character.len_utf16();
    }
    utf16_offset
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WordCharacterClass {
    Whitespace,
    Alphanumeric,
    Cjk,
    Punctuation,
}

pub(super) fn word_character_class(character: char) -> WordCharacterClass {
    if character.is_whitespace() {
        WordCharacterClass::Whitespace
    } else if matches!(
        character as u32,
        0x2E80..=0x9FFF
            | 0xF900..=0xFAFF
            | 0xAC00..=0xD7AF
            | 0x20000..=0x2FA1F
            | 0xFF66..=0xFF9D
    ) {
        WordCharacterClass::Cjk
    } else if character.is_alphanumeric() || character == '_' {
        WordCharacterClass::Alphanumeric
    } else {
        WordCharacterClass::Punctuation
    }
}

pub(super) fn previous_word_boundary(text: &str, offset: usize) -> usize {
    let offset = clamp_offset_to_text(text, offset);
    let mut index = offset;
    let mut class: Option<WordCharacterClass> = None;
    for (byte_index, character) in text[..offset].char_indices().rev() {
        let character_class = word_character_class(character);
        if class.is_none() && character_class == WordCharacterClass::Whitespace {
            index = byte_index;
            continue;
        }
        match class {
            None => {
                class = Some(character_class);
                index = byte_index;
            }
            Some(existing) if existing == character_class => {
                index = byte_index;
            }
            Some(_) => break,
        }
    }
    index
}

pub(super) fn next_word_boundary(text: &str, offset: usize) -> usize {
    let offset = clamp_offset_to_text(text, offset);
    let mut class: Option<WordCharacterClass> = None;
    for (byte_index, character) in text[offset..].char_indices() {
        let character_class = word_character_class(character);
        if class.is_none() && character_class == WordCharacterClass::Whitespace {
            continue;
        }
        match class {
            None => class = Some(character_class),
            Some(existing) if existing == character_class => {}
            Some(_) => return offset + byte_index,
        }
    }
    text.len()
}

pub(super) fn word_range_at_offset(text: &str, offset: usize) -> Range<usize> {
    if text.is_empty() {
        return 0..0;
    }
    let probe = clamp_offset_to_text(text, offset);
    if let Some(timestamp_range) = timestamp_range_at_offset(text, probe) {
        return timestamp_range;
    }
    let mut probe = probe;
    if probe == text.len() {
        probe = text
            .char_indices()
            .last()
            .map(|(index, _)| index)
            .unwrap_or(0);
    }
    let Some(probe_character) = text[probe..].chars().next() else {
        return text.len()..text.len();
    };
    let class = word_character_class(probe_character);
    let mut start = probe;
    for (byte_index, character) in text[..probe].char_indices().rev() {
        if word_character_class(character) == class {
            start = byte_index;
        } else {
            break;
        }
    }
    let mut end = probe + probe_character.len_utf8();
    for (_, character) in text[end..].char_indices() {
        if word_character_class(character) == class {
            end += character.len_utf8();
        } else {
            break;
        }
    }
    start..end
}

pub(super) fn timestamp_range_at_offset(text: &str, offset: usize) -> Option<Range<usize>> {
    for (start, character) in text.char_indices() {
        if character != '[' {
            continue;
        }
        let content_start = start + 1;
        let Some(relative_end) = text[content_start..].find(']') else {
            continue;
        };
        let end = content_start + relative_end;
        if offset < start || offset > end {
            continue;
        }
        if valid_lrc_timestamp_content(&text[content_start..end]) {
            return Some(start..end + 1);
        }
    }
    None
}

pub(super) fn valid_lrc_timestamp_content(content: &str) -> bool {
    let Some((minutes, seconds_and_fraction)) = content.split_once(':') else {
        return false;
    };
    if minutes.is_empty()
        || minutes.len() > 3
        || !minutes.chars().all(|character| character.is_ascii_digit())
    {
        return false;
    }
    let (seconds, fraction) = seconds_and_fraction
        .split_once('.')
        .map(|(seconds, fraction)| (seconds, Some(fraction)))
        .unwrap_or((seconds_and_fraction, None));
    if seconds.len() != 2 || !seconds.chars().all(|character| character.is_ascii_digit()) {
        return false;
    }
    fraction.is_none_or(|fraction| {
        (1..=3).contains(&fraction.len())
            && fraction.chars().all(|character| character.is_ascii_digit())
    })
}

pub(super) fn logical_line_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for (index, character) in text.char_indices() {
        if character == '\n' {
            ranges.push(start..index);
            start = index + 1;
        }
    }
    ranges.push(start..text.len());
    ranges
}

pub(super) fn line_range_at_offset(text: &str, offset: usize) -> Range<usize> {
    let offset = clamp_offset_to_text(text, offset);
    let ranges = logical_line_ranges(text);
    ranges
        .iter()
        .find(|range| offset <= range.end)
        .cloned()
        .or_else(|| ranges.last().cloned())
        .unwrap_or(0..0)
}
