//! 🔨 Phase 3 + 4 — The Clash: every combatant acts on its own thread.

use std::ops::Index;
use std::sync::mpsc::{Sender, channel};
use std::thread;

use super::events::BattleEvent;
use super::field::Battlefield;
use super::report::BattleReport;
use crate::creature::Creature;
use crate::mage::Mage;
use crate::{BattleError, Outcome, find_spell, spawn_chronicler};

/// One creature's turn: it attacks the mage for `attacker.attack`.
///
/// Send `BattleEvent::Attack { attacker, target: mage_name, damage }`.
/// If that blow felled the mage (`strike_mage` returned `true`), also send
/// `BattleEvent::Defeated { name: mage_name }`.
pub fn creature_turn(
    field: &Battlefield,
    attacker: &Creature,
    mage_name: &str,
    tx: &Sender<BattleEvent>,
) {
    let mut events = vec![];
    events.push(BattleEvent::Attack {
        attacker: attacker.name.clone(),
        target: mage_name.to_string(),
        damage: attacker.attack,
    });

    if field.strike_mage(attacker.attack) {
        events.push(BattleEvent::Defeated {
            name: mage_name.to_string(),
        })
    }

    for e in events {
        tx.send(e).unwrap()
    }
}

/// The mage's turn: cast `spell_name` at the FIRST creature that is still
/// alive (lowest index).
///
/// 1. No living creature → send a `Fizzle` whose reason is `BattleError::NoTargets`'s message.
/// 2. `find_spell`, then `field.cast(&spell)`; any error → send a `Fizzle`
///    with `reason: err.to_string()`.
/// 3. Success: damage = `target.damage_from(&spell)`; strike the creature and
///    send `SpellCast { caster, spell, target, damage }` (use the spell's
///    proper name from the grimoire), plus `Defeated` if the blow felled it.
pub fn mage_turn(field: &Battlefield, spell_name: &str, tx: &Sender<BattleEvent>) {
    let mut events = vec![];
    let snap = field.snapshot();
    let mut cf = snap.clone();
    let mage_name = snap.mage.name;
    let mut c_ind = 0;
    for i in &snap.creatures {
        if !i.is_alive() {
            c_ind += 1
        } else {
            break;
        }
    }
    cf.creatures.retain(|c| c.is_alive());
    if cf.creatures.len() == 0 {
        events.push(BattleEvent::Fizzle {
            caster: mage_name.clone(),
            reason: BattleError::NoTargets.to_string(),
        });
    } else {
        match find_spell(spell_name) {
            Ok(s) => {
                match field.cast(&s) {
                    Ok(_) => {
                        let targer = snap.creatures.index(c_ind);
                        let damage = targer.damage_from(&s);
                        events.push(BattleEvent::SpellCast {
                            caster: mage_name,
                            spell: s.name.clone(),
                            target: targer.name.clone(),
                            damage: damage,
                        });
                        if field.strike_creature(c_ind, damage) {
                            events.push(BattleEvent::Defeated {
                                name: targer.name.clone(),
                            });
                        }
                    }
                    Err(e) => {
                        events.push(BattleEvent::Fizzle {
                            caster: mage_name,
                            reason: e.to_string(),
                        });
                    }
                };
            }
            Err(e) => events.push(BattleEvent::Fizzle {
                caster: mage_name,
                reason: e.to_string(),
            }),
        };
    };

    for e in events {
        tx.send(e).unwrap()
    }
}

/// One round of simultaneous combat.
///
/// Take a snapshot at the START of the round. Everyone alive in that snapshot
/// acts this round — even if they fall mid-round (blows are simultaneous):
/// - the mage, if alive, runs `mage_turn` on its own thread;
/// - every living creature runs `creature_turn` on its own thread.
///
/// Wait for every thread before returning, so all of this round's events
/// have been sent when `play_round` returns.
pub fn play_round(field: &Battlefield, spell_name: &str, tx: &Sender<BattleEvent>) {
    let start = field.snapshot();
    // let mut commands = vec![];
    thread::scope(|s| {
        if start.mage.is_alive() {
            let tx = tx.clone();
            s.spawn(move || {
                mage_turn(field, spell_name, &tx);
            });
        }

        for c in start.creatures.iter().filter(|c| c.hp > 0) {
            let tx = tx.clone();
            let m_name = &start.mage.name;
            s.spawn(move || {
                creature_turn(field, c, m_name, &tx);
            });
        }
    });
}

/// 🔨 Phase 4 — The full battle.
///
/// 1. Build a `Battlefield`, a channel, and spawn the chronicler.
/// 2. Play one round per spell in `plan`, stopping early as soon as the
///    battlefield has an outcome.
/// 3. Close the channel, join the chronicler, then fill in `rounds`
///    (rounds actually played) and `outcome` (`Retreat` if nobody fell).
pub fn run_battle(mage: Mage, creatures: Vec<Creature>, plan: &[&str]) -> BattleReport {
    let bf = Battlefield::new(mage, creatures);
    let (tx, rx) = channel();
    let c = spawn_chronicler(rx);
    let mut endearly = false;
    let mut round = 0;
    for spell in plan {
        round += 1;
        play_round(&bf, *spell, &tx);
        match bf.outcome() {
            Some(_) => {
                endearly = true;
                break;
            }
            _ => continue,
        }
    }
    drop(tx);
    let mut ac = c.join().unwrap();
    ac.rounds = round;
    ac.outcome = if !endearly {
        Outcome::Retreat
    } else {
        bf.outcome().unwrap()
    };
    ac
}
