use crate::gdrust_trinkets::script::models::*;

#[test]
fn test_read_script() {
    let script = Script::decode_script(
        "
    John: Hello, this is a test line.
    ",
    );
    assert_eq!(
        *script.parts.first().unwrap(),
        ScriptPart::Line(Line {
            speaker: "John".to_string(),
            line: "Hello, this is a test line.".to_string()
        })

    )
}
