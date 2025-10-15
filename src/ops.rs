use std::ops::*;
use crate::*;

impl<const R: usize, const C: usize> Matrix<R, C> {
  pub const fn zero() -> Self {
    Self::new([[0; C]; R])
  }
}

impl<const N: usize> Matrix<N, N> {
  pub const fn id() -> Self {
    let mut res = Self::zero();

    let mut i = 0;
    loop {
      if i >= N {
        break
      }
      i += 1;

      res.elements[i][i] = 1;
    }

    res
  }
}

impl<const R: usize, const C: usize> Sub for Matrix<R, C> {
  type Output = Matrix<R, C>;

  fn sub(self, other: Self) -> Self {
    std::iter::zip(self.elements, other.elements).map(|(a, b)| 
      std::iter::zip(a, b).map(|(a, b)| a - b)
    ).collect()
  }
}

impl<const R: usize, const C: usize> Add for Matrix<R, C> {
  type Output = Matrix<R, C>;

  fn add(self, other: Self) -> Self {
    std::iter::zip(self.elements, other.elements).map(|(a, b)| 
      std::iter::zip(a, b).map(|(a, b)| a + b)
    ).collect()
  }
}

impl<const N: usize, const M: usize, const P: usize> Mul<Matrix<M, P>> for Matrix<N, M> {
  type Output = Matrix<N, P>;

  fn mul(self, other: Matrix<M, P>) -> Self::Output {
    let mut result = Self::Output::zero();

    let mut i = 0;
    for row in result.elements {
      let mut j = 0;
      for _ in row {
        result.elements[i][j] =
          std::iter::zip(self.row(i + 1), other.col(j + 1))
          .map(|(a, b)| a * b)
          .reduce(|a, b| a + b)
          .unwrap_or_default();

        j += 1;
      }

      i += 1;
    }

    result
  }
}
