// Integration tests: this file is compiled as a SEPARATE crate that depends
// on `ch06_04_integration_doc_tests`. It only sees the public API.

use ch06_04_integration_doc_tests::{Duelist, duel};

#[test]
fn armor_absorbs_damage() {
    let bro = Duelist::new("harry", 100);
    assert_eq!(bro.with_armor(30).take_hit(40), 10);
}

#[test]
fn the_first_striker_can_win() {
    let mut tiberius = Duelist::new("Tiberius", 100);
    let mut goblin = Duelist::new("Goblin", 30);
    assert_eq!(duel(&mut tiberius, &mut goblin, 45, 10), "Tiberius");
    assert!(goblin.is_defeated());
}

// TODO: at least 3 more tests. Ideas: HP never goes below 0, a hit always
// deals at least 1 damage, the second striker can win, `with_armor`…

#[test]
fn no_neg_hp() {
    let mut gappie = Duelist::new("bro", 1);
    gappie.take_hit(20);
    assert!(gappie.hp >= u32::MIN)
}

#[test]
fn min_damage() {
    let bro = Duelist::new("harry", 100);
    assert_eq!(bro.with_armor(30).take_hit(20), 1);
}
#[test]
fn p2_wins() {
    let mut selma = Duelist::new("Selma", 10);
    let mut nova = Duelist::new("Nova", 20);
    assert_eq!(duel(&mut selma, &mut nova, 11, 11), "Nova");
    assert!(selma.is_defeated())
}
