#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const APP_VERSION: &str = "0.1.3";
const BUILD_DATE: &str = "2026-12-14";

#[cfg(windows)]
use windows_sys::Win32::Foundation::HANDLE;
#[cfg(windows)]
use windows_sys::Win32::NetworkManagement::WiFi::{
    WLAN_CONNECTION_ATTRIBUTES, WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory,
    WlanGetAvailableNetworkList, WlanGetNetworkBssList, WlanOpenHandle, WlanQueryInterface,
    WlanScan, dot11_BSS_type_any, wlan_intf_opcode_current_connection,
};

#[derive(Clone, Debug, Default)]
struct Network {
    ssid: String,
    bssid: String,
    auth: String,
    signal: i32,
    channel: i32,
    band: Band,
    frequency: u32,
    quality: u32,
    secure: bool,
}

#[derive(Clone, Debug, Default)]
struct Adapter {
    name: String,
}

#[derive(Clone, Debug, Default)]
struct Connection {
    ssid: String,
    bssid: String,
    protocol: String,
    quality: u32,
    rx_rate: u32,
    tx_rate: u32,
}

#[derive(Clone, Debug, Default)]
struct ScanData {
    networks: Vec<Network>,
    adapters: Vec<Adapter>,
    connection: Option<Connection>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Band {
    #[default]
    Ghz24,
    Ghz5,
    Ghz6,
}
impl Band {
    fn label(self) -> &'static str {
        match self {
            Self::Ghz24 => "2.4 GHz",
            Self::Ghz5 => "5 GHz",
            Self::Ghz6 => "6 GHz",
        }
    }
    fn explanation(self) -> &'static str {
        match self {
            Self::Ghz24 => "Banda radio 2,4 GHz: non indica la generazione Wi‑Fi.",
            Self::Ghz5 => "Banda radio 5 GHz: può usare Wi‑Fi 5, Wi‑Fi 6 o Wi‑Fi 7.",
            Self::Ghz6 => "Banda radio 6 GHz: richiede un router Wi‑Fi 6E/7 compatibile.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    dark: bool,
    interval_secs: f32,
    show_names: bool,
    show_hidden: bool,
    show_unsecured: bool,
    sort_signal: bool,
    adapter_index: usize,
    time_graph: bool,
    show_network_count: bool,
    show_better_channel: bool,
    show_more_colors: bool,
    show_channel_frequencies: bool,
    show_encryption: bool,
    max_graph_seconds: f32,
    signal_upper: i32,
    signal_lower: i32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            dark: true,
            interval_secs: 5.0,
            show_names: true,
            show_hidden: true,
            show_unsecured: true,
            sort_signal: true,
            adapter_index: 0,
            time_graph: true,
            show_network_count: true,
            show_better_channel: true,
            show_more_colors: true,
            show_channel_frequencies: true,
            show_encryption: true,
            max_graph_seconds: 300.0,
            signal_upper: -30,
            signal_lower: -100,
        }
    }
}

struct WifiAnalyzer {
    networks: Vec<Network>,
    adapters: Vec<Adapter>,
    connection: Option<Connection>,
    band: Band,
    history: Vec<(f64, i32)>,
    last_scan: Instant,
    status: String,
    settings: Settings,
    show_settings: bool,
    show_details: bool,
    selected: Option<usize>,
    query: String,
    started: Instant,
}

