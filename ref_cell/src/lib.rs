use std::rc::Rc;
use std::cell::{RefCell,Cell};

#[derive(Debug,PartialEq,Eq)]
pub struct Tracker{
    pub messages:RefCell<Vec<String>>,
    value: Cell<usize>,
    max:usize,
}

impl Tracker{
    pub fn new(max:usize)->Self{
        Self{
            messages:RefCell::new(Vec::new()),
            value:Cell::new(0),
            max,
        }
    }
    pub fn set_value<T>(&self,value:&Rc<T>){
        let cn= Rc::strong_count(value);

        if cn>self.max{
            self.messages.borrow_mut().push(String::from("Error: You can't go over your quota!"));
        }else{
            self.value.set(cn);
            let pr= (cn*100)/self.max;
            if pr>70{
                self.messages.borrow_mut().push(format!("Warning: You have used up over {}% of your quota!",pr));
            }
        }
    }

    pub fn peek<T>(&self,value:&Rc<T>){
        let cn=Rc::strong_count(value);
        let pr=(cn*100)/self.max;
        self.messages.borrow_mut().push(format!("Info: This value would use {}% of your quota",pr))
    }
}