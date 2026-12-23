const MIN_POCHODNA: f64 = 1e-15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowodStopu {
    LimitIteracji,
    MalaPochodna,
    NieSkonczonosc,
}

impl std::fmt::Display for PowodStopu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LimitIteracji => write!(f, "osiągnięto limit iteracji"),
            Self::MalaPochodna => write!(f, "pochodna jest zbyt mała"),
            Self::NieSkonczonosc => write!(f, "wystąpiła wartość NaN lub inf"),
        }
    }
}

fn bezpieczna_pochodna(fp: &dyn Fn(f64) -> f64, x: f64) -> Result<f64, PowodStopu> {
    let pochodna = fp(x);
    if !pochodna.is_finite() {
        return Err(PowodStopu::NieSkonczonosc);
    }
    if pochodna.abs() < MIN_POCHODNA {
        return Err(PowodStopu::MalaPochodna);
    }
    Ok(pochodna)
}

pub fn phi_newton(
    x: f64,
    f: &dyn Fn(f64) -> f64,
    fp: &dyn Fn(f64) -> f64,
) -> Result<f64, PowodStopu> {
    let fx = f(x);
    if !fx.is_finite() {
        return Err(PowodStopu::NieSkonczonosc);
    }
    let pochodna = bezpieczna_pochodna(fp, x)?;
    let nowy = x - fx / pochodna;
    if nowy.is_finite() {
        Ok(nowy)
    } else {
        Err(PowodStopu::NieSkonczonosc)
    }
}

pub fn phi_wielopunktowa(
    x: f64,
    f: &dyn Fn(f64) -> f64,
    fp: &dyn Fn(f64) -> f64,
) -> Result<f64, PowodStopu> {
    let fx = f(x);
    if !fx.is_finite() {
        return Err(PowodStopu::NieSkonczonosc);
    }
    let pochodna_x = bezpieczna_pochodna(fp, x)?;
    let u = fx / pochodna_x;
    if !u.is_finite() {
        return Err(PowodStopu::NieSkonczonosc);
    }
    let pochodna_x_minus_u = bezpieczna_pochodna(fp, x - u)?;
    let z = x - 2.0 / 9.0 * (2.0 * u + fx / pochodna_x_minus_u);
    if !z.is_finite() {
        return Err(PowodStopu::NieSkonczonosc);
    }
    let pochodna_z = bezpieczna_pochodna(fp, z)?;
    let nowy = x - 0.25 * (u + 3.0 * fx / pochodna_z);
    if nowy.is_finite() {
        Ok(nowy)
    } else {
        Err(PowodStopu::NieSkonczonosc)
    }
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
    phi: fn(f64, &dyn Fn(f64) -> f64, &dyn Fn(f64) -> f64) -> Result<f64, PowodStopu>,
    f: &dyn Fn(f64) -> f64,
    fp: &dyn Fn(f64) -> f64,
    x0: f64,
    eps: f64,
    max_iter: usize,
) -> Result<(f64, usize), PowodStopu> {
    if !x0.is_finite() {
        return Err(PowodStopu::NieSkonczonosc);
    }
    let mut x = x0;
    for k in 1..=max_iter {
        let nowy = phi(x, f, fp)?;
        if !nowy.is_finite() {
            return Err(PowodStopu::NieSkonczonosc);
        }

        if (nowy - x).abs() < eps {
            return Ok((nowy, k));
        }
        x = nowy;
    }
    Err(PowodStopu::LimitIteracji)
}

pub fn iteruj_historia<F>(
    phi: F,
    x0: f64,
    eps: f64,
    max_iter: usize,
) -> Result<Vec<f64>, PowodStopu>
where
    F: Fn(f64) -> Result<f64, PowodStopu>,
{
    if !x0.is_finite() {
        return Err(PowodStopu::NieSkonczonosc);
    }

    let mut x = x0;
    let mut historia = vec![x];

    for _ in 0..max_iter {
        let nowy = phi(x)?;
        if !nowy.is_finite() {
            return Err(PowodStopu::NieSkonczonosc);
        }
        historia.push(nowy);
        if (nowy - x).abs() < eps {
            return Ok(historia);
        }
        x = nowy;
    }
    Err(PowodStopu::LimitIteracji)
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
    use super::{PowodStopu, iteruj, iteruj_historia, phi_newton, phi_wielopunktowa};

    #[test]
    fn newton_stops_for_small_derivative() {
        let f = |_| 1.0;
        let fp = |_| 1e-16;
        assert_eq!(phi_newton(0.0, &f, &fp), Err(PowodStopu::MalaPochodna));
    }

    #[test]
    fn wielopunktowa_stops_when_any_denominator_derivative_is_small() {
        let f = |_| 1.0;

        assert_eq!(
            phi_wielopunktowa(0.0, &f, &|_| 0.0),
            Err(PowodStopu::MalaPochodna)
        );
        assert_eq!(
            phi_wielopunktowa(0.0, &f, &|x| if x == 0.0 { 1.0 } else { 0.0 }),
            Err(PowodStopu::MalaPochodna)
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
            Err(PowodStopu::MalaPochodna)
        );
    }

    #[test]
    fn historia_includes_initial_and_converged_values() {
        let historia = iteruj_historia(|x| Ok(x / 2.0), 1.0, 0.3, 10).unwrap();
        assert_eq!(historia, vec![1.0, 0.5, 0.25]);
    }

    #[test]
    fn historia_returns_none_when_iteration_does_not_converge() {
        assert_eq!(
            iteruj_historia(|x| Ok(x + 1.0), 0.0, 1e-12, 3),
            Err(PowodStopu::LimitIteracji)
        );
        assert_eq!(
            iteruj_historia(|_| Err(PowodStopu::MalaPochodna), 0.0, 1e-12, 3),
            Err(PowodStopu::MalaPochodna)
        );
    }

    #[test]
    fn iteration_distinguishes_stop_reasons() {
        let f = |_| 1.0;
        let fp = |_| f64::NAN;
        assert_eq!(
            iteruj(phi_newton, &f, &fp, 0.0, 1e-12, 10),
            Err(PowodStopu::NieSkonczonosc)
        );
        assert_eq!(
            iteruj(phi_newton, &f, &|_| 1.0, 0.0, 1e-12, 0),
            Err(PowodStopu::LimitIteracji)
        );
    }
}
