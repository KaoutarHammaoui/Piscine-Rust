pub fn pig_latin(text: &str) -> String {
    let mut i= text.find(|c| "aeiou".contains(c)).unwrap_or(text.len());
    if i>1 && text[..i].ends_with('q'){
        i+=1;
    }
    format!("{}{}ay",&text[i..],&text[..i])
}
