// 🏗️ Project 6 — Grimoire Organization
// 📖 Read: book/src/06_grand_library/07_project_grimoire_organization.md
//
// The whole game from Chapter 5 lives in this ONE file. It works, it is
// tested... and it is a pile of scrolls on the floor.
//
// Your job: reorganise it into modules — WITHOUT changing what the code does.
// The tests in `tests/` and `src/main.rs` already use the new module paths
// (`grimoire::spells::Spell`, `grimoire::effects::buffs::empower`, ...).
// When they compile, you're nearly done.
//
// Move each `// ══ section ══` below into its own file, then make this file
// the thin front door of the library: crate docs (`//!`), `pub mod` lines,
// `pub use` re-exports and a `prelude`.

pub mod creature;
pub mod effects;
pub mod error;
pub mod mage;
pub mod spells;
pub mod stats;

pub use crate::creature::Creature;
pub use crate::error::CastError;
pub use crate::mage::Mage;
pub use crate::spells::{Spell, spellbook};
pub mod prelude {
    pub use crate::creature::{Creature, Dragon, Goblin, Wraith};
    pub use crate::effects::{
        Buff, Burn, Potion, Satchel, arcane_focus, burns, chain_power, empower, healing_draught,
        mana_elixir, tick_buffs, tick_burns,
    };
    pub use crate::error::CastError;
    pub use crate::mage::Mage;
    pub use crate::spells::{MAX_MANA, Spell, spellbook};
}
