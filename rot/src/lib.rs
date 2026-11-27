pub fn rotate(input: &str, key: i8) -> String {
    let mut res=String::new();
    for i in input.chars(){
        if i.is_ascii_uppercase(){
            let r=( (i as i8 -65+key).rem_euclid(26)+65)as u8;
            res.push(r as char);
        } else if i.is_ascii_lowercase(){
            let r= ((i as i8 -97+key ).rem_euclid(26)+97) as u8;
            res.push(r as char);
        }else{
            res.push(i)
        };
    
    }
    res
}
