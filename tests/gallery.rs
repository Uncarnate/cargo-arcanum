//! The subjects in the gallery are real, small Rust programs.
#[path = "../gallery/beacons/beacons.rs"]
mod beacons;
#[path = "../gallery/clock/clock.rs"]
mod clock;
#[path = "../gallery/orbits/orbits.rs"]
mod orbits;
#[path = "../gallery/rover/rover.rs"]
mod rover;
#[path = "../gallery/snowflake/snowflake.rs"]
mod snowflake;

#[test]
fn the_same_beacon_pattern_samples_both_implementations() {
    use beacons::harbour::{Beacon, Buoy, Lighthouse, lights};

    assert_eq!(
        Lighthouse.pattern(),
        [true, false, false, false, false, false]
    );
    assert_eq!(Buoy.pattern(), [true, false, true, false, false, false]);
    assert_eq!(lights(&Lighthouse, &Buoy, 2), (false, true));
    assert_eq!(lights(&Lighthouse, &Buoy, 6), (true, true));
}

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
fn rover_stops_before_rocks_and_the_edge_of_the_map() {
    use rover::{
        mission::{Command::*, Rover},
        terrain::Map,
    };
    let map = Map(&["..#", "..."]);
    let mut rover = Rover::facing_north((0, 1));
    assert_eq!(
        rover.drive(&map, &[Forward, Right, Forward, Forward, Left]),
        Err((2, 0))
    );
    assert_eq!(rover.position, (1, 0));
    assert_eq!(rover.drive(&map, &[Left, Forward]), Err((1, -1)));
    assert_eq!(rover.position, (1, 0));
}

#[test]
fn snowflake_is_closed_with_four_equal_segments_per_edge() {
    use snowflake::koch::{Point, outline};
    for depth in 0..=4 {
        let path = outline(depth);
        assert_eq!(path.len(), 3 * 4_usize.pow(depth.into()) + 1);
        assert_eq!(path.first(), path.last());
        let length = 3_f64.powi(-i32::from(depth));
        for &[Point(x, y), Point(u, v)] in path.array_windows() {
            assert!(((u - x).hypot(v - y) - length).abs() < 1e-12);
        }
    }
    assert!(outline(1)[2].1 < 0.0, "the tip should point outwards");
}
