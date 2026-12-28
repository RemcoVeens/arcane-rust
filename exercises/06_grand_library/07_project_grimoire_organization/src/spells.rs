pub const MAX_MANA: u32 = 100;

#[derive(Debug, Clone, PartialEq)]
pub struct Spell {
    pub name: String,
    pub cost: u32,
    pub power: u32,
    pub level: u32,
}

impl Spell {
    pub fn new(name: &str, cost: u32, power: u32, level: u32) -> Self {
        Spell {
            name: name.to_string(),
            cost,
            power,
            level,
        }
    }
}

/// The Academy's standard spellbook.
pub fn spellbook() -> Vec<Spell> {
    vec![
        Spell::new("Fireball", 30, 45, 1),
        Spell::new("Frostbolt", 25, 35, 2),
        Spell::new("Arcane Blast", 40, 60, 5),
        Spell::new("Heal", 20, 0, 1),
        Spell::new("Meteor", 90, 150, 10),
    ]
}
