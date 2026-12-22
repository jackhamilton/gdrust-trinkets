pub trait Speaker: Sized {
    fn from_string(string: &str) -> Option<Self>;
    fn string_name(&self) -> &'static str;
}
