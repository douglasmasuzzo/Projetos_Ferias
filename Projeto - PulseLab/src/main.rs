mod app;
mod collectors;
mod database;
mod models;
mod repositories;
mod services;
mod ui;

use eframe::egui;
use services::history::HistoryService;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PulseLab")
            .with_inner_size([860.0, 640.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    // Conexão responsável pela persistência.
    let telemetry_connection = database::connection::open_database()?;

    println!("SQLITE: CONEXÃO DE ESCRITA ESTABELECIDA");

    database::schema::initialize_schema(&telemetry_connection)?;

    println!("SQLITE: SCHEMA INICIALIZADO COM SUCESSO");

    // Conexão independente para consultas históricas.
    let history_connection = database::connection::open_database()?;

    println!("SQLITE: CONEXÃO DE LEITURA ESTABELECIDA");

    // Verificação inicial do histórico.
    let history_service = HistoryService;

    if let Some(latest) = history_service.get_recent(&history_connection, 1)?.first() {
        println!(
            "Último snapshot persistido: CPU {:.2}%, RAM {:.2}%",
            latest.data.cpu_usage, latest.data.memory_usage
        );
    }

    eframe::run_native(
        "PulseLab",
        options,
        Box::new(move |cc| {
            Ok(Box::new(app::PulseLabApp::new(
                cc,
                telemetry_connection,
                history_connection,
            )))
        }),
    )?;

    Ok(())
}
