use std::sync::LazyLock;

use regex::Regex;
use strum::EnumIter;

// Not 100% sold on this architecture but let's try it

#[derive(Debug, PartialEq)]
pub enum ScriptPart {
    Line(Line),
}

#[derive(Debug, PartialEq)]
pub struct Line {
    pub speaker: String,
    pub line: String,
}

#[derive(EnumIter)]
pub enum ScriptPartSyntax {
    Line,
}

pub struct Script {
    pub parts: Vec<ScriptPart>,
}
