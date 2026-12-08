pub fn delete_prefix<'a>(prefix: &'a str, s: &'a str) -> Option<&'a str> {
    if !s.starts_with(prefix){return None}
    let res= s.trim_start_matches(prefix);
    Some(res)
}
