const MIN_POCHODNA: f64 = 1e-15;

fn bezpieczna_pochodna(fp: &dyn Fn(f64) -> f64, x: f64) -> Option<f64> {
    let pochodna = fp(x);
    if pochodna.is_finite() && pochodna.abs() >= MIN_POCHODNA {
        Some(pochodna)
    } else {
        None
    }
}

pub fn phi_newton(x: f64, f: &dyn Fn(f64) -> f64, fp: &dyn Fn(f64) -> f64) -> Option<f64> {
    let pochodna = bezpieczna_pochodna(fp, x)?;
    Some(x - f(x) / pochodna)
}

pub fn phi_wielopunktowa(x: f64, f: &dyn Fn(f64) -> f64, fp: &dyn Fn(f64) -> f64) -> Option<f64> {
    let fx = f(x);
    let pochodna_x = bezpieczna_pochodna(fp, x)?;
    let u = fx / pochodna_x;
    let pochodna_x_minus_u = bezpieczna_pochodna(fp, x - u)?;
    let z = x - 2.0 / 9.0 * (2.0 * u + fx / pochodna_x_minus_u);
    let pochodna_z = bezpieczna_pochodna(fp, z)?;
    Some(x - 0.25 * (u + 3.0 * fx / pochodna_z))
}

//funkcja licząca błąd | jeżeli alpha == 0 to liczy błąd bezwzględny
pub fn error(x: f64, alpha: f64) -> f64 {
    if alpha == 0.0 {
        (x - alpha).abs() //błąd bezwzględny
    } else {
        ((x - alpha) / alpha).abs() //błąd względny
    }
}

pub fn iteruj(
    phi: fn(f64, &dyn Fn(f64) -> f64, &dyn Fn(f64) -> f64) -> Option<f64>,
    f: &dyn Fn(f64) -> f64,
    fp: &dyn Fn(f64) -> f64,
    x0: f64,
    eps: f64,
    max_iter: usize,
) -> Option<(f64, usize)> {
    let mut x = x0;
    for k in 1..=max_iter {
        let nowy = phi(x, f, fp)?;
        if !nowy.is_finite() {
            return None;
        }

        if (nowy - x).abs() < eps {
            return Some((nowy, k));
        }
        x = nowy;
    }
    None
}

pub fn iteruj_historia<F>(phi: F, x0: f64, eps: f64, max_iter: usize) -> Option<Vec<f64>>
where
    F: Fn(f64) -> Option<f64>,
{
    if !x0.is_finite() {
        return None;
    }

    let mut x = x0;
    let mut historia = vec![x];

    for _ in 0..max_iter {
        let nowy = phi(x)?;
        if !nowy.is_finite() {
            return None;
        }
        historia.push(nowy);
        if (nowy - x).abs() < eps {
            return Some(historia);
        }
        x = nowy;
    }
    None
}

//wybiera dokładny pierwiastek najbliższy otrzymanemu przybliżeniu
pub fn najblizszy_pierwiastek(x: f64, pierwiastki: &[f64]) -> f64 {
    pierwiastki
        .iter()
        .copied()
        .min_by(|a, b| (x - a).abs().total_cmp(&(x - b).abs()))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::{iteruj_historia, phi_newton, phi_wielopunktowa};

    #[test]
    fn newton_stops_for_small_derivative() {
        let f = |_| 1.0;
        let fp = |_| 1e-16;
        assert_eq!(phi_newton(0.0, &f, &fp), None);
    }

    #[test]
    fn wielopunktowa_stops_when_any_denominator_derivative_is_small() {
        let f = |_| 1.0;

        assert_eq!(phi_wielopunktowa(0.0, &f, &|_| 0.0), None);
        assert_eq!(
            phi_wielopunktowa(0.0, &f, &|x| if x == 0.0 { 1.0 } else { 0.0 }),
            None
        );
        assert_eq!(
            phi_wielopunktowa(
                0.0,
                &f,
                &|x| if x.abs() < 1e-12 || (x + 1.0).abs() < 1e-12 {
                    1.0
                } else {
                    0.0
                }
            ),
            None
        );
    }

    #[test]
    fn historia_includes_initial_and_converged_values() {
        let historia = iteruj_historia(|x| Some(x / 2.0), 1.0, 0.3, 10).unwrap();
        assert_eq!(historia, vec![1.0, 0.5, 0.25]);
    }

    #[test]
    fn historia_returns_none_when_iteration_does_not_converge() {
        assert_eq!(iteruj_historia(|x| Some(x + 1.0), 0.0, 1e-12, 3), None);
        assert_eq!(iteruj_historia(|_| None, 0.0, 1e-12, 3), None);
    }
}
