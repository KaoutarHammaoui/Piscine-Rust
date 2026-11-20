pub fn capitalize_first(input: &str) -> String {
let mut chars=input.chars();
    match chars.next(){
        Some(fst)=>fst.to_uppercase().collect::<String>()+chars.as_str(),
        None=>String::new(),
    }
}

pub fn title_case(input: &str) -> String {
    let mut v=String::new();
    let mut flag= true;
    for w in input.chars(){
        if flag && w.is_alphanumeric(){
            v.extend(w.to_uppercase());
        }else{
            v.push(w);
        }
        flag= w.is_whitespace();
    }
    v
}

pub fn change_case(input: &str) -> String {
    let mut res = String::new();
    for i in input.chars(){
        if i.is_lowercase(){
            res.push_str(&i.to_uppercase().to_string());
            continue;
        }
        if  i.is_uppercase(){
            res.push_str(&i.to_lowercase().to_string());
            continue;
        }
        res.push(i);
    }
    res
}