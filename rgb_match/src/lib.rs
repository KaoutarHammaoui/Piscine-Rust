#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn swap(mut self, first: u8, second: u8) -> Color {
        for c in [&mut self.r,&mut self.g, &mut self.b, &mut self.a]{
            *c= match *c{
                x if x==first =>second, //equals fst so it became snd
                x if x==second=>first, //equals nd => first
                x=>x, //none f them=> unchanged
            };
        }
        self
    }
}
