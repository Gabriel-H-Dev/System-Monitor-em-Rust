#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use render::MonitorApp;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use sysinfo::{Disks, Networks, System};
use std::thread;
use std::time::Duration;

mod render;

fn main() -> eframe::Result<()> {
    let mut sys = System::new_all();
    sys.refresh_all();

    let num_cpus = sys.cpus().len();
    let nome_cpu = sys.cpus().first()
        .map(|cpu| cpu.brand().to_string())
        .unwrap_or_else(|| "Processador Desconhecido".to_string());

    let total_ram = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;

    let gpu_final = {
        let output = std::process::Command::new("powershell")
            .args(&["-Command", "Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Caption"])
            .creation_flags(0x08000000)
            .output();
        match output {
            Ok(out) => {
                let texto = String::from_utf8_lossy(&out.stdout);
                let linhas: Vec<String> = texto.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                linhas.iter().find(|l| l.to_uppercase().contains("NVIDIA")).cloned()
                    .or_else(|| linhas.first().cloned())
                    .unwrap_or_else(|| "GPU não identificada".to_string())
            }
            Err(_) => "GPU não identificada".to_string(),
        }
    };

    let gpu_shared_value = Arc::new(Mutex::new(0.0f32));
    let gpu_thread_ptr = Arc::clone(&gpu_shared_value);

    thread::spawn(move || {
        loop {
            let output = std::process::Command::new("powershell")
                .args(&["-Command", "$sample = Get-Counter '\\GPU Engine(*)\\Utilization Percentage' -ErrorAction SilentlyContinue; if($sample){ $val = ($sample.CounterSamples.CookedValue | Measure-Object -Sum).Sum; if($val -gt 100){ 100 } else { $val } } else { 0 }"])
                .creation_flags(0x08000000)
                .output();
            if let Ok(out) = output {
                let texto = String::from_utf8_lossy(&out.stdout).trim().replace(',', ".");
                if let Ok(val) = texto.parse::<f32>() {
                    if let Ok(mut lock) = gpu_thread_ptr.lock() { *lock = val; }
                }
            }
            thread::sleep(Duration::from_millis(800));
        }
    });

    let app = MonitorApp {
        sys,
        disks: Disks::new_with_refreshed_list(),
        networks: Networks::new_with_refreshed_list(),
        nome_cpu,
        ram_total_gb: total_ram,
        last_update: std::time::Instant::now(),
        cpu_display: 0.0,
        cpu_history: VecDeque::with_capacity(60),
        cpu_cores_display: vec![0.0; num_cpus],
        gpu_nome: gpu_final,
        gpu_usage: 0.0,
        gpu_history: VecDeque::with_capacity(60),
        gpu_shared_ptr: gpu_shared_value,
        is_testing: Arc::new(Mutex::new(false)),
        speed_results: Arc::new(Mutex::new(None)),
    };

    let mut options = eframe::NativeOptions::default();
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/monitor_icon.ico")) {
        options.viewport.icon = Some(Arc::new(icon));
    }

    eframe::run_native("System Monitor", options, Box::new(|_cc| Box::new(app)))
}