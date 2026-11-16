pub fn sum(a: u8, b: u8) -> String {
    match a.checked_add(b){
        Some(vl)=>vl.to_string(),
        None=>"ERROR: attempt to add with overflow".to_string(),
    }
}

pub fn diff(a: i16, b: i16) ->String {
    match a.checked_sub(b){
        Some(vl)=> vl.to_string(),
        None=> "ERROR: attempt to subtract with overflow".to_string()
    }
}

pub fn pro(a: i8, b: i8) -> String {
    match a.checked_mul(b){
        Some(vl)=>vl.to_string(),
        None=>"ERROR: attempt to multiply with overflow".to_string()
    }
}

pub fn quo(a: f32, b: f32) -> String{
    if b==0.0{
        return  "cannot devide by 0".to_string();
    }
    (a/b).to_string()
}

pub fn rem(a: f32, b: f32) -> String {
    if b==0.0{
        return "cannot devide by 0".to_string();
    }
    (a%b).to_string()
}
