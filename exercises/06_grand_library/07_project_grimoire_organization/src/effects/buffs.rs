/// A timed buff that modifies spell power.
pub struct Buff {
    pub name: String,
    pub turns_left: u32,
    modifier: Box<dyn Fn(u32) -> u32>,
}

impl Buff {
    pub fn new(name: &str, turns: u32, modifier: impl Fn(u32) -> u32 + 'static) -> Self {
        Buff {
            name: name.to_string(),
            turns_left: turns,
            modifier: Box::new(modifier),
        }
    }

    /// Run `power` through this buff's modifier.
    pub fn apply(&self, power: u32) -> u32 {
        (self.modifier)(power)
    }
}

/// "Empower": multiplies power by (100 + percent) / 100 (integer math:
/// multiply first, then divide). `empower(50, _)` turns 45 into 67.
pub fn empower(percent: u32, turns: u32) -> Buff {
    Buff::new("Empower", turns, move |power| power * (100 + percent) / 100)
}

/// "Arcane Focus": adds a flat `bonus` to the power.
pub fn arcane_focus(bonus: u32, turns: u32) -> Buff {
    Buff::new("Arcane Focus", turns, move |power| power + bonus)
}

/// Feed `power` through every buff, in order — the output of one is the
/// input of the next. (Hint: `fold`.)
pub fn chain_power(buffs: &[Buff], power: u32) -> u32 {
    buffs.iter().fold(power, |power, buff| buff.apply(power))
}

/// One turn passes for the buffs: every buff loses a turn, and buffs with
/// no turns left are removed. (Hint: `iter_mut` + `retain`.)
pub fn tick_buffs(buffs: &mut Vec<Buff>) {
    for buff in buffs.iter_mut() {
        buff.turns_left = buff.turns_left.saturating_sub(1);
    }
    buffs.retain(|buff| buff.turns_left > 0);
}
