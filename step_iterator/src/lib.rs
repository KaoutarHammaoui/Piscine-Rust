use std::ops::Add;

pub struct StepIterator<T> {
    current:Option<T>,
    end:T,
    step:T,
}

impl<T: Copy+PartialOrd+Add<Output= T>> StepIterator<T> {
	pub fn new(beg: T, end: T, step: T) -> Self {
        Self{current:Some(beg),end,step,}
	}
}

impl<T: Copy+PartialOrd+Add<Output= T>> Iterator for StepIterator<T> {
    type Item=T;
    fn next(&mut self)->Option<Self::Item>{
        let val=self.current?;
        if val>self.end{
            self.current=None;
            return None;
        }
        let nxt_vl=val+self.step;
        if val==self.end || nxt_vl>self.end|| nxt_vl<val{
            self.current=None;
        }else{
            self.current=Some(nxt_vl);
        }
        Some(val)
    }
}
