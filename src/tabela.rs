use crate::metody::{PowodStopu, error, najblizszy_pierwiastek};

pub fn naglowek() {
    println!(
        "{:<5} | {:>10} | {:>10} | {:>13} | {:>10} | {:>16} | {:>16}",
        "x0", "k (Newton)", "α Newton", "k (wielo)", "α wielo", "błąd (Newton)", "błąd (wielo)"
    );
    println!("{}", "-".repeat(103));
}

pub fn wiersz(
    x0: f64,
    newton: Result<(f64, usize), PowodStopu>,
    wielopunktowa: Result<(f64, usize), PowodStopu>,
    pierwiastki: &[f64],
) {
    fn pola(
        wynik: Result<(f64, usize), PowodStopu>,
        pierwiastki: &[f64],
    ) -> (String, String, String) {
        match wynik {
            Ok((x, k)) => {
                let alpha = najblizszy_pierwiastek(x, pierwiastki);
                (
                    k.to_string(),
                    format!("{alpha:.4}"),
                    format!("{:.3e}", error(x, alpha)),
                )
            }
            Err(powod) => (format!("brak: {powod}"), "—".to_string(), "—".to_string()),
        }
    }

    let (k_newton, alpha_newton, blad_newton) = pola(newton, pierwiastki);
    let (k_wielo, alpha_wielo, blad_wielo) = pola(wielopunktowa, pierwiastki);
    println!(
        "{:<5.1} | {:>10} | {:>10} | {:>13} | {:>10} | {:>16} | {:>16}",
        x0, k_newton, alpha_newton, k_wielo, alpha_wielo, blad_newton, blad_wielo
    );
}
