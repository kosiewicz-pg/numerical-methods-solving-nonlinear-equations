use eframe::egui;
use egui_plot::{Legend, Line, Plot, Points};

pub struct Panel {
    pub tytul: String,
    pub etykieta_y: String,
    pub logarytmiczna: bool,
    pub zakres_y: Option<(f64, f64)>,
    pub newton: Vec<[f64; 2]>,
    pub wielopunktowa: Vec<[f64; 2]>,
}

struct Wykres {
    panele_f: Vec<Panel>,
    panele_g: Vec<Panel>,
}

impl eframe::App for Wykres {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.columns(2, |kolumny| {
                let kolor_newton = egui::Color32::from_rgb(31, 119, 180);
                let kolor_wielo = egui::Color32::from_rgb(44, 160, 44);
                let grupy = [&self.panele_f, &self.panele_g];

                for (kolumna, panele) in kolumny.iter_mut().zip(grupy) {
                    for panel in panele {
                        kolumna.heading(&panel.tytul);
                        let id = format!("wykres-{}", panel.tytul);
                        let mut wykres = Plot::new(id)
                            .legend(Legend::default())
                            .x_axis_label("wartość startowa x0")
                            .y_axis_label(&panel.etykieta_y)
                            .height(300.0);

                        if panel.logarytmiczna {
                            wykres = wykres.y_axis_formatter(|mark, _| {
                                if (mark.value - mark.value.round()).abs() < 1e-6 {
                                    format!("1e{:.0}", mark.value)
                                } else {
                                    format!("{:.1}", mark.value)
                                }
                            });
                        }

                        if let Some((min, max)) = panel.zakres_y {
                            wykres = wykres.include_y(min).include_y(max);
                        }

                        wykres.show(kolumna, |plot_ui| {
                            plot_ui.line(
                                Line::new("Newton", panel.newton.clone()).color(kolor_newton),
                            );
                            plot_ui.points(
                                Points::new("Newton", panel.newton.clone())
                                    .color(kolor_newton)
                                    .radius(4.0),
                            );
                            plot_ui.line(
                                Line::new("wielopunktowa", panel.wielopunktowa.clone())
                                    .color(kolor_wielo),
                            );
                            plot_ui.points(
                                Points::new("wielopunktowa", panel.wielopunktowa.clone())
                                    .color(kolor_wielo)
                                    .radius(4.0),
                            );
                        });
                    }
                }
            });
        });
    }
}

pub fn pokaz(panele_f: Vec<Panel>, panele_g: Vec<Panel>) -> eframe::Result {
    let opcje = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1300.0, 800.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Porównanie metod dla eps = 1e-8",
        opcje,
        Box::new(move |_cc| Ok(Box::new(Wykres { panele_f, panele_g }))),
    )
}
