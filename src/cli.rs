use crate::{day::DayNumbered, part::Part};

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
pub enum DaySetting {
    #[default]
    All,
    Day(u8),
}

impl DaySetting {
    pub fn contains<D: DayNumbered + ?Sized>(&self, day: &D) -> bool {
        match self {
            DaySetting::All => true,
            DaySetting::Day(number) => *number == day.to_number(),
        }
    }
}
