/// A model of two bodies in circular orbits around the same centre.
pub mod orrery {
    use std::f64::consts::{FRAC_PI_2, TAU};

    pub struct Point {
        pub x: f64,
        pub y: f64,
    }

    pub struct Orbit {
        pub radius: f64,
        /// The time for one revolution, in days.
        pub period: f64,
        /// Angle in radians on day zero.
        pub phase: f64,
    }

    impl Orbit {
        fn rate(&self) -> f64 {
            TAU / self.period
        }

        fn angle(&self, day: f64) -> f64 {
            self.phase + day * self.rate()
        }

        pub fn position(&self, day: f64) -> Point {
            polar(self.radius, self.angle(day))
        }

        pub fn velocity(&self, day: f64) -> Point {
            polar(self.radius * self.rate(), self.angle(day) + FRAC_PI_2)
        }
    }

    fn polar(radius: f64, angle: f64) -> Point {
        Point {
            x: radius * angle.cos(),
            y: radius * angle.sin(),
        }
    }

    fn offset(a: Point, b: Point) -> Point {
        Point {
            x: a.x - b.x,
            y: a.y - b.y,
        }
    }

    fn length(p: Point) -> f64 {
        p.x.hypot(p.y)
    }

    pub fn separation(a: &Orbit, b: &Orbit, day: f64) -> f64 {
        length(offset(a.position(day), b.position(day)))
    }

    pub fn relative_speed(a: &Orbit, b: &Orbit, day: f64) -> f64 {
        length(offset(a.velocity(day), b.velocity(day)))
    }
}
