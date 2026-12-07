use std::env;

use crate::part::{DayScope, Part, PartScope};

#[derive(Default)]
pub enum PartSetting {
    Part(Part),
    #[default]
    Both,
}

impl PartSetting {
    pub fn contains<S: PartScope + ?Sized>(&self, scope: &S) -> bool {
        match self {
            PartSetting::Part(part) => *part == scope.part(),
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
    pub fn contains<S: DayScope + ?Sized>(&self, scope: &S) -> bool {
        match self {
            DaySetting::All => true,
            DaySetting::Day(number) => *number == scope.day(),
        }
    }
}

pub struct Settings {
    days: DaySetting,
    parts: PartSetting,
}

impl Settings {
    pub fn contains<S: DayScope + PartScope + ?Sized>(&self, scope: &S) -> bool {
        self.days.contains(scope) && self.parts.contains(scope)
    }
}

pub fn parse_env() -> Result<Settings, String> {
    let args: Vec<String> = env::args().collect();
    let day_select = {
        let day_select = args
            .get(1)
            .map(|d| d.parse().map(DaySetting::Day))
            .unwrap_or(Ok(DaySetting::All));

        match day_select {
            Ok(d) => d,
            Err(e) => {
                return Err(format!("invalid day: {}", e));
            }
        }
    };

    let part_setting = match day_select {
        DaySetting::All => Ok(PartSetting::Both),
        _ => args
            .get(2)
            .map(|p| PartSetting::try_from(p.as_str()))
            .unwrap_or(Ok(PartSetting::Both)),
    }?;

    Ok(Settings {
        days: day_select,
        parts: part_setting,
    })
}
