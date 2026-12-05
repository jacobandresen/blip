//! The engine's side of a match; the lockstep's own tests are blip-net's.

use super::*;

#[test]
fn seats_map_their_keys() {
    let held = |seat: usize, k: KeyCode| -> u16 {
        let keys: &[(KeyCode, KeyCode)] = if seat == 0 { &HOST_KEYS } else { &GUEST_KEYS };
        keys.iter().filter(|(f, _)| *f == k).fold(0, |m, (_, t)| m | bit(*t))
    };
    // Both players press "up" on their own WASD: the host moves player one, the guest player two.
    assert_eq!(held(0, KeyCode::W), bit(KeyCode::W));
    assert_eq!(held(1, KeyCode::W), bit(KeyCode::Up));
    assert_eq!(held(1, KeyCode::F), bit(KeyCode::J));
    // The host can never press player two's keys, nor the guest player one's.
    let p2 = [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right, KeyCode::J, KeyCode::K];
    for k in KEYS {
        for t in p2 { assert_eq!(held(0, k) & bit(t), 0, "host {k:?} reaches {t:?}"); }
        assert_eq!(held(1, k) & !p2.iter().fold(0, |m, &t| m | bit(t)), 0, "guest {k:?} reaches player one");
    }
}

