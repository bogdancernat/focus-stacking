//! The file name a stack's result is exported under: from the name the user gave the
//! stack, or else from its first and last files.

use stack_core::{FocusStack, Frame};

/// Extension of exported files.
const EXTENSION: &str = "tif";

/// Separates the words of a file name made from a stack's name.
const WORD_SEPARATOR: char = '-';

/// The file name for `stack`'s result: its `name` in lower case with dashes between
/// the words, such as `bee-on-flower.tif`, or without a usable name, its first and
/// last files, such as `P9150001-P9150020.tif`.
pub fn export_file_name(stack: &FocusStack, name: Option<&str>) -> String {
    match name.and_then(slug) {
        Some(stem) => format!("{stem}.{EXTENSION}"),
        None => frames_file_name(stack),
    }
}

/// `name` in lower case, with one dash wherever spaces or punctuation separate its
/// words. `None` if it has no letters or digits at all.
fn slug(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    let words: Vec<&str> = lower
        .split(|char: char| !(char.is_alphanumeric() || char == '_'))
        .filter(|word| !word.is_empty())
        .collect();
    (!words.is_empty()).then(|| words.join(&WORD_SEPARATOR.to_string()))
}

/// The file name from `stack`'s first and last files.
fn frames_file_name(stack: &FocusStack) -> String {
    let stem = |frame: Option<&Frame>| {
        let stem = frame?.path.file_stem()?;
        Some(stem.to_string_lossy().into_owned())
    };
    match (stem(stack.frames.first()), stem(stack.frames.last())) {
        (Some(first), Some(last)) if first != last => format!("{first}-{last}.{EXTENSION}"),
        (Some(first), _) => format!("{first}.{EXTENSION}"),
        (None, _) => format!("stack.{EXTENSION}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_lowercases_and_dashes_words() {
        assert_eq!(slug("Bee on Flower").as_deref(), Some("bee-on-flower"));
        assert_eq!(slug("  Moss   #2 ").as_deref(), Some("moss-2"));
        assert_eq!(slug("Fly / eye: macro").as_deref(), Some("fly-eye-macro"));
        assert_eq!(slug("Käfer_01").as_deref(), Some("käfer_01"));
        assert_eq!(slug("already-dashed").as_deref(), Some("already-dashed"));
    }

    #[test]
    fn slug_of_punctuation_only_is_none() {
        assert_eq!(slug(" -- !! "), None);
        assert_eq!(slug(""), None);
    }

    #[test]
    fn unnamed_stack_uses_its_files() {
        let stack = FocusStack { frames: Vec::new() };
        assert_eq!(export_file_name(&stack, None), "stack.tif");
        assert_eq!(export_file_name(&stack, Some("?!")), "stack.tif");
        assert_eq!(export_file_name(&stack, Some("Bee")), "bee.tif");
    }
}
