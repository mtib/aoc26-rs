use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    First,
    Second,
}

impl Part {
    pub fn as_num(&self) -> u8 {
        match self {
            Part::First => 1,
            Part::Second => 2,
        }
    }
}

impl TryFrom<u8> for Part {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Part::First),
            2 => Ok(Part::Second),
            _ => Err("not a valid part number"),
        }
    }
}

pub trait PartScope {
    fn part(&self) -> Part;
}

pub trait DayScope {
    fn day(&self) -> u8;
}

type Implementation<T> = dyn Fn(&str) -> Option<T>;

pub struct TypedPartImplementation<T> {
    day: u8,
    part: Part,
    func: Box<Implementation<T>>,
}

impl<T: Display + 'static> TypedPartImplementation<T> {
    pub fn new(day: u8, part: Part, func: impl Fn(&str) -> Option<T> + 'static) -> Self {
        Self {
            day,
            part,
            func: Box::new(func),
        }
    }

    pub fn boxed(self) -> Box<dyn PartImplementation> {
        Box::new(self)
    }

    fn run(&self, input: &str) -> Option<T> {
        (self.func)(input)
    }

    fn run_to_string(&self, input: &str) -> Option<String> {
        self.run(input).map(|out| format!("{}", out))
    }
}

impl<T> DayScope for TypedPartImplementation<T> {
    fn day(&self) -> u8 {
        self.day
    }
}

impl<T> PartScope for TypedPartImplementation<T> {
    fn part(&self) -> Part {
        self.part
    }
}

pub struct StringPartImplementation {
    day: u8,
    part: Part,
    func: Box<Implementation<String>>,
}

impl StringPartImplementation {
    #[allow(dead_code)]
    pub fn new_from_option<T: Display + 'static>(
        day: u8,
        part: Part,
        func: impl Fn(&str) -> Option<T> + 'static,
    ) -> Self {
        Self {
            day,
            part,
            func: Box::new(move |input: &str| (func)(input).map(|out| format!("{}", out))),
        }
    }

    #[allow(dead_code)]
    pub fn new_from_value<T: Display + 'static>(
        day: u8,
        part: Part,
        func: impl Fn(&str) -> T + 'static,
    ) -> Self {
        Self {
            day,
            part,
            func: Box::new(move |input: &str| Some(format!("{}", (func)(input)))),
        }
    }

    pub fn run(&self, input: &str) -> Option<String> {
        (self.func)(input)
    }
}

impl DayScope for StringPartImplementation {
    fn day(&self) -> u8 {
        self.day
    }
}

impl PartScope for StringPartImplementation {
    fn part(&self) -> Part {
        self.part
    }
}

pub trait PartImplementation: DayScope + PartScope {
    fn run(&self, input: &str) -> Option<String>;
}

impl<D: Display + 'static> PartImplementation for TypedPartImplementation<D> {
    fn run(&self, input: &str) -> Option<String> {
        TypedPartImplementation::run_to_string(self, input)
    }
}

impl PartImplementation for StringPartImplementation {
    fn run(&self, input: &str) -> Option<String> {
        StringPartImplementation::run(self, input)
    }
}

#[cfg(test)]
mod test {
    use crate::part::{Part::First, PartImplementation, TypedPartImplementation};

    fn example_implementation(input: &str) -> Option<i64> {
        input.parse().map(|num: i64| num * 2).ok()
    }

    #[test]
    fn implementation_from_closure() {
        let implementation = TypedPartImplementation::new(1, First, |inp| Some(inp.len()));
        assert_eq!(Some(3), implementation.run("aaa"));
        assert_eq!(
            Some("3".to_owned()),
            PartImplementation::run(&implementation, "aaa")
        );
    }

    #[test]
    fn implementation_from_function() {
        let implementation = TypedPartImplementation::new(1, First, example_implementation);
        assert_eq!(Some(24), implementation.run("12"));
        assert_eq!(
            Some("24".to_owned()),
            PartImplementation::run(&implementation, "12")
        );
    }

    #[test]
    fn as_dyn_object() {
        let implementation = TypedPartImplementation::new(1, First, example_implementation);

        let part_implementation = Box::new(implementation) as Box<dyn PartImplementation>;

        assert_eq!(Some("2".to_owned()), part_implementation.run("1"));
        assert_eq!(1, part_implementation.day());
        assert_eq!(First, part_implementation.part());
    }
}
