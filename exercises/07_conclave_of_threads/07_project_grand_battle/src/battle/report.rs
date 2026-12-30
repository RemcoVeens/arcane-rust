//! 🔨 Phase 2 — The Chronicler: one thread receives every event.

use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;
use std::{collections::HashMap, thread};

use super::events::{BattleEvent, Outcome};

/// The chronicle of one battle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BattleReport {
    /// Every event, formatted with `Display`, in the order it was received.
    pub lines: Vec<String>,
    /// Total damage per attacker/caster (from `Attack` and `SpellCast`).
    pub damage_dealt: HashMap<String, u32>,
    /// Names from `Defeated` events, in the order received.
    pub defeated: Vec<String>,
    /// Number of `Fizzle` events.
    pub fizzles: u32,
    /// Filled in by `run_battle` (Phase 4), not by `record`.
    pub rounds: u32,
    /// Filled in by `run_battle` (Phase 4), not by `record`.
    pub outcome: Outcome,
}

impl BattleReport {
    /// Add one event to the chronicle (see the field docs above).
    pub fn record(&mut self, event: &BattleEvent) {
        self.lines.push(event.to_string());
        match event {
            BattleEvent::Attack {
                attacker,
                target: _,
                damage,
            } => {
                *self.damage_dealt.entry(attacker.to_string()).or_insert(0) += damage;
            }
            BattleEvent::Defeated { name } => {
                self.defeated.push(name.to_string());
            }
            BattleEvent::Fizzle {
                caster: _,
                reason: _,
            } => self.fizzles += 1,
            BattleEvent::SpellCast {
                caster,
                spell: _,
                target: _,
                damage,
            } => *self.damage_dealt.entry(caster.to_string()).or_insert(0) += damage,
        }
    }

    /// Total damage dealt by `name` (0 if they dealt none).
    pub fn damage_by(&self, name: &str) -> u32 {
        *self.damage_dealt.get(name).unwrap_or(&0)
    }
}

/// Spawn the chronicler thread. It records every event it receives and,
/// once the channel closes (every `Sender` dropped), returns the report.
pub fn spawn_chronicler(events: Receiver<BattleEvent>) -> JoinHandle<BattleReport> {
    thread::spawn(move || {
        let mut report = BattleReport::default();
        for e in events {
            report.record(&e);
        }
        report
    })
}
