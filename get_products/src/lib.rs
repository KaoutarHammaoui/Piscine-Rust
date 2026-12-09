pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    if arr.len()<=1{return Vec::new();}
    let mut res=Vec::with_capacity(arr.len());
    let mut pref=1;
    for &x in &arr{
        res.push(pref);
        pref*=x;
    }
    let mut suf=1;
    for (i,&x)in arr.iter().enumerate().rev(){
        res[i]*=suf;
        suf*=x;
    }
    res
}
