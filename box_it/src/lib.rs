pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let v:Vec<&str>=s.split_whitespace().collect::<Vec<&str>>();
    let mut w=Vec::new();
    for i in v{
        let mut c=i.trim_end_matches('k').parse::<f64>().unwrap();
        if i.ends_with("k"){
            c*=1000.0;
            // w.push(c*1000.0)
        }
        w.push(Box::new(c as u32));
    }
    w
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut v=Vec::<u32>::new();
   for i in a{
        v.push(*i);  
   }
   v
}
