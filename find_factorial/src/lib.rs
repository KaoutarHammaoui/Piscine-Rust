pub fn factorial(num: u64) -> u64 {
    let mut i=num;
    let mut res:u64=1;
    if num==0{
        return 1
    }
    while i>0{
        res*= i;
        i-=1
    }
    res
}