impl WifiAnalyzer {
    fn scan(&mut self) {
        self.status = "Scansione WLAN in corso…".into();
        let mut scan_succeeded = false;
        match scan_native(self.settings.adapter_index) {
            Ok(data) => {
                self.networks = data.networks;
                self.adapters = data.adapters;
                self.connection = data.connection;
                self.status = format!("{} reti rilevate · aggiornato adesso", self.networks.len());
                scan_succeeded = true;
            }
            Err(error) => self.status = error,
        }
        if scan_succeeded {
            let strongest = self
                .networks
                .iter()
                .filter(|n| n.band == self.band)
                .map(|n| n.signal)
                .max()
                .unwrap_or(-100);
            self.history
                .push((self.started.elapsed().as_secs_f64(), strongest));
            let now = self.started.elapsed().as_secs_f64();
            self.history
                .retain(|(time, _)| now - *time <= self.settings.max_graph_seconds as f64);
            if self.history.len() > 240 {
                self.history.remove(0);
            }
        }
        self.last_scan = Instant::now();
    }
    fn visible(&self) -> Vec<(usize, &Network)> {
        let query = self.query.to_lowercase();
        let mut result: Vec<_> = self
            .networks
            .iter()
            .enumerate()
            .filter(|(_, n)| n.band == self.band)
            .filter(|(_, n)| self.settings.show_hidden || !n.ssid.is_empty())
            .filter(|(_, n)| self.settings.show_unsecured || n.secure)
            .filter(|(_, n)| {
                query.is_empty()
                    || n.ssid.to_lowercase().contains(&query)
                    || n.bssid.to_lowercase().contains(&query)
            })
            .collect();
        if self.settings.sort_signal {
            result.sort_by_key(|(_, n)| -n.signal);
        }
        result
    }
}

impl Default for WifiAnalyzer {
    fn default() -> Self {
        let mut app = Self {
            networks: Vec::new(),
            adapters: Vec::new(),
            connection: None,
            band: Band::Ghz24,
            history: Vec::new(),
            last_scan: Instant::now() - Duration::from_secs(10),
            status: "Pronto".into(),
            settings: Settings::default(),
            show_settings: false,
            show_details: false,
            selected: None,
            query: String::new(),
            started: Instant::now(),
        };
        app.scan();
        app
    }
}

