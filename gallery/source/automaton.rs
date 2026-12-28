pub enum Tide {
    Low,
    Flood,
    High,
    Ebb,
}

impl Tide {
    pub fn advance(self) -> Self {
        match self {
            Self::Low => Self::Flood,
            Self::Flood => Self::High,
            Self::High => Self::Ebb,
            Self::Ebb => Self::Low,
        }
    }
}
