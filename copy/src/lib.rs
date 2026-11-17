pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    (c,(c as f64).exp(),(c as f64).abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut v=Vec::new();
    for i in a.split_whitespace(){
        if let Ok(c)= i.parse::<f64>(){
            v.push((c.exp()).to_string());
        }
    }
    (a,v.join(" "))
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
        let mut v=Vec::new();
    for i in &b{ 
            v.push((*i as f64).abs().ln());  
    }
    (b,v)
}