impl eframe::App for WifiAnalyzer {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "settings", &self.settings);
    }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_scan.elapsed().as_secs_f32() >= self.settings.interval_secs {
            self.scan();
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        let bg = if self.settings.dark {
            Color32::from_rgb(25, 27, 31)
        } else {
            Color32::from_rgb(246, 247, 249)
        };
        let panel = if self.settings.dark {
            Color32::from_rgb(35, 38, 44)
        } else {
            Color32::WHITE
        };
        let text = if self.settings.dark {
            Color32::from_rgb(235, 238, 242)
        } else {
            Color32::from_rgb(32, 35, 40)
        };
        let accent = Color32::from_rgb(55, 145, 225);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(bg).inner_margin(18.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("WiFi Analyzer").color(text).size(25.0));
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new(format!("v{APP_VERSION} · {BUILD_DATE}"))
                            .small()
                            .color(Color32::GRAY),
                    );
                    ui.label(egui::RichText::new(self.status.clone()).color(Color32::GRAY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("⚙ Impostazioni").clicked() {
                            self.show_settings = !self.show_settings;
                        }
                        if ui.button("↻ Scansiona").clicked() {
                            self.scan();
                        }
                    });
                });
                if let Some(connection) = &self.connection {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Connesso").strong().color(text));
                            ui.label(&connection.ssid);
                            ui.label(
                                egui::RichText::new(&connection.protocol)
                                    .strong()
                                    .color(accent),
                            );
                            ui.label(format!(
                                "{}% · RX {} Mbps · TX {} Mbps",
                                connection.quality,
                                connection.rx_rate / 1000,
                                connection.tx_rate / 1000
                            ));
                            ui.label(
                                egui::RichText::new(format!("BSSID {}", connection.bssid))
                                    .small()
                                    .color(Color32::GRAY),
                            );
                        });
                    });
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    for b in [Band::Ghz24, Band::Ghz5, Band::Ghz6] {
                        if ui.selectable_label(self.band == b, b.label()).on_hover_text(b.explanation()).clicked() {
                            self.band = b;
                        }
                    }
                    ui.separator();
                    ui.label("Filtro:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("SSID o BSSID")
                            .desired_width(170.0),
                    );
                    if self.settings.show_network_count {
                        ui.label(format!("{} visibili", self.visible().len()));
                    }
                });
                let protocol = self.connection.as_ref().map(|c| c.protocol.as_str()).unwrap_or("non rilevato");
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(format!("Protocollo: {protocol}")).strong().color(accent));
                    ui.label(egui::RichText::new(format!("· Banda analizzata: {}", self.band.label())).color(text));
                    ui.label(egui::RichText::new("· Wi‑Fi 6 non significa automaticamente 6 GHz: per 6 GHz serve Wi‑Fi 6E o Wi‑Fi 7.").small().color(Color32::GRAY));
                });
                ui.add_space(12.0);
                let band_values: Vec<i32> =
                    self.visible().into_iter().map(|(_, n)| n.signal).collect();
                let count = band_values.len();
                let strongest = band_values.iter().max().copied().unwrap_or(-100);
                let weakest = band_values.iter().min().copied().unwrap_or(-100);
                let average = if count == 0 {
                    -100
                } else {
                    band_values.iter().sum::<i32>() / count as i32
                };
                ui.horizontal(|ui| {
                    metric_card(ui, "Reti", &count.to_string(), text, panel);
                    metric_card(
                        ui,
                        "Massimo",
                        &format!("{strongest} dBm"),
                        signal_color(strongest),
                        panel,
                    );
                    metric_card(
                        ui,
                        "Media",
                        &format!("{average} dBm"),
                        signal_color(average),
                        panel,
                    );
                    metric_card(
                        ui,
                        "Minimo",
                        &format!("{weakest} dBm"),
                        signal_color(weakest),
                        panel,
                    );
                });
                ui.add_space(10.0);
                ui.columns(2, |cols| {
                    cols[0].group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("Reti vicine · {}", self.band.label()))
                                    .strong()
                                    .color(text),
                            );
                            if ui.button("Dettagli").clicked() {
                                self.show_details = true;
                            }
                        });
                        ui.add_space(6.0);
                        let clicked = egui::ScrollArea::vertical()
                            .max_height(510.0)
                            .show(ui, |ui| {
                                let visible = self.visible();
                                visible.into_iter().find_map(|(index, n)| {
                                    network_row(
                                        ui,
                                        n,
                                        panel,
                                        text,
                                        accent,
                                        self.settings.show_names,
                                        self.settings.show_encryption,
                                    )
                                    .clicked()
                                    .then_some(index)
                                })
                            })
                            .inner;
                        if let Some(index) = clicked {
                            self.selected = Some(index);
                            self.show_details = true;
                        }
                        if self.visible().is_empty() {
                            ui.label("Nessuna rete rilevata su questa banda o filtro.");
                        }
                    });
                    cols[1].group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(if self.settings.time_graph {
                                    "Segnale nel tempo"
                                } else {
                                    "Grafico momentaneo"
                                })
                                .strong()
                                .color(text),
                            );
                            if ui
                                .selectable_label(!self.settings.time_graph, "Momentaneo")
                                .clicked()
                            {
                                self.settings.time_graph = false;
                            }
                            if ui
                                .selectable_label(self.settings.time_graph, "Nel tempo")
                                .clicked()
                            {
                                self.settings.time_graph = true;
                            }
                        });
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical()
                            .max_height(510.0)
                            .show(ui, |ui| {
                                if self.settings.time_graph {
                                    draw_history(
                                        ui,
                                        &self.history,
                                        accent,
                                        panel,
                                        self.settings.signal_lower,
                                        self.settings.signal_upper,
                                    );
                                }
                                ui.add_space(12.0);
                                ui.label(egui::RichText::new("Rating canali").strong().color(text));
                                let nets = self
                                    .visible()
                                    .into_iter()
                                    .map(|(_, n)| n)
                                    .collect::<Vec<_>>();
                                if self.settings.show_better_channel {
                                    channel_rating(ui, &nets, text, accent, self.band);
                                }
                                channel_heatmap(
                                    ui,
                                    &nets,
                                    self.band,
                                    accent,
                                    self.settings.show_more_colors,
                                    self.settings.show_channel_frequencies,
                                );
                            });
                    });
                });
            });
        if self.show_settings {
            egui::Window::new("Impostazioni")
                .open(&mut self.show_settings)
                .show(ctx, |ui| {
                    ui.checkbox(&mut self.settings.dark, "Tema scuro");
                    ui.checkbox(&mut self.settings.show_names, "Mostra nomi rete");
                    ui.checkbox(&mut self.settings.show_hidden, "Includi reti nascoste");
                    ui.checkbox(
                        &mut self.settings.show_unsecured,
                        "Mostra reti non protette",
                    );
                    ui.checkbox(&mut self.settings.sort_signal, "Ordina per segnale");
                    ui.checkbox(
                        &mut self.settings.show_network_count,
                        "Mostra conteggio reti",
                    );
                    ui.checkbox(
                        &mut self.settings.show_better_channel,
                        "Mostra canale migliore",
                    );
                    ui.checkbox(
                        &mut self.settings.show_more_colors,
                        "Usa più colori nei grafici",
                    );
                    ui.checkbox(
                        &mut self.settings.show_channel_frequencies,
                        "Mostra frequenze canale",
                    );
                    ui.checkbox(
                        &mut self.settings.show_encryption,
                        "Mostra sempre cifratura",
                    );
                    ui.checkbox(
                        &mut self.settings.time_graph,
                        "Grafico temporale predefinito",
                    );
                    if !self.adapters.is_empty() {
                        egui::ComboBox::from_label("Adattatore Wi-Fi")
                            .selected_text(
                                self.adapters
                                    .get(self.settings.adapter_index)
                                    .map(|a| a.name.as_str())
                                    .unwrap_or("Non selezionato"),
                            )
                            .show_ui(ui, |ui| {
                                for (index, adapter) in self.adapters.iter().enumerate() {
                                    ui.selectable_value(
                                        &mut self.settings.adapter_index,
                                        index,
                                        &adapter.name,
                                    );
                                }
                            });
                        ui.label("Dopo aver cambiato adattatore, premi Scansiona.");
                    }
                    ui.add(
                        egui::Slider::new(&mut self.settings.interval_secs, 2.0..=30.0)
                            .text("Intervallo scansione (s)"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.settings.max_graph_seconds, 30.0..=900.0)
                            .text("Durata grafico (s)"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.settings.signal_lower, -120..=-60)
                            .text("Limite inferiore dBm"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.settings.signal_upper, -60..=-10)
                            .text("Limite superiore dBm"),
                    );
                    if ui.button("Ripristina impostazioni predefinite").clicked() {
                        self.settings = Settings::default();
                        ui.label("Impostazioni ripristinate.");
                    }
                });
        }
        if self.show_details {
            let selected = self.selected.and_then(|i| self.networks.get(i));
            egui::Window::new("Dettagli rete")
                .open(&mut self.show_details)
                .show(ctx, |ui| {
                    if let Some(n) = selected {
                        ui.heading(if n.ssid.is_empty() {
                            "Rete nascosta"
                        } else {
                            &n.ssid
                        });
                        ui.separator();
                        ui.label(format!("BSSID: {}", n.bssid));
                        ui.label(format!(
                            "Segnale: {} dBm · qualità {}%",
                            n.signal, n.quality
                        ));
                        ui.label(format!(
                            "Canale: {} · {} MHz · {}",
                            n.channel,
                            n.frequency,
                            n.band.label()
                        ));
                        ui.label(format!("Sicurezza: {}", n.auth));
                        ui.label(format!(
                            "Stato: {}",
                            if n.secure { "protetta" } else { "non protetta" }
                        ));
                    } else {
                        ui.label("Seleziona una rete per vedere i dettagli.");
                    }
                });
        }
    }
}

