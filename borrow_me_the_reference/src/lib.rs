pub fn delete_and_backspace(s: &mut String) {
    let mut res = String::new();
    let mut i = 0;
    let mut delete = 0;
    let v:Vec<char> = s.chars().collect();
    while i < v.len() {
        if v[i] == '-' {
            res.pop();
        } else if v[i] == '+' {
            delete += 1;
        } else {
            if delete > 0 {
                delete -= 1;
            } else {
                res.push(v[i]);
            }
        }
        i += 1;
    }
    *s = res;
}

pub fn do_operations(v: &mut [String]) {
    
    for i in v.iter_mut() {
        if i.contains('+') {
            let parts:Vec<&str> = i.split('+').collect();
            let a:i32= parts[0].parse().unwrap();
            let b:i32=parts[1].parse().unwrap();
                        let plus:i32= a+b;

            *i=(plus).to_string();
        }
            if i.contains('-')  {
            let parts:Vec<&str>= i.split('-').collect();
            let a:i32= parts[0].parse().unwrap();
            let b:i32=parts[1].parse().unwrap();
            let plus:i32= a-b;
            *i=(plus).to_string();
        }
    }
}
