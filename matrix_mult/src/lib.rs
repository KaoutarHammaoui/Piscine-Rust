use std::ops::{Add,Mul};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Clone> Matrix<T> {
	pub fn number_of_cols(&self) -> usize {
        self.0.first().map_or(0, |r| r.len())
	}

	pub fn number_of_rows(&self) -> usize {
       self.0.len()
	}

	pub fn row(&self, n: usize) -> Vec<T> {
        self.0[n].clone()
	}

	pub fn col(&self, n: usize) -> Vec<T> {
        self.0.iter().map(|r| r[n].clone()).collect()
	}
}

impl <T: Mul<Output=T>+Add<Output=T>+Default+Copy> Mul for Matrix<T>{
    type Output=Option<Self>;
    fn mul(self,rhs:Self) ->Self::Output{
        if self.number_of_cols()!= rhs.number_of_rows(){return None;}
        let rows=self.number_of_rows();
        let cols=rhs.number_of_cols();
        let inner=self.number_of_cols();
        let mut data=vec![vec![T::default();cols];rows];
        for r in 0..rows{
            for c in 0..cols{
                let mut acc=T::default();
                for k in 0..inner{
                    acc=acc+self.0[r][k] *rhs.0[k][c];
                }
                data[r][c]=acc;
            }
        }
        Some(Matrix(data))
    }
}
