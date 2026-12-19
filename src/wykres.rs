use eframe::egui;
use egui_plot::{Legend, Line, Plot, Points};

use crate::metody::{error, najblizszy_pierwiastek};

//zamienia przybliżenia na punkty wykresu [k, log10(błąd)]
pub fn punkty_bledu(xs: &[f64], pierwiastki: &[f64]) -> Vec<[f64; 2]> {
    xs.iter()
        .enumerate()
        .map(|(i, &x)| (i + 1, error(x, najblizszy_pierwiastek(x, pierwiastki))))
        .filter(|&(_, e)| e > 0.0) // log10(0) = -inf, nie da się narysować
        .map(|(k, e)| [k as f64, e.log10()])
        .collect()
}

//dane jednego wykresu: tytuł i punkty obu metod
pub struct Panel {
    pub tytul: String,
    pub newton: Vec<[f64; 2]>,
    pub wielopunktowa: Vec<[f64; 2]>,
}

struct Wykres {
    panele: Vec<Panel>,
}

impl eframe::App for Wykres {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            // jedna kolumna na każdy wykres, obok siebie
            ui.columns(self.panele.len(), |kolumny| {
                for (i, (ui, panel)) in kolumny.iter_mut().zip(&self.panele).enumerate() {
                    ui.heading(&panel.tytul);
                    Plot::new(format!("blad{i}")) // każdy wykres musi mieć inne id
                        .legend(Legend::default())
                        .x_axis_label("iteracja k")
                        .y_axis_label("błąd względny")
                        .y_axis_formatter(|mark, _| format!("1e{}", mark.value))
                        .show(ui, |plot_ui| {
                            plot_ui.line(Line::new("Newton", panel.newton.clone()));
                            plot_ui.points(Points::new("Newton", panel.newton.clone()).radius(4.0));
                            plot_ui.line(Line::new("wielopunktowa", panel.wielopunktowa.clone()));
                            plot_ui.points(
                                Points::new("wielopunktowa", panel.wielopunktowa.clone())
                                    .radius(4.0),
                            );
                        });
                }
            });
        });
    }
}

//otwiera okno z wykresami błędu obu metod
pub fn pokaz(panele: Vec<Panel>) -> eframe::Result {
    let opcje = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1300.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Wykres",
        opcje,
        Box::new(move |_cc| Ok(Box::new(Wykres { panele }))),
    )
}
