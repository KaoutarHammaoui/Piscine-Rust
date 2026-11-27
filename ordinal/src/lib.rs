pub fn num_to_ordinal(x: u32) -> String {
    let mut r=String::new();
    r.push_str(&x.to_string());
    if x%100>=11 && x%100<=13{
       r.push_str("th");
       return r
    }

    let lst=  x.to_string().chars().last();
    match lst{
        Some('1') =>r.push_str("st"),
        Some('2') =>r.push_str("nd"),
        Some('3') => r.push_str("rd"),
        _ =>r.push_str("th"),
    }
    r
}
