/// A Koch snowflake with a unit equilateral triangle at its centre.
pub mod koch {
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Point(pub f64, pub f64);

    impl Point {
        // One third of the way from this endpoint to the other.
        fn third(self, other: Self) -> Self {
            Self(
                (2.0 * self.0 + other.0) / 3.0,
                (2.0 * self.1 + other.1) / 3.0,
            )
        }

        // Rotate the middle third clockwise by 60° to get the new tip.
        fn tip(a: Self, b: Self) -> Self {
            let height = 3_f64.sqrt() / 2.0;
            Self(
                (a.0 + b.0) / 2.0 + height * (b.1 - a.1),
                (a.1 + b.1) / 2.0 - height * (b.0 - a.0),
            )
        }
    }

    /// Return a closed path. Each level replaces every edge with four edges.
    pub fn outline(depth: u8) -> Vec<Point> {
        let a = Point(0.0, 0.0);
        let b = Point(1.0, 0.0);
        let c = Point(0.5, 3_f64.sqrt() / 2.0);
        let mut path = vec![a];
        edge(&mut path, a, b, depth);
        edge(&mut path, b, c, depth);
        edge(&mut path, c, a, depth);
        path
    }

    fn edge(path: &mut Vec<Point>, a: Point, b: Point, depth: u8) {
        if depth == 0 {
            path.push(b);
            return;
        }
        let p = a.third(b);
        let q = b.third(a);
        let tip = Point::tip(p, q);
        edge(path, a, p, depth - 1);
        edge(path, p, tip, depth - 1);
        edge(path, tip, q, depth - 1);
        edge(path, q, b, depth - 1);
    }
}