fn network_row(
    ui: &mut egui::Ui,
    n: &Network,
    panel: Color32,
    text: Color32,
    accent: Color32,
    show_names: bool,
    show_encryption: bool,
) -> egui::Response {
    let response =
        ui.allocate_response(Vec2::new(ui.available_width(), 88.0), egui::Sense::click());
    let rect = response.rect;
    ui.painter().rect_filled(rect, CornerRadius::same(7), panel);
    let strength = ((n.signal + 100) as f32 / 70.0).clamp(0.0, 1.0);
    ui.painter().rect_filled(
        Rect::from_min_size(
            rect.left_top() + Vec2::new(0.0, 77.0),
            Vec2::new(rect.width() * strength, 3.0),
        ),
        CornerRadius::ZERO,
        accent,
    );
    ui.painter().text(
        rect.left_top() + Vec2::new(12.0, 12.0),
        egui::Align2::LEFT_TOP,
        if !show_names || n.ssid.is_empty() {
            "Rete nascosta"
        } else {
            &n.ssid
        },
        egui::FontId::proportional(17.0),
        text,
    );
    let details = if show_encryption {
        format!("Canale {} · {} · {}", n.channel, n.auth, n.bssid)
    } else {
        format!("Canale {} · {}", n.channel, n.bssid)
    };
    ui.painter().text(
        rect.left_top() + Vec2::new(12.0, 42.0),
        egui::Align2::LEFT_TOP,
        details,
        egui::FontId::proportional(12.0),
        Color32::GRAY,
    );
    ui.painter().text(
        rect.right_top() + Vec2::new(-12.0, 14.0),
        egui::Align2::RIGHT_TOP,
        format!("{} dBm", n.signal),
        egui::FontId::proportional(18.0),
        signal_color(n.signal),
    );
    response
}
fn draw_history(
    ui: &mut egui::Ui,
    history: &[(f64, i32)],
    accent: Color32,
    panel: Color32,
    lower: i32,
    upper: i32,
) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 230.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(7), panel);
    if history.len() < 2 {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "In attesa dei dati…",
            egui::FontId::proportional(14.0),
            Color32::GRAY,
        );
        return;
    }
    let min = lower.min(upper - 1);
    let max = upper.max(min + 1);
    let points: Vec<Pos2> = history
        .iter()
        .enumerate()
        .map(|(i, (_, value))| {
            let x =
                rect.left() + 12.0 + (rect.width() - 24.0) * i as f32 / (history.len() - 1) as f32;
            let y = rect.bottom()
                - 12.0
                - (rect.height() - 24.0) * ((*value - min) as f32 / (max - min) as f32);
            Pos2::new(x, y)
        })
        .collect();
    ui.painter().line(points, Stroke::new(2.0_f32, accent));
}
fn channel_rating(
    ui: &mut egui::Ui,
    nets: &[&Network],
    text: Color32,
    accent: Color32,
    band: Band,
) {
    let mut scores = channel_scores(nets, band);
    scores.sort_by_key(|(_, score)| *score);
    let best = scores.first().map(|(channel, _)| *channel).unwrap_or(1);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("★ Canale consigliato: {best}"))
                .size(19.0)
                .color(accent),
        );
        ui.label(egui::RichText::new(format!("({} reti sulla banda)", nets.len())).color(text));
    });
    ui.label(
        egui::RichText::new("La stima considera numero e potenza delle reti sovrapposte.")
            .small()
            .color(Color32::GRAY),
    );
}

