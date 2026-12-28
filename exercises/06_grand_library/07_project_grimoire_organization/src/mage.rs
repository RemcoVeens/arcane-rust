use crate::creature::Creature;
use crate::error::CastError;
use crate::spells::{MAX_MANA, Spell, spellbook};

#[derive(Debug, Clone)]
pub struct Mage {
    pub name: String,
    pub level: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub mana: u32,
    pub spells: Vec<Spell>,
}

impl Mage {
    /// A fresh mage: 100/100 HP, full mana, the standard spellbook.
    pub fn new(name: &str, level: u32) -> Self {
        Mage {
            name: name.to_string(),
            level,
            hp: 100,
            max_hp: 100,
            mana: MAX_MANA,
            spells: spellbook(),
        }
    }

    /// Look up a known spell, ignoring case.
    pub fn find_spell(&self, name: &str) -> Result<&Spell, CastError> {
        self.spells
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name.trim()))
            .ok_or_else(|| CastError::UnknownSpell(name.trim().to_string()))
    }

    /// Check level and mana, then spend the mana. Returns the spell cast.
    pub fn spend_for(&mut self, name: &str) -> Result<Spell, CastError> {
        let spell = self.find_spell(name)?.clone();
        if spell.level > self.level {
            return Err(CastError::LevelTooLow {
                required: spell.level,
                current: self.level,
            });
        }
        if spell.cost > self.mana {
            return Err(CastError::NotEnoughMana {
                needed: spell.cost,
                available: self.mana,
            });
        }
        self.mana -= spell.cost;
        Ok(spell)
    }

    /// Cast a spell at a creature. Returns the power unleashed.
    pub fn cast(&mut self, name: &str, target: &mut dyn Creature) -> Result<u32, CastError> {
        let spell = self.spend_for(name)?;
        target.take_damage(spell.power);
        Ok(spell.power)
    }

    /// Like `cast`, but the spell's power goes through `modifier` first.
    /// The modified power is dealt to the target and returned.
    /// All `CastError`s of `cast` still apply.
    pub fn cast_with(
        &mut self,
        name: &str,
        target: &mut dyn Creature,
        modifier: impl Fn(u32) -> u32,
    ) -> Result<u32, CastError> {
        let spell = self.spend_for(name)?;
        let power = modifier(spell.power);
        target.take_damage(power);
        Ok(power)
    }
}
