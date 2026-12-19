mod funkcje;
mod metody;
mod tabela;
mod wykres;

use funkcje::*;
use metody::{historia, iteruj, phi_newton, phi_wielopunktowa};
use tabela::{naglowek, wiersz};
use wykres::{Panel, pokaz, punkty_bledu};

fn main() -> eframe::Result {
    // kilka tolerancji (A, C) i kilka punktów startowych (B, D)
    let tolerancje = [1e-4, 1e-8, 1e-12, 1e-14];

    println!("Równanie f(x) = 5^x - x - 3");
    naglowek();
    for eps in tolerancje {
        for x0 in [1.5, -2.0, 3.0] {
            wiersz(
                "f",
                "Newton",
                x0,
                eps,
                iteruj(phi_newton, &f, &fp, x0, eps, 100),
                &PIERW_F,
            );
            wiersz(
                "f",
                "wielopunktowa",
                x0,
                eps,
                iteruj(phi_wielopunktowa, &f, &fp, x0, eps, 100),
                &PIERW_F,
            );
        }
    }

    println!();
    println!("Równanie g(x) = (x-1)^2 (x-2)");
    naglowek();
    for eps in tolerancje {
        for x0 in [0.0, 1.3, 3.0] {
            wiersz(
                "g",
                "Newton",
                x0,
                eps,
                iteruj(phi_newton, &g, &gp, x0, eps, 100),
                &PIERW_G,
            );
            wiersz(
                "g",
                "wielopunktowa",
                x0,
                eps,
                iteruj(phi_wielopunktowa, &g, &gp, x0, eps, 100),
                &PIERW_G,
            );
        }
    }

    // wykresy błędu w kolejnych iteracjach
    let eps = 1e-14;
    let panel_f = Panel {
        tytul: "f(x) = 5^x - x - 3, x0 = 3".to_string(),
        newton: punkty_bledu(&historia(phi_newton, &f, &fp, 3.0, eps, 100), &PIERW_F),
        wielopunktowa: punkty_bledu(
            &historia(phi_wielopunktowa, &f, &fp, 3.0, eps, 100),
            &PIERW_F,
        ),
    };
    let panel_g = Panel {
        tytul: "g(x) = (x-1)^2 (x-2), x0 = 0 (pierwiastek podwójny)".to_string(),
        newton: punkty_bledu(&historia(phi_newton, &g, &gp, 0.0, eps, 100), &PIERW_G),
        wielopunktowa: punkty_bledu(
            &historia(phi_wielopunktowa, &g, &gp, 0.0, eps, 100),
            &PIERW_G,
        ),
    };
    pokaz(vec![panel_f, panel_g])
}
