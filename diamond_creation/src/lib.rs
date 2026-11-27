pub fn get_diamond(c: char) -> Vec<String> {
    let n= c as usize - 'A' as usize;
    let mut rows:Vec<String>=(0..=n).map(|i| {
        let mut rw=vec![' ';2*n+1];
        let ltr =(b'A' + i as u8) as char ;
        rw[n-i]=ltr;
        rw[n+i]=ltr;
        rw.into_iter().collect()
    }).collect();
  
    let btm: Vec<String> = rows.iter().rev().skip(1).cloned().collect();
    rows.extend(btm);
    rows
}