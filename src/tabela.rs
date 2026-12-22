use crate::metody::{error, najblizszy_pierwiastek};

pub fn naglowek() {
    println!(
        "{:<5} | {:>10} | {:>10} | {:>13} | {:>10} | {:>16} | {:>16}",
        "x0", "k (Newton)", "α Newton", "k (wielo)", "α wielo", "błąd (Newton)", "błąd (wielo)"
    );
    println!("{}", "-".repeat(103));
}

pub fn wiersz(
    x0: f64,
    newton: Option<(f64, usize)>,
    wielopunktowa: Option<(f64, usize)>,
    pierwiastki: &[f64],
) {
    fn pola(wynik: Option<(f64, usize)>, pierwiastki: &[f64]) -> (String, String, String) {
        match wynik {
            Some((x, k)) => {
                let alpha = najblizszy_pierwiastek(x, pierwiastki);
                (
                    k.to_string(),
                    format!("{alpha:.4}"),
                    format!("{:.3e}", error(x, alpha)),
                )
            }
            None => (
                "brak zbieżności".to_string(),
                "—".to_string(),
                "—".to_string(),
            ),
        }
    }

    let (k_newton, alpha_newton, blad_newton) = pola(newton, pierwiastki);
    let (k_wielo, alpha_wielo, blad_wielo) = pola(wielopunktowa, pierwiastki);
    println!(
        "{:<5.1} | {:>10} | {:>10} | {:>13} | {:>10} | {:>16} | {:>16}",
        x0, k_newton, alpha_newton, k_wielo, alpha_wielo, blad_newton, blad_wielo
    );
}
