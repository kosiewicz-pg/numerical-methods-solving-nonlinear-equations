use crate::metody::{error, najblizszy_pierwiastek};

pub fn naglowek() {
    println!(
        "{:<4} | {:<14} | {:>6} | {:>7} | {:>3} | {:>22} | {:>9}",
        "fun", "metoda", "x0", "eps", "k", "x_k", "błąd"
    );
    println!("{}", "-".repeat(85));
}
pub fn wiersz(
    fun: &str,
    metoda: &str,
    x0: f64,
    eps: f64,
    wynik: Option<(f64, usize)>,
    pierwiastki: &[f64],
) {
    match wynik {
        Some((x, k)) => {
            let alpha = najblizszy_pierwiastek(x, pierwiastki);
            println!(
                "{:<4} | {:<14} | {:>6} | {:>7.0e} | {:>3} | {:>22.16} | {:>9.2e}",
                fun,
                metoda,
                x0,
                eps,
                k,
                x,
                error(x, alpha)
            );
        }
        None => println!(
            "{:<4} | {:<14} | {:6} | {:>7.0e} | brak zbieżności",
            fun, metoda, x0, eps
        ),
    }
}
