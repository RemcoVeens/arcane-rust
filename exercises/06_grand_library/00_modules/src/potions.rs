pub const POTION_STRENGTH: u32 = 50;
pub fn mana_potion(mana: u32) -> u32 {
    (mana + POTION_STRENGTH).min(crate::spells::MAX_MANA)
}
pub mod brewing {
    pub fn brew(herb: &str, essence: &str) -> String {
        format!("{herb}-{essence} Elixir")
    }
}
