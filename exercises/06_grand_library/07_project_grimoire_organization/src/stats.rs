use crate::creature::Creature;
use std::collections::HashMap;
// ══ stats ═════════════════════════════════════════════════════════════

#[derive(Debug, Clone, PartialEq)]
pub struct CastRecord {
    pub turn: u32,
    pub spell: String,
    pub damage: u32,
}

/// Total damage in the log.
pub fn total_damage(log: &[CastRecord]) -> u32 {
    log.iter().map(|r| r.damage).sum()
}

/// The spell cast most often. On a tie, the alphabetically first name.
/// `None` for an empty log. The result borrows from the log.
pub fn favourite_spell(log: &[CastRecord]) -> Option<&str> {
    spell_counts(log)
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(name, _)| name)
}

/// The names of the creatures that are still alive, in order.
pub fn living(creatures: &[Box<dyn Creature>]) -> Vec<&str> {
    creatures
        .iter()
        .filter(|c| c.is_alive())
        .map(|c| c.name())
        .collect()
}

/// The index of the living creature with the lowest HP (on a tie: the
/// first one), or `None` if all are defeated.
pub fn weakest_living(creatures: &[Box<dyn Creature>]) -> Option<usize> {
    creatures
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_alive())
        .min_by_key(|(_, c)| c.hp())
        .map(|(index, _)| index)
}

/// One line per cast: "Turn 1: Fireball for 45", joined with '\n'.
pub fn battle_report(log: &[CastRecord]) -> String {
    log.iter()
        .map(|r| format!("Turn {}: {} for {}", r.turn, r.spell, r.damage))
        .collect::<Vec<_>>()
        .join("\n")
}

/// How many casts of each spell, e.g. {"Fireball": 2, "Heal": 1}.
pub fn spell_counts(log: &[CastRecord]) -> HashMap<&str, usize> {
    log.iter().fold(HashMap::new(), |mut counts, r| {
        *counts.entry(r.spell.as_str()).or_insert(0) += 1;
        counts
    })
}
