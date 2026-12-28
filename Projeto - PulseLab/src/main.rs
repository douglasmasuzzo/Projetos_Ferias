// mod collectors;
// mod models;

// use std::thread;
// use sysinfo::{System, MINIMUM_CPU_UPDATE_INTERVAL};

// use models::metrics::SystemSnapshot;

// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let mut system = System::new_all()?;

//     // Primeira coleta para inicializar as métricas da CPU.
//     system.refresh_cpu_usage();

//     // Aguarda o intervalo mínimo necessário para a medição.
//     thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);

//     // Atualiza as informações do sistema.
//     system.refresh_cpu_usage();
//     system.refresh_memory();

//     // Constrói a fotografia do sistema.
//     let snapshot = SystemSnapshot {
//         cpu: collectors::cpu::collect(&system),
//         memory: collectors::memory::collect(&system),
//     };

//     display_snapshot(&snapshot);

//     Ok(())
// }

// fn display_snapshot(snapshot: &SystemSnapshot) {
//     const GIB: f64 = 1_073_741_824.0;

//     println!("=== PulseLab v0.1.0 ===");

//     println!("CPU: {:.2}%", snapshot.cpu.usage_percent);
//     println!("Núcleos lógicos: {}", snapshot.cpu.logical_cores);

//     if snapshot.memory.total_bytes > 0 {
//         println!(
//             "RAM total: {:.2} GiB",
//             snapshot.memory.total_bytes as f64 / GIB
//         );

//         println!(
//             "RAM utilizada: {:.2} GiB",
//             snapshot.memory.used_bytes as f64 / GIB
//         );

//         println!(
//             "Uso da RAM: {:.2}%",
//             snapshot.memory.usage_percent
//         );
//     } else {
//         println!("Memória indisponível");
//     }
// }

mod app;
mod collectors;
mod database;
mod models;
mod repositories;
mod services;
mod ui;
//
use eframe::egui;
//
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PulseLab")
            .with_inner_size([860.0, 640.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    //
    eframe::run_native(
        "PulseLab",
        options,
        Box::new(|cc| Ok(Box::new(app::PulseLabApp::new(cc)))),
    )
}
