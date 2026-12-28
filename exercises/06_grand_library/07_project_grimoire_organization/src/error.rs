use std::fmt;
// ══ error ═════════════════════════════════════════════════════════════

#[derive(Debug, Clone, PartialEq)]
pub enum CastError {
    UnknownSpell(String),
    NotEnoughMana { needed: u32, available: u32 },
    LevelTooLow { required: u32, current: u32 },
}

impl fmt::Display for CastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CastError::UnknownSpell(name) => write!(f, "Unknown spell: {name}"),
            CastError::NotEnoughMana { needed, available } => {
                write!(f, "Not enough mana: need {needed}, have {available}")
            }
            CastError::LevelTooLow { required, current } => {
                write!(f, "Requires level {required} (you are level {current})")
            }
        }
    }
}

impl std::error::Error for CastError {}
