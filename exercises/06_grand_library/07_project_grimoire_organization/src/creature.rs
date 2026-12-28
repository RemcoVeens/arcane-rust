/// Anything that can be fought.
pub trait Creature {
    fn name(&self) -> &str;
    fn hp(&self) -> u32;
    /// Damage this creature deals per turn.
    fn attack(&self) -> u32;
    fn take_damage(&mut self, amount: u32);
    fn is_alive(&self) -> bool {
        self.hp() > 0
    }
}

pub struct Goblin {
    pub hp: u32,
}

impl Creature for Goblin {
    fn name(&self) -> &str {
        "Goblin"
    }
    fn hp(&self) -> u32 {
        self.hp
    }
    fn attack(&self) -> u32 {
        3
    }
    fn take_damage(&mut self, amount: u32) {
        self.hp = self.hp.saturating_sub(amount);
    }
}

/// Wraiths are half in the spirit realm: they take only half damage.
pub struct Wraith {
    pub hp: u32,
}

impl Creature for Wraith {
    fn name(&self) -> &str {
        "Wraith"
    }
    fn hp(&self) -> u32 {
        self.hp
    }
    fn attack(&self) -> u32 {
        5
    }
    fn take_damage(&mut self, amount: u32) {
        self.hp = self.hp.saturating_sub(amount / 2);
    }
}

pub struct Dragon {
    pub hp: u32,
}

impl Creature for Dragon {
    fn name(&self) -> &str {
        "Dragon"
    }
    fn hp(&self) -> u32 {
        self.hp
    }
    fn attack(&self) -> u32 {
        8
    }
    fn take_damage(&mut self, amount: u32) {
        self.hp = self.hp.saturating_sub(amount);
    }
}
