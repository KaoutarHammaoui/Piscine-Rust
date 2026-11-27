pub fn is_pangram(s: &str) -> bool {
    let st= s.to_lowercase();
    for i in (97 as char )..=(122 as char){
        if !st.contains(i as char){
            return false
        }
    }
    return true
}
