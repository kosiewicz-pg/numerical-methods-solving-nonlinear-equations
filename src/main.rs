mod funkcje;
mod metody;
mod tabela;
mod wykres;
mod zbieznosc;

use funkcje::*;
use metody::{
    PowodStopu, error, iteruj, iteruj_historia, najblizszy_pierwiastek, phi_newton,
    phi_wielopunktowa,
};
use tabela::{naglowek, wiersz};
use wykres::{Panel, pokaz};
use zbieznosc::wypisz_c_kp;

struct Wynik {
    x0: f64,
    newton: Result<(f64, usize), PowodStopu>,
    wielopunktowa: Result<(f64, usize), PowodStopu>,
}

fn badanie(
    nazwa: &str,
    rownanie: &str,
    f: &dyn Fn(f64) -> f64,
    fp: &dyn Fn(f64) -> f64,
    pierwiastki: &[f64],
    x0_values: &[f64],
    tolerancje: &[f64],
    eps_wykresu: f64,
    zakres_y_bledu: Option<(f64, f64)>,
) -> Vec<Panel> {
    let mut wykresy = Vec::new();

    for &eps in tolerancje {
        let wyniki: Vec<Wynik> = x0_values
            .iter()
            .map(|&x0| Wynik {
                x0,
                newton: iteruj(phi_newton, f, fp, x0, eps, 100),
                wielopunktowa: iteruj(phi_wielopunktowa, f, fp, x0, eps, 100),
            })
            .collect();

        println!("\nRównanie {nazwa}(x) = {rownanie}, eps = {eps:.0e}");
        naglowek();
        for wynik in &wyniki {
            wiersz(wynik.x0, wynik.newton, wynik.wielopunktowa, pierwiastki);
        }

        if (eps - eps_wykresu).abs() < 1e-15 {
            wykresy.push(Panel {
                tytul: format!("{nazwa}: liczba kroków k (eps = {eps:.0e})"),
                etykieta_y: "liczba kroków k".to_string(),
                logarytmiczna: false,
                zakres_y: None,
                newton: punkty(&wyniki, |wynik| {
                    wynik.newton.as_ref().ok().map(|(_, k)| *k as f64)
                }),
                wielopunktowa: punkty(&wyniki, |wynik| {
                    wynik.wielopunktowa.as_ref().ok().map(|(_, k)| *k as f64)
                }),
            });
            wykresy.push(Panel {
                tytul: format!("{nazwa}: błąd końcowy (eps = {eps:.0e})"),
                etykieta_y: "błąd względny, log10 (0 -> precyzja maszynowa)".to_string(),
                logarytmiczna: true,
                zakres_y: zakres_y_bledu,
                newton: punkty(&wyniki, |wynik| blad_log(&wynik.newton, pierwiastki)),
                wielopunktowa: punkty(&wyniki, |wynik| blad_log(&wynik.wielopunktowa, pierwiastki)),
            });
        }
    }

    wykresy
}

fn punkty(wyniki: &[Wynik], wartosc: impl Fn(&Wynik) -> Option<f64>) -> Vec<[f64; 2]> {
    wyniki
        .iter()
        .filter_map(|wynik| wartosc(wynik).map(|y| [wynik.x0, y]))
        .filter(|punkt| punkt[1].is_finite())
        .collect()
}

fn blad_log(wynik: &Result<(f64, usize), PowodStopu>, pierwiastki: &[f64]) -> Option<f64> {
    wynik.as_ref().ok().map(|(x, _)| {
        let blad = error(*x, najblizszy_pierwiastek(*x, pierwiastki));
        if blad == 0.0 {
            f64::EPSILON.log10()
        } else {
            blad.log10()
        }
    })
}

fn wypisz_historie<F>(nazwa: &str, phi: F, x0: f64, eps: f64, alpha: f64)
where
    F: Fn(f64) -> Result<f64, PowodStopu>,
{
    match iteruj_historia(phi, x0, eps, 100) {
        Ok(historia) => wypisz_c_kp(nazwa, &historia, alpha),
        Err(powod) => println!("\nBrak zbieżności dla przypadku {nazwa}: {powod}"),
    }
}

fn main() -> eframe::Result {
    let tolerancje = [1e-4, 1e-8, 1e-12];
    let eps_wykresu = 1e-8;

    let wykresy_f = badanie(
        "f",
        "5^x - x - 3",
        &f,
        &fp,
        &PIERW_F,
        &[-3.5, -3.0, -2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0, 3.0],
        &tolerancje,
        eps_wykresu,
        Some((-16.0, -14.0)),
    );
    let wykresy_g = badanie(
        "g",
        "(x-1)^2 (x-2)",
        &g,
        &gp,
        &PIERW_G,
        &[-0.5, 0.0, 0.5, 0.8, 1.2, 1.5, 1.8, 2.2, 2.5, 3.0],
        &tolerancje,
        eps_wykresu,
        None,
    );

    let eps_rzad = 1e-12;
    wypisz_historie(
        "f, Newton, x0=3.0",
        |x| phi_newton(x, &f, &fp),
        3.0,
        eps_rzad,
        PIERW_F[1],
    );
    wypisz_historie(
        "f, wielopunktowa, x0=3.0",
        |x| phi_wielopunktowa(x, &f, &fp),
        3.0,
        eps_rzad,
        PIERW_F[1],
    );
    wypisz_historie(
        "f, wielopunktowa, x0=3.0 (diagnostyka eps=1e-15)",
        |x| phi_wielopunktowa(x, &f, &fp),
        3.0,
        1e-15,
        PIERW_F[1],
    );
    println!(
        "Uwaga: dla tej historii C^4_2 jest zgodne z rzędem 4, ale kolejne błędy są poniżej rozdzielczości f64, więc nie da się go dalej potwierdzić w tej arytmetyce."
    );
    wypisz_historie(
        "g (pierwiastek podwójny), Newton, x0=0.0",
        |x| phi_newton(x, &g, &gp),
        0.0,
        eps_rzad,
        1.0,
    );
    wypisz_historie(
        "g (pierwiastek podwójny), wielopunktowa, x0=0.0",
        |x| phi_wielopunktowa(x, &g, &gp),
        0.0,
        eps_rzad,
        1.0,
    );

    println!("\nObliczenia zakończone. Uruchamiam okno wykresów...");
    pokaz(wykresy_f, wykresy_g)
}
