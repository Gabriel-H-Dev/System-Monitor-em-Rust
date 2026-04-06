use eframe::egui;
use egui_plot::{HLine, Line, Plot, PlotPoint, PlotPoints, Text};
use std::collections::VecDeque;
use std::io::Read;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub struct MonitorApp {
    pub sys: sysinfo::System,
    pub disks: sysinfo::Disks,
    pub networks: sysinfo::Networks,
    pub cpu_history: VecDeque<f64>,
    pub gpu_history: VecDeque<f64>,
    pub cpu_cores_display: Vec<f32>,
    pub nome_cpu: String,
    pub ram_total_gb: f64,
    pub last_update: std::time::Instant,
    pub cpu_display: f32,
    pub gpu_nome: String,
    pub gpu_usage: f32,
    pub gpu_shared_ptr: Arc<Mutex<f32>>,
    pub is_testing: Arc<Mutex<bool>>,
    pub speed_results: Arc<Mutex<Option<(f32, f32)>>>,
}

impl eframe::App for MonitorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.networks.refresh();

        if self.last_update.elapsed().as_millis() > 500 {
            self.sys.refresh_cpu();
            self.sys.refresh_memory();
            self.disks.refresh_list();
            if let Ok(val) = self.gpu_shared_ptr.lock() {
                self.gpu_usage = *val;
                self.gpu_history.push_back(*val as f64);
                if self.gpu_history.len() > 60 {
                    self.gpu_history.pop_front();
                }
            }
            let usage = self.sys.global_cpu_info().cpu_usage() as f64;
            self.cpu_display = usage as f32;
            self.cpu_history.push_back(usage);
            if self.cpu_history.len() > 60 {
                self.cpu_history.pop_front();
            }
            self.cpu_cores_display = self.sys.cpus().iter().map(|c| c.cpu_usage()).collect();
            self.last_update = std::time::Instant::now();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(format!("MONITORANDO: {}", self.nome_cpu));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::widgets::global_dark_light_mode_buttons(ui);
                });
            });
            ui.separator();

            let usada_gb = self.sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
            ui.label(format!(
                "CPU: {:.2}% | RAM: {:.2} / {:.2} GB",
                self.cpu_display, usada_gb, self.ram_total_gb
            ));

            let cpu_points: PlotPoints = self.cpu_history.iter().enumerate()
                .map(|(i, &val)| [i as f64, val]).collect();
            
            let cpu_line = Line::new(cpu_points)
                .fill(0.0)
                .width(2.0)
                .color(egui::Color32::from_rgb(200, 100, 100));

            Plot::new("cpu_plot")
                .view_aspect(4.0)
                .include_y(0.0)
                .include_y(100.0)
                .show_axes([false, false])
                .show_grid(false)
                .set_margin_fraction(egui::vec2(0.10, 0.10))
                .label_formatter(|_, val| format!("Uso de CPU: {:.1}%", val.y))
                .show(ui, |plot_ui| {
                    plot_ui.hline(HLine::new(100.0).color(egui::Color32::from_gray(60)));
                    plot_ui.hline(HLine::new(0.0).color(egui::Color32::from_gray(60)));
                    plot_ui.text(Text::new(PlotPoint::from([0.0, 100.0]), "100%").anchor(egui::Align2::LEFT_BOTTOM));
                    plot_ui.text(Text::new(PlotPoint::from([0.0, 0.0]), "0%").anchor(egui::Align2::LEFT_TOP));
                    plot_ui.line(cpu_line);
                });
            ui.separator();

            egui::collapsing_header::CollapsingHeader::new("Cores Individuais")
                .id_source("cores_header")
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
                        egui::Grid::new("cpu_grid").striped(true).show(ui, |ui| {
                            for (i, &usage) in self.cpu_cores_display.iter().enumerate() {
                                ui.label(format!("Core {}: {:.1}%", i + 1, usage));
                                if (i + 1) % 4 == 0 { ui.end_row(); }
                            }
                        });
                    });
                });
            ui.separator();

            let gpu_label = format!("GPU: {} | Uso: {:.1}%", self.gpu_nome, self.gpu_usage);
            egui::collapsing_header::CollapsingHeader::new(gpu_label)
                .id_source("gpu_collapsing_header")
                .show(ui, |ui| {
                    let gpu_points: PlotPoints = self.gpu_history.iter().enumerate()
                        .map(|(i, &val)| [i as f64, val]).collect();
                    
                    let gpu_line = Line::new(gpu_points)
                        .fill(0.0)
                        .width(2.0)
                        .color(egui::Color32::from_rgb(200, 100, 100));

                    Plot::new("gpu_plot_clonado")
                        .view_aspect(4.0)
                        .include_y(0.0)
                        .include_y(100.0)
                        .show_axes([false, false])
                        .show_grid(false)
                        .set_margin_fraction(egui::vec2(0.10, 0.10))
                        .label_formatter(|_, val| format!("Uso de GPU: {:.1}%", val.y))
                        .show(ui, |plot_ui| {
                            plot_ui.hline(HLine::new(100.0).color(egui::Color32::from_gray(60)));
                            plot_ui.hline(HLine::new(0.0).color(egui::Color32::from_gray(60)));
                            plot_ui.text(Text::new(PlotPoint::from([0.0, 100.0]), "100%").anchor(egui::Align2::LEFT_BOTTOM));
                            plot_ui.text(Text::new(PlotPoint::from([0.0, 0.0]), "0%").anchor(egui::Align2::LEFT_TOP));
                            plot_ui.line(gpu_line);
                        });
                });
            ui.separator();

            ui.strong("Armazenamento:");
            for disk in &self.disks {
                let total = disk.total_space();
                let porc = (total - disk.available_space()) as f32 / total as f32;
                ui.horizontal(|ui| {
                    ui.label(format!("{:?}:", disk.mount_point()));
                    ui.add(egui::ProgressBar::new(porc).text(format!("{:.1} %", porc * 100.0)));
                });
            }
            ui.separator();

            egui::collapsing_header::CollapsingHeader::new("Monitor de Rede (Real-time)")
                .id_source("net_head")
                .show(ui, |ui| {
                    for (interface, data) in &self.networks {
                        if interface.contains("Loopback") { continue; }
                        let rx = data.received() as f32 / 1024.0;
                        let tx = data.transmitted() as f32 / 1024.0;
                        ui.group(|ui| {
                            ui.label(egui::RichText::new(format!("🌐 {}", interface)).strong());
                            ui.columns(2, |cols| {
                                cols[0].vertical_centered(|ui| {
                                    ui.label("Download");
                                    ui.label(egui::RichText::new(format!("{:.1} KB/s", rx)).color(egui::Color32::from_rgb(100, 255, 100)));
                                });
                                cols[1].vertical_centered(|ui| {
                                    ui.label("Upload");
                                    ui.label(egui::RichText::new(format!("{:.1} KB/s", tx)).color(egui::Color32::from_rgb(100, 200, 255)));
                                });
                            });
                        });
                    }
                });

            ui.separator();

            ui.vertical_centered(|ui| {
                let mut testing = self.is_testing.lock().unwrap();
                if *testing {
                    ui.add(egui::Spinner::new());
                    let res_temp = self.speed_results.lock().unwrap();
                    let status = if res_temp.is_none() { "Download..." } else if res_temp.as_ref().unwrap().1 == 0.0 { "Upload..." } else { "." };
                    ui.label(egui::RichText::new(status).strong().color(egui::Color32::YELLOW));
                } else {
                    if ui.button(egui::RichText::new("🚀 INICIAR TESTE DE VELOCIDADE").heading()).clicked() {
                        *testing = true;
                        let testing_ptr = Arc::clone(&self.is_testing);
                        let results_ptr = Arc::clone(&self.speed_results);
                        { *results_ptr.lock().unwrap() = None; }

                        std::thread::spawn(move || {
                            let client = reqwest::blocking::Client::builder()
                                .user_agent("Mozilla/5.0")
                                .danger_accept_invalid_certs(true)
                                .tcp_nodelay(true)
                                .timeout(std::time::Duration::from_secs(5))
                                .build().unwrap();

                            let servidores = vec![
                                "https://speed.cloudflare.com/__down?bytes=100000000",
                                "http://sp.pop-sp.rnp.br/speedtest/random4000x4000.jpg",
                                "http://faisca.ufsc.br/test_100MB.bin",
                                "http://mirror.uepg.br/archlinux/iso/latest/archlinux-x86_64.iso",
                                "http://linorg.usp.br/archlinux/iso/latest/archlinux-x86_64.iso",
                                "http://speedtest.newark.linode.com/100MB-newark.bin",
                                
                            ];

                            let mut best_url = servidores[0];
                            let mut min_ping = 9999;
                            for url in &servidores {
                                let agora = std::time::Instant::now();
                                if client.request(reqwest::Method::HEAD, *url).send().is_ok() {
                                    let p = agora.elapsed().as_millis();
                                    if p < min_ping { min_ping = p; best_url = url; }
                                }
                            }

                            let total_bytes_down = Arc::new(AtomicU64::new(0));
                            let start_down = std::time::Instant::now();
                            let mut handles = vec![];
                            for _ in 0..8 {
                                let t_bytes = Arc::clone(&total_bytes_down);
                                let cl = client.clone();
                                let url = best_url.to_string();
                                handles.push(std::thread::spawn(move || {
                                    if let Ok(mut resp) = cl.get(url).send() {
                                        let mut buf = [0u8; 32768];
                                        while let Ok(n) = resp.read(&mut buf) {
                                            if n == 0 || start_down.elapsed().as_secs() >= 10 { break; }
                                            t_bytes.fetch_add(n as u64, Ordering::Relaxed);
                                        }
                                    }
                                }));
                            }
                            for h in handles { let _ = h.join(); }
                            let down_mbps = (total_bytes_down.load(Ordering::Relaxed) as f32 * 8.0 / 1_000_000.0) / start_down.elapsed().as_secs_f32().max(1.0);

                            { *results_ptr.lock().unwrap() = Some((down_mbps, 0.0)); }

                            let total_bytes_up = Arc::new(AtomicU64::new(0));
                            let start_up = std::time::Instant::now();
                            let mut up_handles = vec![];
                            let dummy_data = vec![0u8; 1024 * 1024 * 2];
                            for _ in 0..2 {
                                let t_bytes = Arc::clone(&total_bytes_up);
                                let cl = client.clone();
                                let data = dummy_data.clone();
                                up_handles.push(std::thread::spawn(move || {
                                    while start_up.elapsed().as_secs() < 8 {
                                        if cl.post("https://speed.cloudflare.com/__up").body(data.clone()).send().is_ok() {
                                            t_bytes.fetch_add(data.len() as u64, Ordering::Relaxed);
                                        }
                                    }
                                }));
                            }
                            for h in up_handles { let _ = h.join(); }
                            let up_mbps = (total_bytes_up.load(Ordering::Relaxed) as f32 * 8.0 / 1_000_000.0) / start_up.elapsed().as_secs_f32().max(1.0);

                            { *results_ptr.lock().unwrap() = Some((down_mbps, up_mbps)); }
                            *testing_ptr.lock().unwrap() = false;
                        });
                    }
                }

                if let Some((down, up)) = *self.speed_results.lock().unwrap() {
                    ui.add_space(5.0);
                    ui.label(egui::RichText::new(format!("Download: {:.1} Mbps | Upload: {:.1} Mbps", down, up))
                        .strong().size(16.0).color(egui::Color32::LIGHT_GREEN));
                }
            });
        });

        ctx.request_repaint();
    }
}