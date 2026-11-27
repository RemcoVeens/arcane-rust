// ⚔️ Quest 4.1 — Strings: The Weave of Incantations
// 📖 Read: book/src/04_forge_of_resilience/01_strings.md
//
// Replace each `todo!()` with real code. Remember: a `char` is not a byte!

/// Greet a mage by name: `greet("Tiberius")` → `"Hail, Tiberius!"`
pub fn greet(name: &str) -> String {
    format!("Hail, {name}!")
}

/// Write a word onto a scroll. Words are separated by a single space,
/// but an empty scroll gets no leading space.
///
/// ""             + "ignis" → "ignis"
/// "ignis"        + "magna" → "ignis magna"
pub fn inscribe(scroll: &mut String, word: &str) {
    if scroll != "" {
        scroll.push_str(" ");
    }
    scroll.push_str(word);
}

/// How many *runes* (characters) does the word have?  `"ᚠᚢᚦ"` → 3
pub fn rune_count(word: &str) -> usize {
    word.chars().count()
}

/// How many *bytes* does the word weigh in memory?  `"ᚠᚢᚦ"` → 9
pub fn byte_weight(word: &str) -> usize {
    word.len()
}

/// The first rune of a word, or `None` for an empty word.
pub fn first_rune(word: &str) -> Option<char> {
    word.chars().rev().last()
}

/// Counter-spells are spoken backwards: `"ignis"` → `"singi"`.
/// Must work for any Unicode text, e.g. `"ᚠᚢᚦ"` → `"ᚦᚢᚠ"`.
pub fn reverse_incantation(spell: &str) -> String {
    let refs = spell.chars().rev();
    let mut s = String::new();
    for r in refs {
        s.push(r);
    }
    s
}

/// Keep only the first `n` runes (characters!) of a spell name.
/// If the name is shorter, return it whole. Must never panic.
///
/// `truncate_runes("Fireball", 4)` → `"Fire"`, `truncate_runes("Ætherblast", 3)` → `"Æth"`
pub fn truncate_runes(spell: &str, n: usize) -> String {
    let lenth = spell.chars().count();
    if lenth < n {
        return spell.to_string();
    }
    let mut res = String::new();
    for c in spell.chars().take(n) {
        res.push(c)
    }
    return res;
}

/// Battle cry: trim surrounding whitespace and SHOUT it.
/// `"  for the academy! \n"` → `"FOR THE ACADEMY!"`
pub fn battle_cry(words: &str) -> String {
    words.trim().to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_a_mage() {
        assert_eq!(greet("Tiberius"), "Hail, Tiberius!");
    }

    #[test]
    fn inscribing_words_on_a_scroll() {
        let mut scroll = String::new();
        inscribe(&mut scroll, "ignis");
        assert_eq!(scroll, "ignis", "no leading space on an empty scroll");
        inscribe(&mut scroll, "magna");
        assert_eq!(scroll, "ignis magna");
    }

    #[test]
    fn runes_are_not_bytes() {
        assert_eq!(rune_count("ᚠᚢᚦ"), 3);
        assert_eq!(
            byte_weight("ᚠᚢᚦ"),
            9,
            "each of these runes takes 3 bytes in UTF-8"
        );
        assert_eq!(rune_count("café"), 4);
        assert_eq!(byte_weight("café"), 5);
    }

    #[test]
    fn the_first_rune() {
        assert_eq!(first_rune("ᚱune"), Some('ᚱ'));
        assert_eq!(first_rune(""), None);
    }

    #[test]
    fn speaking_backwards() {
        assert_eq!(reverse_incantation("ignis"), "singi");
        assert_eq!(reverse_incantation("ᚠᚢᚦ"), "ᚦᚢᚠ");
    }

    #[test]
    fn truncating_by_runes_not_bytes() {
        assert_eq!(truncate_runes("Fireball", 4), "Fire");
        assert_eq!(
            truncate_runes("Ætherblast", 3),
            "Æth",
            "💥 slicing bytes would split 'Æ'"
        );
        assert_eq!(truncate_runes("Heal", 10), "Heal");
    }

    #[test]
    fn shouting_battle_cries() {
        assert_eq!(battle_cry("  for the academy! \n"), "FOR THE ACADEMY!");
    }
}
