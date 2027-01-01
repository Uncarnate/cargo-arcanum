/// Clockwise angles of the hour and minute hands, in degrees from noon.
pub fn clock(elapsed: u32) -> (f64, f64) {
    let (hours, minutes) = time::split(elapsed);
    let short = dial::hands::hour(hours, minutes);
    let long = dial::hands::minute(minutes);
    (short, long)
}

mod time {
    pub fn split(elapsed: u32) -> (u32, u32) {
        (elapsed / 60 % 12, elapsed % 60)
    }
}

mod dial {
    fn angle(value: f64, divisions: f64) -> f64 {
        value * 360.0 / divisions
    }

    pub mod hands {
        use super::angle as degrees;

        pub fn hour(hours: u32, minutes: u32) -> f64 {
            let fraction = f64::from(minutes) / 60.0;
            degrees(f64::from(hours) + fraction, 12.0)
        }

        pub fn minute(minutes: u32) -> f64 {
            degrees(f64::from(minutes), 60.0)
        }
    }
}
