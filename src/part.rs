pub enum Part {
    First,
    Second,
}

pub const PARTS: [Part; 2] = [Part::First, Part::Second];

impl Part {
    pub fn to_num(&self) -> u8 {
        match self {
            Part::First => 1,
            Part::Second => 2,
        }
    }
}
