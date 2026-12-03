use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone)]
pub struct InvalidDayError;

impl Display for InvalidDayError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid day")
    }
}

impl Error for InvalidDayError {}

#[derive(Debug, Clone)]
pub struct InvalidPartError;

impl Display for InvalidPartError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid part")
    }
}

impl Error for InvalidPartError {}