fn channel_scores(nets: &[&Network], band: Band) -> Vec<(i32, i32)> {
    let channels: Vec<i32> = match band {
        Band::Ghz24 => vec![1, 6, 11],
        Band::Ghz5 => (36..=165).step_by(4).collect(),
        Band::Ghz6 => (1..=233).step_by(4).collect(),
    };
    channels
        .iter()
        .map(|channel| {
            (
                *channel,
                nets.iter()
                    .filter(|n| {
                        (n.channel - *channel).abs() <= if band == Band::Ghz24 { 4 } else { 8 }
                    })
                    .map(|n| (n.signal + 100).max(1))
                    .sum(),
            )
        })
        .collect()
}

fn channel_heatmap(
    ui: &mut egui::Ui,
    nets: &[&Network],
    band: Band,
    accent: Color32,
    more_colors: bool,
    show_frequencies: bool,
) {
    let mut scores = channel_scores(nets, band);
    scores.sort_by_key(|(_, score)| -*score);
    let max_score = scores.first().map(|(_, score)| *score).unwrap_or(1).max(1) as f32;
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("Interferenza stimata per canale")
            .small()
            .color(Color32::GRAY),
    );
    for (channel, score) in scores
        .into_iter()
        .take(if band == Band::Ghz24 { 3 } else { 8 })
    {
        ui.horizontal(|ui| {
            let label = if show_frequencies {
                format!(
                    "Ch. {channel:>3} · {} MHz",
                    channel_frequency(channel, band)
                )
            } else {
                format!("Ch. {channel:>3}")
            };
            ui.label(label);
            ui.add(
                egui::ProgressBar::new(score as f32 / max_score)
                    .desired_width(150.0)
                    .fill(if more_colors { accent } else { Color32::GRAY })
                    .text(format!("{score}")),
            );
        });
    }
}
fn channel_frequency(channel: i32, band: Band) -> u32 {
    match band {
        Band::Ghz24 => {
            if channel == 14 {
                2484
            } else {
                (2407 + channel * 5) as u32
            }
        }
        Band::Ghz5 => (5000 + channel * 5) as u32,
        Band::Ghz6 => (5950 + channel * 5) as u32,
    }
}
fn signal_color(dbm: i32) -> Color32 {
    if dbm >= -55 {
        Color32::from_rgb(70, 190, 110)
    } else if dbm >= -70 {
        Color32::from_rgb(235, 190, 60)
    } else {
        Color32::from_rgb(225, 85, 75)
    }
}

