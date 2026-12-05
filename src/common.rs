pub trait DaySolution {
    fn to_number(&self) -> u8;
    #[allow(unused)]
    fn run_first(&self, input: &str) -> Option<i64> {
        None
    }
    #[allow(unused)]
    fn run_second(&self, input: &str) -> Option<i64> {
        None
    }
}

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

#[derive(Default)]
pub enum PartSetting {
    Part(Part),
    #[default]
    Both,
}

impl PartSetting {
    pub fn runs_part(&self, part: &Part) -> bool {
        self.runs_part_number(part.to_num())
    }
    pub fn runs_part_number(&self, part_number: u8) -> bool {
        match self {
            PartSetting::Part(part) => part_number == part.to_num(),
            PartSetting::Both => true,
        }
    }
}

impl<'a> TryFrom<&'a str> for PartSetting {
    type Error = String;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "1" => Ok(PartSetting::Part(Part::First)),
            "2" => Ok(PartSetting::Part(Part::Second)),
            _ => Err(format!("invalid part value \"{}\"", value)),
        }
    }
}

#[derive(Default)]
pub enum DaySelect {
    #[default]
    All,
    Day(u8),
}

impl DaySelect {
    pub fn contains(&self, day: &dyn DaySolution) -> bool {
        match self {
            DaySelect::All => true,
            DaySelect::Day(number) => *number == day.to_number(),
        }
    }
}
