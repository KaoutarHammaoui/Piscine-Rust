use std::collections::HashMap;

pub fn arrange_phrase(phrase: &str) -> String {
    let mut h = HashMap::<usize, String>::new();

    let words = phrase.split_whitespace();

    for i in words {
        let mut n: usize = 0;
        let mut extracted = String::new();
        for j in i.chars() {
            if let Some(dg) = j.to_digit(10) {
                n = n * 10 + dg as usize;
            }
            if !j.is_numeric() {
                extracted.push(j);
            }
        }
        h.insert(n, extracted);
    }

    let mut entries: Vec<(usize, String)> = h.into_iter().collect();
    entries.sort_by_key(|(k, _)| *k);
    let v: Vec<String> = entries.into_iter().map(|(_, vl)| vl).collect();
    v.join(" ")
}
