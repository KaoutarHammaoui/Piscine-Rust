pub fn first_subword(mut s: String) -> String {
    let mut res=String::new();
    for (i,j) in s.chars().enumerate(){
        if ((j as u8>=65 && j as u8<=95 )|| j=='_') && i!=0{
           return res;
        }
        res.push(j);
    }
    res
}
