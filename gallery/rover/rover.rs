pub mod terrain {
    pub type Cell = (i32, i32);

    /// Each dot is open ground. Rocks and the edge of the map stop the rover.
    pub struct Map<'a>(pub &'a [&'a str]);

    impl Map<'_> {
        pub fn clear(&self, cell: Cell) -> bool {
            self.tile(cell) == Some(b'.')
        }

        fn tile(&self, (x, y): Cell) -> Option<u8> {
            let row = self.0.get(usize::try_from(y).ok()?)?;
            row.as_bytes().get(usize::try_from(x).ok()?).copied()
        }
    }
}

pub mod mission {
    use super::terrain::{Cell, Map};

    pub enum Command {
        Left,
        Right,
        Forward,
    }

    pub struct Rover {
        pub position: Cell,
        heading: Cell,
    }

    impl Rover {
        pub fn facing_north(position: Cell) -> Self {
            Self {
                position,
                heading: (0, -1),
            }
        }

        /// Stop before the first obstacle and report its coordinates.
        pub fn drive(&mut self, map: &Map, orders: &[Command]) -> Result<(), Cell> {
            for order in orders {
                match order {
                    Command::Left => self.turn_left(),
                    Command::Right => self.turn_right(),
                    Command::Forward => self.advance(map)?,
                }
            }
            Ok(())
        }

        fn advance(&mut self, map: &Map) -> Result<(), Cell> {
            let next = self.ahead();
            if !map.clear(next) {
                return Err(next);
            }
            self.position = next;
            Ok(())
        }

        fn ahead(&self) -> Cell {
            let (x, y) = self.position;
            let (dx, dy) = self.heading;
            (x.saturating_add(dx), y.saturating_add(dy))
        }

        fn turn_left(&mut self) {
            let (dx, dy) = self.heading;
            self.heading = (dy, -dx);
        }

        fn turn_right(&mut self) {
            let (dx, dy) = self.heading;
            self.heading = (-dy, dx);
        }
    }
}
