pub fn phi_newton(x: f64, f: &dyn Fn(f64) -> f64, fp: &dyn Fn(f64) -> f64) -> f64 {
    x - f(x) / fp(x)
}
pub fn phi_wielopunktowa(x: f64, f: &dyn Fn(f64) -> f64, fp: &dyn Fn(f64) -> f64) -> f64 {
    let fx = f(x);
    let u = fx / fp(x); // u(x)
    let z = x - 2.0 / 9.0 * (2.0 * u + fx / fp(x - u)); // argument f' w mianowniku
    x - 0.25 * (u + 3.0 * fx / fp(z))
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
    phi: fn(f64, &dyn Fn(f64) -> f64, &dyn Fn(f64) -> f64) -> f64,
    f: &dyn Fn(f64) -> f64,
    fp: &dyn Fn(f64) -> f64,
    x0: f64,
    eps: f64,
    max_iter: usize,
) -> Option<(f64, usize)> {
    let mut x = x0;
    for k in 1..=max_iter {
        let nowy = phi(x, f, fp);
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

//wybiera dokładny pierwiastek najbliższy otrzymanemu przybliżeniu
pub fn najblizszy_pierwiastek(x: f64, pierwiastki: &[f64]) -> f64 {
    pierwiastki
        .iter()
        .copied()
        .min_by(|a, b| (x - a).abs().total_cmp(&(x - b).abs()))
        .unwrap()
}

//jak iteruj, ale zwraca wszystkie kolejne przybliżenia x_1, x_2, ..., x_k
pub fn historia(
    phi: fn(f64, &dyn Fn(f64) -> f64, &dyn Fn(f64) -> f64) -> f64,
    f: &dyn Fn(f64) -> f64,
    fp: &dyn Fn(f64) -> f64,
    x0: f64,
    eps: f64,
    max_iter: usize,
) -> Vec<f64> {
    let mut xs = Vec::new();
    let mut x = x0;
    for _ in 0..max_iter {
        let nowy = phi(x, f, fp);
        if !nowy.is_finite() {
            break;
        }
        xs.push(nowy);
        if (nowy - x).abs() < eps {
            break;
        }
        x = nowy;
    }
    xs
}
