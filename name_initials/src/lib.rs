pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut res=Vec::<String>::new();

    for na in names{
        let mut s=String::new();
        for n in na.split_whitespace(){
            if let Some(c)=n.chars().next(){
                s.push(c);
                s.push('.');
                s.push(' ');
            }
        }
        s.pop();
        res.push(s)
    }
    res
}
