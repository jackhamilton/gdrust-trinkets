use std::{fs::File, io::{Error, Read}, path::PathBuf};

use crate::gdrust_trinkets::script::{models::*, speaker::Speaker};

impl<T: Speaker> Script<T> {
    fn to_line(line: &str) -> Option<ScriptPart<T>> {
        let line = line.trim();
        let captures = match ScriptPartSyntax::LINE_REGEX.captures(line) {
            Some(captures) => captures,
            None => return None,
        };
        if let Some(speaker) = captures.name("speaker")
            && let Some(line) = captures.name("line")
        {
            match T::from_string(speaker.as_str()) {
                Some(speaker) => {
                    return Some(ScriptPart::Line(Line {
                        speaker: speaker,
                        line: line.as_str().to_string(),
                    }));
                },
                None => return None,
            }
        } else {
            return None;
        }
    }

    pub fn decode_script(script: &str) -> Script<T> {
        let parts: Vec<&str> = script.split_terminator("\n").collect();
        let script_parts = parts
            .iter()
            .filter(|part|
                !part.trim().is_empty()
            )
            .map(|part| {
                if let Some(line) = Self::to_line(part) {
                    line
                } else {
                    panic!("Invalid line {} - did not match any line regex", part)
                }
            })
            .collect();
        Script { parts: script_parts }
    }

    pub fn read_script_file(path: &PathBuf) -> Result<Script<T>, Error> {
        let mut handle = File::open(path)?;
        let mut script_str = String::new();
        handle.read_to_string(&mut script_str)?;
        Ok(Self::decode_script(&script_str))
    }
}
