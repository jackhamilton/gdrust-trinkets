use crate::gdrust_trinkets::script::speaker::Speaker;
use strum::EnumIter;

// Not 100% sold on this architecture but let's try it

#[derive(Debug, PartialEq)]
pub enum ScriptPart<T: Speaker> {
    Line(Line<T>),
}

#[derive(Debug, PartialEq)]
pub struct Line<T: Speaker> {
    pub speaker: T,
    pub line: String,
}

#[derive(EnumIter)]
pub enum ScriptPartSyntax {
    Line,
}

pub struct Script<T: Speaker> {
    pub parts: Vec<ScriptPart<T>>,
}
