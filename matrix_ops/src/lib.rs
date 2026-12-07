use std::ops::{Add,Mul,Sub};
use lalgebra_scalar::Scalar;
use matrix::Matrix;

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W:usize,const H:usize, T>(pub Matrix<W, H, T>);

impl<const W:usize,const H:usize, T> From<[[T; W]; H]> for Wrapper<W, H, T> {
    fn from(arr:[[T;W];H])->Self{Self(Matrix(arr))}
}

impl<const W:usize, const H:usize, T:Scalar<Item=T>+Copy+Add<Output=T>> Add for Wrapper<W, H, T> {
        type Output=Self;
        fn add(self,rhs:Self)->Self::Output{
            let mut out =Matrix::<W,H,T>::zero();
            for r in 0..H{
                for c in 0..W{
                    out.0[r][c]=self.0.0[r][c]+rhs.0.0[r][c];
                }
            }
            Wrapper(out)
        }
    
}

impl<const W:usize,const H:usize, T:Scalar<Item=T>+Copy+Sub<Output=T>> Sub for Wrapper<W, H, T> {  
        type Output=Self;
        fn sub(self,rhs:Self)->Self::Output{
            let mut out=Matrix::<W,H,T>::zero();
            for r in 0..H{
                for c in 0..W{
                    out.0[r][c]=self.0.0[r][c]-rhs.0.0[r][c];
                }
            }
            Wrapper(out)
        } 
}

impl<const S:usize, T:Scalar<Item=T>+Copy+Add<Output=T> +Mul<Output=T>> Mul for Wrapper<S, S, T> {
    type Output=Self;
    fn mul(self,rhs:Self)->Self::Output{
        let mut out=Matrix::<S,S,T>::zero();
        for r in 0..S{
            for c in 0..S{
                let mut sum=T::zero();
                for k in 0..S{
                    sum=sum+self.0.0[r][k]*rhs.0.0[k][c];
                }
                out.0[r][c]=sum;
            }
        }
        Wrapper(out)
    }
}
