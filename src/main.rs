mod ops;
use collect_array::*;

#[derive(Debug)]
pub struct Matrix<const R: usize, const C: usize> {
  elements: [[i32; C]; R],
}

fn main() {
  let a = Matrix::new([
    [ 1, 2, ],
    [ 3, 4, ],
  ]);

  let b = Matrix::new([
    [ 5, 2, ],
    [ 3, 0, ],
  ]);

  println!("a:\n{a}");
  println!("");
  println!("b:\n{b}");
  println!("");
  println!("{}", b + a);
}

impl<const R: usize, const C: usize> Matrix<R, C> {
  pub const fn new(elements: [[i32; C]; R]) -> Self {
    Self {
      elements
    }
  }

  pub fn col(&self, j: usize) -> [i32; R] {
    if j > C || j == 0 {
      panic!("Matrix index out of bounds")
    }

    let mut result = [0; R];

    let mut r = 0;
    for row in self.elements {
      result[r] = row[j - 1];

      r += 1;
    }

    result
  }

  pub fn row(&self, i: usize) -> [i32; C] {
    if i > R || i == 0 {
      panic!("Matrix index out of bounds")
    }

    self.elements[i - 1]
  }

  pub fn elem(&self, i: usize, j: usize) -> i32 {
    if i > R || j > C || i == 0 || j == 0 {
      panic!("Matrix index out of bounds")
    }

    self.elements[i - 1][j - 1]
  }
}

impl<const R: usize, const C: usize, It: IntoIterator<Item = i32>> FromIterator<It> for Matrix<R, C> {
  fn from_iter<ItE: IntoIterator<Item = It>>(it: ItE) -> Self {
    Self::new(
      it.into_iter().map(|r| r.into_iter().take(C).collect::<CollectArrayResult<_, C>>().unwrap()).take(R).collect::<CollectArrayResult<_, R>>().unwrap()
    )
  }
}

impl<const R: usize, const C: usize> std::fmt::Display for Matrix<R, C> {
  fn fmt(&self,
         formatter: &mut std::fmt::Formatter,
  ) -> Result<(), std::fmt::Error> {
    let mut first = true;
    for row in self.elements {
      if !first {
        write!(formatter, "\n")?;
      }
      first = false;

      write!(formatter, "{:?}", row)?;
    }

    Ok(())
  }
}
