use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
	A,
	AB,
	B,
	O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
	Positive,
	Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
	pub antigen: Antigen,
	pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
	type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
		let ant= &s[..s.len() - 1];
        let rh = &s[s.len() - 1..];
      let anti = match ant{
            "A"=>Antigen::A,
            "B"=>Antigen::B,
            "AB"=>Antigen::AB,
            "O"=>Antigen::O,
            _ => return Err(()),
        };
        let rhf= match rh{
            "+" =>RhFactor::Positive,
            "-" =>RhFactor::Negative,
            _ => return Err(()),
        };
        Ok(BloodType {antigen:anti,rh_factor:rhf,})
    }
}

impl fmt::Debug for BloodType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ant=match self.antigen{
            Antigen::A=>"A",
            Antigen::B=>"B",
            Antigen::AB=>"AB",
            Antigen::O=>"O",
        };
        let rh=match self.rh_factor{
            RhFactor::Positive=>"+",
            RhFactor::Negative=>"-",
        };
        write!(f,"{}{}",ant,rh)
    }
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        let ant= match  self.antigen {
            Antigen::A=> matches!(other.antigen,Antigen::A|Antigen::O),
            Antigen::B=>matches!(other.antigen,Antigen::B|Antigen::O),
            Antigen::AB=>true,
            Antigen::O=>matches!(other.antigen,Antigen::O)
        };
        let rh= match self.rh_factor{
            RhFactor::Positive=>true,
            RhFactor::Negative=>matches!(other.rh_factor,RhFactor::Negative)
        };
        ant &&rh
    }

    pub fn donors(self) -> Vec<Self> {
        let all=vec![
            BloodType{antigen:Antigen::A,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::B,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::AB,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::O,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::A,rh_factor:RhFactor::Negative},
            BloodType{antigen:Antigen::B,rh_factor:RhFactor::Negative},
            BloodType{antigen:Antigen::AB,rh_factor:RhFactor::Negative},
            BloodType{antigen:Antigen::O,rh_factor:RhFactor::Negative}
        ];
        all.into_iter().filter(|a| self.can_receive_from(*a)).collect()
    }

    pub fn recipients(self) -> Vec<Self> {
                let all=vec![
            BloodType{antigen:Antigen::A,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::B,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::AB,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::O,rh_factor:RhFactor::Positive},
            BloodType{antigen:Antigen::A,rh_factor:RhFactor::Negative},
            BloodType{antigen:Antigen::B,rh_factor:RhFactor::Negative},
            BloodType{antigen:Antigen::AB,rh_factor:RhFactor::Negative},
            BloodType{antigen:Antigen::O,rh_factor:RhFactor::Negative}
        ];
        all.into_iter().filter(|a| a.can_receive_from(self)).collect()
    }
}