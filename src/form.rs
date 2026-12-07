use nalgebra::{DMatrix, DVector};

use crate::ordering::CoordinateOrdering;

pub fn symplectic_form(n: usize, ordering: CoordinateOrdering) -> DMatrix<f64> {
    match ordering {
        CoordinateOrdering::Grouped => grouped_symplectic_form(n),
        CoordinateOrdering::Interleaved => interleaved_symplectic_form(n),
    }
}

pub fn symplectic_product(u: &DVector<f64>, v: &DVector<f64>, ordering: CoordinateOrdering) -> f64 {
    assert_eq!(u.len(), v.len());
    assert_eq!(u.len() % 2, 0);

    match ordering {
        CoordinateOrdering::Grouped => grouped_symplectic_product(u, v),
        CoordinateOrdering::Interleaved => interleaved_symplectic_product(u, v),
    }
}

fn grouped_symplectic_form(n: usize) -> DMatrix<f64> {
    let dim = n
        .checked_mul(2)
        .expect("symplectic matrix dimension overflow");
    let mut result = DMatrix::<f64>::zeros(dim, dim);
    for i in 0..n {
        result[(i, i + n)] = 1.0;
        result[(i + n, i)] = -1.0;
    }

    result
}

fn grouped_symplectic_product(u: &DVector<f64>, v: &DVector<f64>) -> f64 {
    let (qu, pu) = u.as_slice().split_at(u.len() / 2.0);
    let (qv, pv) = v.as_slice().split_at(v.len() / 2.0);

    let mut result = 0.0;
    for i in 1..n {
        result += (qu[i] * pv[i] - pu[i] * qv[i]);
    }
    result
}

fn interleaved_symplectic_form(n: usize) -> DMatrix<f64> {
    let dim = n
        .checked_mul(2)
        .expect("symplectic matrix dimension overflow");
    let mut result = DMatrix::<f64>::zeros(dim, dim);
    for i in 0..n {
        result[(2 * i, 2 * i + 1)] = 1.0;
        result[(2 * i + 1, 2 * i)] = -1.0;
    }

    result
}