fn metric_card(ui: &mut egui::Ui, label: &str, value: &str, color: Color32, panel: Color32) {
    let response = ui.allocate_response(Vec2::new(118.0, 52.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(response.rect, CornerRadius::same(7), panel);
    ui.painter().text(
        response.rect.left_top() + Vec2::new(10.0, 8.0),
        egui::Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(12.0),
        Color32::GRAY,
    );
    ui.painter().text(
        response.rect.left_bottom() + Vec2::new(10.0, -9.0),
        egui::Align2::LEFT_BOTTOM,
        value,
        egui::FontId::proportional(17.0),
        color,
    );
}

#[cfg(windows)]
fn scan_native(adapter_index: usize) -> Result<ScanData, String> {
    unsafe {
        let mut negotiated = 0u32;
        let mut handle: HANDLE = std::ptr::null_mut();
        let mut code = WlanOpenHandle(2, std::ptr::null(), &mut negotiated, &mut handle);
        if code != 0 {
            negotiated = 0;
            handle = std::ptr::null_mut();
            code = WlanOpenHandle(1, std::ptr::null(), &mut negotiated, &mut handle);
        }
        if code != 0 {
            return Err(format!(
                "WLAN: accesso al servizio negato o servizio non disponibile (codice {code})"
            ));
        }
        let mut interfaces_ptr = std::ptr::null_mut();
        let code = WlanEnumInterfaces(handle, std::ptr::null(), &mut interfaces_ptr);
        if code != 0 || interfaces_ptr.is_null() {
            WlanCloseHandle(handle, std::ptr::null());
            return Err(format!(
                "WLAN: nessun adattatore disponibile (codice {code})"
            ));
        }
        let interfaces = &*interfaces_ptr;
        if interfaces.dwNumberOfItems == 0 || adapter_index >= interfaces.dwNumberOfItems as usize {
            WlanFreeMemory(interfaces_ptr.cast());
            WlanCloseHandle(handle, std::ptr::null());
            return Err("WLAN: nessun adattatore Wi-Fi selezionabile".into());
        }
        let adapters = std::slice::from_raw_parts(
            interfaces.InterfaceInfo.as_ptr(),
            interfaces.dwNumberOfItems as usize,
        )
        .iter()
        .map(|interface| Adapter {
            name: utf16_string(&interface.strInterfaceDescription),
        })
        .collect::<Vec<_>>();
        let guid = interfaces.InterfaceInfo[adapter_index].InterfaceGuid;
        let _ = WlanScan(
            handle,
            &guid,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
        );
        std::thread::sleep(Duration::from_millis(700));
        let mut available_ptr = std::ptr::null_mut();
        let _ = WlanGetAvailableNetworkList(handle, &guid, 0, std::ptr::null(), &mut available_ptr);
        let available = if available_ptr.is_null() {
            Vec::new()
        } else {
            let list = &*available_ptr;
            std::slice::from_raw_parts(list.Network.as_ptr(), list.dwNumberOfItems as usize)
                .to_vec()
        };
        let mut bss_ptr = std::ptr::null_mut();
        let code = WlanGetNetworkBssList(
            handle,
            &guid,
            std::ptr::null(),
            dot11_BSS_type_any,
            0,
            std::ptr::null(),
            &mut bss_ptr,
        );
        if code != 0 || bss_ptr.is_null() {
            WlanFreeMemory(available_ptr.cast());
            WlanFreeMemory(interfaces_ptr.cast());
            WlanCloseHandle(handle, std::ptr::null());
            return Err(format!("WLAN: impossibile leggere le reti (codice {code})"));
        }
        let list = &*bss_ptr;
        let entries =
            std::slice::from_raw_parts(list.wlanBssEntries.as_ptr(), list.dwNumberOfItems as usize);
        let mut networks = Vec::with_capacity(entries.len());
        for entry in entries {
            let len = (entry.dot11Ssid.uSSIDLength as usize).min(entry.dot11Ssid.ucSSID.len());
            let ssid = String::from_utf8_lossy(&entry.dot11Ssid.ucSSID[..len])
                .trim()
                .to_string();
            // WlanGetNetworkBssList reports ulChCenterFrequency in kHz.
            // Normalize to MHz before deriving band and channel.
            let frequency = normalize_frequency(entry.ulChCenterFrequency);
            let (channel, band) = channel_from_frequency(frequency);
            let bssid = entry
                .dot11Bssid
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(":");
            let (auth, secure) = available
                .iter()
                .find(|n| ssid_bytes(&n.dot11Ssid) == ssid.as_bytes())
                .map(|n| {
                    (
                        auth_label(n.dot11DefaultAuthAlgorithm, n.dot11DefaultCipherAlgorithm),
                        n.bSecurityEnabled != 0,
                    )
                })
                .unwrap_or(("Wi-Fi".into(), true));
            networks.push(Network {
                ssid,
                bssid,
                auth,
                signal: entry.lRssi,
                channel,
                band,
                frequency,
                quality: entry.uLinkQuality,
                secure,
            });
        }
        let connection = current_connection(handle, &guid);
        WlanFreeMemory(bss_ptr.cast());
        WlanFreeMemory(available_ptr.cast());
        WlanFreeMemory(interfaces_ptr.cast());
        WlanCloseHandle(handle, std::ptr::null());
        Ok(ScanData {
            networks,
            adapters,
            connection,
        })
    }
}
#[cfg(windows)]
fn current_connection(handle: HANDLE, guid: &windows_sys::core::GUID) -> Option<Connection> {
    unsafe {
        let mut size = 0u32;
        let mut data = std::ptr::null_mut();
        let mut value_type = 0;
        let code = WlanQueryInterface(
            handle,
            guid,
            wlan_intf_opcode_current_connection,
            std::ptr::null(),
            &mut size,
            &mut data,
            &mut value_type,
        );
        if code != 0
            || data.is_null()
            || size < std::mem::size_of::<WLAN_CONNECTION_ATTRIBUTES>() as u32
        {
            return None;
        }
        let attrs = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
        let ssid = ssid_bytes(&attrs.wlanAssociationAttributes.dot11Ssid);
        let bssid = attrs
            .wlanAssociationAttributes
            .dot11Bssid
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(":");
        let result = Connection {
            ssid: String::from_utf8_lossy(ssid).into_owned(),
            bssid,
            protocol: match attrs.wlanAssociationAttributes.dot11PhyType {
                windows_sys::Win32::NetworkManagement::WiFi::dot11_phy_type_he => {
                    "Wi‑Fi 6 (802.11ax)".into()
                }
                windows_sys::Win32::NetworkManagement::WiFi::dot11_phy_type_eht => {
                    "Wi‑Fi 7 (802.11be)".into()
                }
                windows_sys::Win32::NetworkManagement::WiFi::dot11_phy_type_vht => {
                    "Wi‑Fi 5 (802.11ac)".into()
                }
                windows_sys::Win32::NetworkManagement::WiFi::dot11_phy_type_ht => {
                    "Wi‑Fi 4 (802.11n)".into()
                }
                _ => "Wi‑Fi".into(),
            },
            quality: attrs.wlanAssociationAttributes.wlanSignalQuality,
            rx_rate: attrs.wlanAssociationAttributes.ulRxRate,
            tx_rate: attrs.wlanAssociationAttributes.ulTxRate,
        };
        WlanFreeMemory(data.cast());
        Some(result)
    }
}
#[cfg(windows)]
fn utf16_string(value: &[u16]) -> String {
    let end = value.iter().position(|v| *v == 0).unwrap_or(value.len());
    String::from_utf16_lossy(&value[..end])
}
#[cfg(windows)]
fn ssid_bytes(ssid: &windows_sys::Win32::NetworkManagement::WiFi::DOT11_SSID) -> &[u8] {
    let len = (ssid.uSSIDLength as usize).min(ssid.ucSSID.len());
    &ssid.ucSSID[..len]
}
#[cfg(windows)]
fn auth_label<T: std::fmt::Debug, U: std::fmt::Debug>(auth: T, cipher: U) -> String {
    format!("{:?} / {:?}", auth, cipher)
        .replace("DOT11_AUTH_ALGO_", "")
        .replace("DOT11_CIPHER_ALGO_", "")
}
#[cfg(windows)]
fn channel_from_frequency(frequency: u32) -> (i32, Band) {
    if (2400..=2500).contains(&frequency) {
        (((frequency as i32 - 2407) / 5).max(0), Band::Ghz24)
    } else if (4900..=5900).contains(&frequency) {
        (((frequency as i32 - 5000) / 5).max(0), Band::Ghz5)
    } else if (5900..=7200).contains(&frequency) {
        (((frequency as i32 - 5950) / 5).max(0), Band::Ghz6)
    } else {
        (0, Band::Ghz5)
    }
}
#[cfg(windows)]
fn normalize_frequency(frequency: u32) -> u32 {
    if frequency > 10_000 {
        frequency / 1_000
    } else {
        frequency
    }
}
#[cfg(not(windows))]
fn scan_native(_: usize) -> Result<ScanData, String> {
    Err("La scansione WLAN nativa è disponibile solo su Windows".into())
}

fn main() -> eframe::Result {
    eframe::run_native(
        "WiFi Analyzer Rust",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_app_id("wifi-analyzer-rust-v0.1.2")
                .with_inner_size([1100.0, 720.0])
                .with_min_inner_size([900.0, 600.0])
                .with_resizable(true),
            ..Default::default()
        },
        Box::new(|cc| {
            let settings = cc
                .storage
                .and_then(|s| eframe::get_value::<Settings>(s, "settings"))
                .unwrap_or_default();
            let mut style = (*cc.egui_ctx.style()).clone();
            style.visuals.dark_mode = settings.dark;
            cc.egui_ctx.set_style(style);
            Ok(Box::new(WifiAnalyzer {
                settings,
                ..Default::default()
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtro_per_ssid_e_bssid() {
        let app = WifiAnalyzer {
            networks: vec![Network {
                ssid: "Casa".into(),
                bssid: "AA:BB".into(),
                band: Band::Ghz24,
                ..Default::default()
            }],
            query: "aa:bb".into(),
            ..Default::default()
        };
        assert_eq!(app.visible().len(), 1);
    }

    #[test]
    fn segnale_forte_prima_del_debole() {
        let app = WifiAnalyzer {
            networks: vec![
                Network {
                    ssid: "Debole".into(),
                    signal: -80,
                    band: Band::Ghz24,
                    ..Default::default()
                },
                Network {
                    ssid: "Forte".into(),
                    signal: -45,
                    band: Band::Ghz24,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(app.visible()[0].1.ssid, "Forte");
    }

    #[cfg(windows)]
    #[test]
    fn frequenze_wlan_in_khz_diventano_canali_corretti() {
        assert_eq!(normalize_frequency(2_437_000), 2_437);
        assert_eq!(normalize_frequency(5_200_000), 5_200);
        assert_eq!(normalize_frequency(5_955_000), 5_955);
        assert_eq!(channel_from_frequency(2_437), (6, Band::Ghz24));
        assert_eq!(channel_from_frequency(5_200), (40, Band::Ghz5));
        assert_eq!(channel_from_frequency(5_955), (1, Band::Ghz6));
    }
}
