#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}
impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String,f32)>,
    pub receipt: Vec<f32>,
}
impl Cart {
    pub fn new() -> Cart {
        Cart{items:Vec::new(),receipt:Vec::new()}
    }
    pub fn insert_item(&mut self, s: &Store, ele: String) {
        for (n,p) in &s.products{
            if n==&ele{
                self.items.push((n.clone(),*p));
                break;
            }
        }
    }
    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let mut prices:Vec<f32>= self.items.iter().map(|(_,pr)| *pr).collect();
        prices.sort_by(|a,b| a.total_cmp(b));
        let tot:f32=prices.iter().copied().sum();
        let free= prices.len()/3;
        let disc:f32=prices.iter().take(free).copied().sum();
        let rat=if tot>0.0{(tot-disc)/tot}else{1.0};
        let rn=|x:f32|(x*100.0).round()/100.0;
        let mut rec:Vec<f32>=prices.into_iter().map(|p| rn(p*rat)).collect();
        rec.sort_by(|a,b| a.total_cmp(b));
        self.receipt=rec.clone();
        rec
    }

}
