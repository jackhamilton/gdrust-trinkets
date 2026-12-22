use crate::gdrust_trinkets::script::{models::*, speaker::Speaker};

#[derive(PartialEq, Debug)]
enum ValidSpeakers {
    JOHN
}

impl Speaker for ValidSpeakers {
    fn from_string(string: &str) -> Option<Self> {
        if string.trim().to_lowercase() == "john" {
            Some(ValidSpeakers::JOHN)
        } else {
            None
        }
    }

    fn string_name(&self) -> &'static str {
        if *self == ValidSpeakers::JOHN {
            return "John"
        } else { return "" }
    }
}

#[test]
fn test_read_script() {
    let script: Script<ValidSpeakers> = Script::decode_script(
        "
    John: Hello, this is a test line.
    ",
    );
    assert_eq!(
        *script.parts.first().unwrap(),
        ScriptPart::Line(Line {
            speaker: ValidSpeakers::JOHN,
            line: "Hello, this is a test line.".to_string()
        })

    )
}
