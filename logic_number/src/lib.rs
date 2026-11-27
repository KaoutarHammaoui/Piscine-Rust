pub fn number_logic(num: u32) -> bool {
    let ln= num.to_string().len();
    let mut tot=0;
    for i in num.to_string().chars(){
        
        tot+= i.to_digit(10).unwrap().pow(ln as u32)
    }
    tot==num
}
