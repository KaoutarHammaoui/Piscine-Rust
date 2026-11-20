pub fn char_length(s: &str) -> usize {
    let ln:Vec<char>= s.chars().collect();
    ln.len()
}
