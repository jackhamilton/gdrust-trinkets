use crate::gdrust_trinkets::script::models::ScriptPartSyntax;
use std::sync::LazyLock;

use regex::Regex;

impl ScriptPartSyntax {
    pub const LINE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(Self::Line.get_regex()).expect("Error constructing line regex")
    });

    fn get_regex(&self) -> &'static str {
        match self {
            Self::Line => r"^(?<speaker>[a-z|A-Z]*): (?<line>.*)$",
        }
    }
}
