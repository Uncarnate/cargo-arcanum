//! The subjects in the gallery are real, small Rust programs.
#[path = "../gallery/automaton/automaton.rs"]
mod automaton;
#[path = "../gallery/clock/clock.rs"]
mod clock;
#[path = "../gallery/euclid/euclid.rs"]
mod euclid;
#[path = "../gallery/orbits/orbits.rs"]
mod orbits;
#[path = "../gallery/parser/parser.rs"]
mod parser;
#[path = "../gallery/quicksort/quicksort.rs"]
mod quicksort;
#[path = "../gallery/recursive/recursive.rs"]
mod recursive;

#[test]
fn clock_hands_move_between_hours_and_wrap_at_noon() {
    assert_eq!(clock::clock(3 * 60 + 30), (105., 180.));
    assert_eq!(clock::clock(12 * 60), (0., 0.));
}

#[test]
fn opposite_points_on_a_circular_orbit() {
    use orbits::orrery::{Orbit, relative_speed, separation};
    use std::f64::consts::PI;
    let first = Orbit {
        radius: 2.,
        period: 4.,
        phase: 0.,
    };
    let second = Orbit { phase: PI, ..first };
    assert!((separation(&first, &second, 1.) - 4.).abs() < 1e-12);
    assert!((relative_speed(&first, &second, 1.) - 2. * PI).abs() < 1e-12);
}

#[test]
fn both_euclids_agree() {
    for (a, b, divisor) in [
        (0, 0, 0),
        (42, 0, 42),
        (0, 10, 10),
        (462, 1071, 21),
        (19, 13, 1),
    ] {
        assert_eq!(euclid::gcd(a, b), divisor);
        assert_eq!(recursive::gcd(a, b), divisor);
    }
}

#[test]
fn quicksort_keeps_duplicates() {
    for mut values in [vec![], vec![5], vec![1, 1, 1], vec![3, 5, 1, 3, -1, 2, 8]] {
        let mut expected = values.clone();
        expected.sort();
        quicksort::quicksort(&mut values);
        assert_eq!(values, expected);
    }
}

#[test]
fn the_tide_returns_to_low() {
    use automaton::Tide;
    assert!(matches!(
        Tide::Low.advance().advance().advance().advance(),
        Tide::Low
    ));
}

#[test]
fn parse_mocha() {
    assert_eq!(parser::hex_colour("#cba6f7"), Some([203, 166, 247]));
    for invalid in ["1e1e2e", "#123", "#ff00++", "#ééé", "#abcdef0", "#+f1200"] {
        assert_eq!(parser::hex_colour(invalid), None);
    }
}
