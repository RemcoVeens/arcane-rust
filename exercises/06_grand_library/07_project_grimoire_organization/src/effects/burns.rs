pub use crate::creature::Creature;
/// Damage over time.
#[derive(Debug, Clone, PartialEq)]
pub struct Burn {
    pub source: String,
    pub damage_per_turn: u32,
    pub turns_left: u32,
}

/// One turn passes for the burns on `target`: every burn deals its damage
/// to the target and loses a turn; burns with no turns left are removed.
/// Returns the total damage dealt this turn (as passed to `take_damage`).
pub fn tick_burns(burns: &mut Vec<Burn>, target: &mut dyn Creature) -> u32 {
    let dealt = burns
        .iter_mut()
        .map(|burn| {
            target.take_damage(burn.damage_per_turn);
            burn.turns_left = burn.turns_left.saturating_sub(1);
            burn.damage_per_turn
        })
        .sum();
    burns.retain(|burn| burn.turns_left > 0);
    dealt
}
