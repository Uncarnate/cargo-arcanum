/// One flash marks the lighthouse. A pair marks the buoy.
pub mod harbour {
    pub trait Beacon {
        fn lit(&self, second: u32) -> bool;

        /// Record one six-second cycle, starting at the first flash.
        fn pattern(&self) -> [bool; 6] {
            [0, 1, 2, 3, 4, 5].map(|second| self.lit(second))
        }
    }

    pub struct Lighthouse;

    impl Beacon for Lighthouse {
        fn lit(&self, second: u32) -> bool {
            second.is_multiple_of(6)
        }
    }

    pub struct Buoy;

    impl Beacon for Buoy {
        fn lit(&self, second: u32) -> bool {
            matches!(second % 6, 0 | 2)
        }
    }

    /// Read both lights at the same instant, lighthouse first.
    pub fn lights(tower: &Lighthouse, buoy: &Buoy, second: u32) -> (bool, bool) {
        (tower.lit(second), buoy.lit(second))
    }
}
