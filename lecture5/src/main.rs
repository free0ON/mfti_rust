use std::ops::{Add, Mul};

#[derive(Debug, PartialEq, Copy, Clone)]
struct Matrix<T> ((T, T), (T, T));

impl<T> Mul for Matrix<T>
where T: Clone + Copy + Add<Output=T> + Mul<Output=T>,
{

    type Output = Self;
    // |self.0,0 self.0.1| x |rhs.0.0 rhs.0.1| = |self.0.0*rhs.0.0+self.0.1*rhs.1.0 self.0.0*rhs.0.1+self.0.1*rhs.1.1|
    // |self.1.0 self.1.1|   |rhs.1.0 rhs.1.1|   |self.1.0*rhs.0.0+self.1.1*rhs.1.0 self.1.0*rhs.0.1+self.1.1*rhs.1.1|
    fn mul(self, rhs: Self) -> Self::Output {
        Matrix ((self.0.0.clone() * rhs.0.0.clone() + self.0.1.clone() * rhs.1.0.clone(), self.0.0 * rhs.0.1 + self.0.1 * rhs.1.1),
                (self.1.0.clone() * rhs.0.0.clone() + self.1.1.clone() * rhs.1.0.clone(), self.1.0 * rhs.0.1 + self.1.1 * rhs.1.1) )

    }

}

impl<T> Add for Matrix<T>
where T: Add<Output=T> + Copy  {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Matrix ((self.0.0.clone() + rhs.0.0.clone(), self.1.0.clone() + rhs.1.0.clone()),
                (self.1.0.clone() + rhs.1.0.clone(), self.1.1.clone() + rhs.1.1.clone()),)
    }
}


impl<T> Matrix<T>
where T: Clone + Copy + Add<Output=T> + Mul<Output=T> {
    fn pow(self, n: i32) -> Self {
        let mut pow_matrix = self.clone();
        for i in 1..n {
            pow_matrix = pow_matrix * pow_matrix;

        }
        pow_matrix
    }
}

fn main() {
    let option = Some(2);
    let x = 3;
    let new: Option<i32> = option.map(|val| -> i32 {
         val + x});

    println!("{:?}", new);

    let y = 10;
    let new2 = option.map(|val| {val * y});
    println!("{:?}", new2);


    let mut tuple = ( (1, 2),
                  (2, 3) );
    tuple.0.0 = 10;
    println!("{:?}", tuple.0.0);
    let matrix1 = Matrix::<i64>((1, 1), (1, 0));

    println!("{:?}", matrix1.pow(7));

}
