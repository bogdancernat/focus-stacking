//! The names the user gave stacks, remembered between runs.
//!
//! A stack is known by the key its result is cached under, which comes from its
//! frames' file names, sizes and times: the name follows the files when the folder
//! is moved or renamed, and stays with them through exclusions and restacks.

use std::collections::BTreeMap;

use stack_core::CacheKey;

/// Separates a key from its name in the stored text. Names never hold one: control
/// characters are replaced when a name is set.
const SEPARATOR: char = '\t';

/// The stacks the user named, by key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StackNames(BTreeMap<CacheKey, String>);

impl StackNames {
    /// Reads names back from [`Self::to_text`]'s output. Lines that don't parse are
    /// skipped, so one bad line never loses the others.
    pub fn from_text(text: &str) -> Self {
        let names = text.lines().filter_map(|line| {
            let (key, name) = line.split_once(SEPARATOR)?;
            Some((key.parse().ok()?, clean(name)?))
        });
        Self(names.collect())
    }

    /// The names as text, one `key<TAB>name` line per stack, for the app's storage.
    pub fn to_text(&self) -> String {
        let lines: Vec<String> = self
            .0
            .iter()
            .map(|(key, name)| format!("{key}{SEPARATOR}{name}"))
            .collect();
        lines.join("\n")
    }

    /// The name of the stack with `key`, if the user named it.
    pub fn get(&self, key: CacheKey) -> Option<&str> {
        self.0.get(&key).map(String::as_str)
    }

    /// Names the stack with `key` `name`. A blank name forgets the stack's name.
    pub fn set(&mut self, key: CacheKey, name: &str) {
        match clean(name) {
            Some(name) => self.0.insert(key, name),
            None => self.0.remove(&key),
        };
    }
}

/// `name` on one line and without surrounding spaces, or `None` if nothing is left.
fn clean(name: &str) -> Option<String> {
    let one_line: String = name
        .chars()
        .map(|char| if char.is_control() { ' ' } else { char })
        .collect();
    let trimmed = one_line.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> CacheKey {
        text.parse().expect("test keys are hex")
    }

    #[test]
    fn text_round_trips() {
        let mut names = StackNames::default();
        names.set(key("00000000000000ff"), "Bee on flower");
        names.set(key("0123456789abcdef"), "Moss");
        assert_eq!(StackNames::from_text(&names.to_text()), names);
    }

    #[test]
    fn set_cleans_and_blank_forgets() {
        let mut names = StackNames::default();
        names.set(key("1"), "  Bee\ton\nflower ");
        assert_eq!(names.get(key("1")), Some("Bee on flower"));
        names.set(key("1"), "   ");
        assert_eq!(names.get(key("1")), None);
    }

    #[test]
    fn from_text_skips_bad_lines() {
        let names = StackNames::from_text("zz\tBad key\nno separator\n2\tGood\n3\t  ");
        assert_eq!(names.to_text(), "0000000000000002\tGood");
    }
}
