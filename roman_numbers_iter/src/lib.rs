use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
	Nulla,
	I,
	V,
	X,
	L,
	C,
	D,
	M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);
impl RomanNumber {
    fn digit_value(digit: &RomanDigit) -> u32 {
        match digit {
            Nulla => 0,
            I => 1,
            V => 5,
            X => 10,
            L => 50,
            C => 100,
            D => 500,
            M => 1000,
        }
    }

    pub fn to_u32(&self) -> u32 {
        let mut tot = 0;
        let mut i = 0;
        let dgts = &self.0;

        while i < dgts.len() {
            let curr = Self::digit_value(&dgts[i]);
            if i + 1 < dgts.len() {
                let nxt = Self::digit_value(&dgts[i + 1]);
                if curr < nxt {
                    tot += nxt - curr;
                    i += 2;
                    continue;
                }
            }
            tot += curr;
            i += 1;
        }

        tot
    }
}
impl From<u32> for RomanNumber {
	fn from(mut value: u32) -> Self {
		let nums=[
            (1000, vec![M]),
            (900, vec![C, M]),
            (500, vec![D]),
            (400, vec![C, D]),
            (100, vec![C]),
            (90, vec![X, C]),
            (50, vec![L]),
            (40, vec![X, L]),
            (10, vec![X]),
            (9, vec![I, X]),
            (5, vec![V]),
            (4, vec![I, V]),
            (1, vec![I]),
        ];
        let mut res = Vec::new();
        if value == 0 {
            return RomanNumber(vec![Nulla]);
        }
        for (nbr, dg) in nums {
            while value >= nbr {
                res.extend(&dg);
                value -= nbr;
            }
        }

        RomanNumber(res)

    }
}


impl Iterator for RomanNumber {
    type Item=RomanNumber;
    fn next(&mut self)->Option<Self::Item>{
        let nxt_vl=self.to_u32()+1;
        *self=RomanNumber::from(nxt_vl);
        Some(self.clone())
    }
}
