pub fn scytale_cipher(s: &str, letters_per_turn: usize) -> String {
    if s.is_empty() || letters_per_turn==0{return String::new()};

    let c:Vec<char>= s.chars().collect();
    let cols= c.len().div_ceil(letters_per_turn);
    let mut res=String::new();

    for l in 0..letters_per_turn{
        for co in 0..cols{
            let ind=co* letters_per_turn+l ; 
            res.push(*c.get(ind).unwrap_or(&' '));            
        }
    }
    res.trim_end().to_string()
}