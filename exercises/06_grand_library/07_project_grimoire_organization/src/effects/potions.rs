pub use crate::mage::Mage;
pub use crate::spells::MAX_MANA;
/// A potion holds its effect as a boxed closure. Drinking a potion uses
/// it up, so the effect is an `FnOnce`.
pub struct Potion {
    pub name: String,
    effect: Box<dyn FnOnce(&mut Mage)>,
}

impl Potion {
    /// Brew a potion with any effect.
    pub fn new(name: &str, effect: impl FnOnce(&mut Mage) + 'static) -> Self {
        Potion {
            name: name.to_string(),
            effect: Box::new(effect),
        }
    }

    /// Drink the potion: apply its effect to `mage`. The potion is gone after.
    pub fn drink(self, mage: &mut Mage) {
        (self.effect)(mage)
    }
}

/// "Healing Draught": restores `amount` HP, never above `max_hp`.
pub fn healing_draught(amount: u32) -> Potion {
    Potion::new("Healing Draught", move |mage: &mut Mage| {
        mage.hp = (mage.hp + amount).min(mage.max_hp);
    })
}

/// "Mana Elixir": restores `amount` mana, never above `MAX_MANA`.
pub fn mana_elixir(amount: u32) -> Potion {
    Potion::new("Mana Elixir", move |mage: &mut Mage| {
        mage.mana = (mage.mana + amount).min(MAX_MANA);
    })
}

/// A satchel of potions.
#[derive(Default)]
pub struct Satchel {
    pub potions: Vec<Potion>,
}

impl Satchel {
    pub fn new() -> Self {
        Satchel {
            potions: Vec::new(),
        }
    }

    pub fn add(&mut self, potion: Potion) {
        self.potions.push(potion);
    }

    /// The names of all potions, in order.
    pub fn names(&self) -> Vec<&str> {
        self.potions.iter().map(|p| p.name.as_str()).collect()
    }

    /// Drink the first potion called `name` (ignoring case): remove it from
    /// the satchel and apply it. Returns `false` if there is no such potion.
    /// Hint: `position` + `Vec::remove`.
    pub fn drink(&mut self, name: &str, mage: &mut Mage) -> bool {
        let wanted = name.trim();
        match self
            .potions
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(wanted))
        {
            Some(index) => {
                self.potions.remove(index).drink(mage);
                true
            }
            None => false,
        }
    }
}
