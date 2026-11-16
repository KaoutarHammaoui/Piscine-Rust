pub fn fibonacci(n: u32) -> u32 {
    let mut v = vec![0, 1];
    let mut i = 2;
    let mut r = 0;
    while i <= n {
        r += v[(i - 1) as usize]+ v[(i - 2) as usize];
        v.push(r);
        r=0;
        i += 1;
    }
    v[n as usize]
}
