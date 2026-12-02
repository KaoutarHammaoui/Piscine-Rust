#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    pub rolls:Vec<u32>,
    pins_left:u32,
    second_roll:bool,
}

impl BowlingGame {
    pub fn new() -> Self {
        Self{
            rolls: Vec::new(),
            pins_left:10,
            second_roll:false,
        }
    }

    pub fn roll(&mut self, pins: u32) -> Result<(), Error> {
        if self.score().is_some(){
            return Err(Error::GameComplete);
        }
        if pins>self.pins_left{
            return Err(Error::NotEnoughPinsLeft);
        }
        self.rolls.push(pins);
        if !self.second_roll{
            if pins==10{
                self.pins_left=10
            }else{
                self.pins_left-=pins;
                self.second_roll=true;
            }
        }else{
            self.pins_left=10;
            self.second_roll=false;
        }

        Ok(())
    }

    pub fn score(&self) -> Option<u32> {
        let mut tot=0;
        let mut i=0;
        for _ in 0..10{
            let fst=*self.rolls.get(i)?;
            if fst==10{
                let nxt=*self.rolls.get(i+1)?;
                let nxt2=*self.rolls.get(i+2)?;
                tot+=10+nxt+nxt2;
                i+=1;
            }else{
                let nd=*self.rolls.get(i+1)?;
                if fst+nd==10{
                    let nxt1=*self.rolls.get(i+2)?;
                    tot+=10+nxt1;
                }else{
                    tot+=fst+nd;
                }
                i+=2;
            }
        }
        Some(tot)
    }   
}
