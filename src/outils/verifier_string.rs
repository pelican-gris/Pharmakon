use regex::regex;

pub fn verifier_string_AZ_(s:&String) -> bool {
    regex!(r"^[A-Za-z\\s]+$").is_match(s)
}