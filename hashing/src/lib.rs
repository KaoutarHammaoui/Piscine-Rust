use std::collections::HashMap;

pub fn mean(list: &[i32]) -> f64 {
    let sum:i32=list.iter().sum();
    sum as f64/list.len() as f64
}

pub fn median(list: &[i32]) -> i32 {
    let mut v=list.to_vec();
    v.sort();

    let mid=v.len()/2;
    if v.len()%2==0{
        (v[mid-1]+v[mid])/2
    }else{
        v[mid]
    }
}

pub fn mode(list: &[i32]) -> i32 {
    let mut h=HashMap::new();
    for &n in list{
        *h.entry(n).or_insert(0)+=1;
    }
    *h.iter().max_by_key(|entry| entry.1).unwrap().0
}
