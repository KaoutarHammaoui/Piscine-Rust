use std::cell::{Cell, RefCell};

#[derive(Debug)]
pub struct ThreadPool {
    pub drops: Cell<usize>,
    pub states: RefCell<Vec<bool>>
}

impl ThreadPool {
    pub fn new() -> Self {
        Self { drops: Cell::new(0), states: RefCell::new(Vec::<bool>::new()) }
    }

    pub fn new_thread(&self, c: String) -> (usize, Thread<'_>) {
       let th= Thread::new(self.thread_len(),c,self);
       let d=th.pid;
       self.states.borrow_mut().push(false);
       (d,th)
    }

    pub fn thread_len(&self) -> usize {
        self.states.borrow().len()
    }

    pub fn is_dropped(&self, id: usize) -> bool {
       self.states.borrow().get(id).copied().unwrap_or(false)
    }

    pub fn drop_thread(&self, id: usize) {
        let i= self.is_dropped(id);
        if i{
           panic!("{} is already dropped",id)
        }
        self.states.borrow_mut()[id]=true;
        self.drops.set(self.drops.get()+1);
    }
}

#[derive(Debug)]
pub struct Thread<'a> {
    pub pid: usize,
    pub cmd: String,
   pub parent: &'a ThreadPool,
}

impl<'a> Thread<'a> {
    pub fn new(p: usize, c: String, t: &'a ThreadPool) -> Self {
        Self { pid: p, cmd: c, parent: t }
    }

    pub fn skill(self) {}
}

impl<'a> Drop for Thread<'a> {
    fn drop(&mut self){
        self.parent.drop_thread(self.pid);
    }
}