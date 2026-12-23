mod system;

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Painter, Pos2, Shape, Stroke, Vec2,
};
use sysinfo::System;

const BG: Color32 = Color32::from_rgb(43, 16, 29);
const HEADER_BG: Color32 = Color32::from_rgb(61, 25, 38);
const TEXT: Color32 = Color32::from_rgb(255, 237, 220);
const MUTED: Color32 = Color32::from_rgb(208, 170, 157);
const ORANGE: Color32 = Color32::from_rgb(255, 146, 96);
const CPU_COLOR: Color32 = Color32::from_rgb(55, 205, 255);
const RAM_COLOR: Color32 = Color32::from_rgb(220, 48, 239);
const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

struct MonitorApp {
    sistema: System,
    cpu: system::cpu::InformacoesCpu,
    memoria: system::memory::InformacoesMemoria,
    ultima_atualizacao: Instant,
}

impl MonitorApp {
    fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let mut sistema = System::new_all()?;
        let cpu = system::cpu::coletar_informacoes(&mut sistema);
        let memoria = system::memory::coletar_informacoes(&mut sistema);

        Ok(Self {
            sistema,
            cpu,
            memoria,
            ultima_atualizacao: Instant::now(),
        })
    }

    fn atualizar(&mut self) {
        self.cpu = system::cpu::coletar_informacoes(&mut self.sistema);
        self.memoria = system::memory::coletar_informacoes(&mut self.sistema);
        self.ultima_atualizacao = Instant::now();
    }
}

impl eframe::App for MonitorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.ultima_atualizacao.elapsed() >= REFRESH_INTERVAL {
            self.atualizar();
        }
        ctx.request_repaint_after(REFRESH_INTERVAL);

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(20)))
            .show(ctx, |ui| {
                let (header, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 66.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .rect_filled(header, CornerRadius::same(14), HEADER_BG);
                ui.painter().rect_stroke(
                    header,
                    CornerRadius::same(14),
                    Stroke::new(1.0_f32, Color32::from_rgb(132, 72, 63)),
                    egui::StrokeKind::Inside,
                );

                let painter = ui.painter();
                painter.text(
                    Pos2::new(header.left() + 16.0, header.center().y - 10.0),
                    Align2::LEFT_CENTER,
                    "SYSTEM MONITOR",
                    FontId::proportional(22.0),
                    ORANGE,
                );
                painter.text(
                    Pos2::new(header.left() + 16.0, header.center().y + 13.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "Projeto - Terminal de Monitoramento  •  {} cores",
                        self.cpu.nucleos_logicos
                    ),
                    FontId::proportional(12.0),
                    TEXT,
                );
                painter.text(
                    Pos2::new(header.right() - 16.0, header.center().y),
                    Align2::RIGHT_CENTER,
                    "AO VIVO",
                    FontId::proportional(12.0),
                    ORANGE,
                );

                ui.add_space(18.0);
                let area = ui.available_rect_before_wrap();
                let _ = ui.allocate_rect(area, egui::Sense::hover());
                self.desenhar_monitor(ui.painter(), area);
            });
    }
}

impl MonitorApp {
    fn desenhar_monitor(&self, painter: &Painter, area: egui::Rect) {
        let centro = Pos2::new(area.center().x, area.center().y + 18.0);
        let raio_cpu = (area.width() * 0.255)
            .min(area.height() * 0.32)
            .clamp(92.0, 174.0);
        let raio_ram = (raio_cpu * 0.49).clamp(54.0, 86.0);
        let centro_ram = Pos2::new(centro.x + raio_cpu * 0.88, centro.y - raio_cpu * 0.68);

        desenhar_circulo(
            painter,
            centro,
            raio_cpu,
            self.cpu.uso_global,
            CPU_COLOR,
            "CPU",
            &format!("{:.0}", self.cpu.uso_global),
            "%",
            true,
        );

        desenhar_circulo(
            painter,
            centro_ram,
            raio_ram,
            self.memoria.percentual_usado as f32,
            RAM_COLOR,
            "RAM",
            &format!("{:.0}", self.memoria.percentual_usado),
            "%",
            false,
        );

        let bytes_por_gib = 1_073_741_824.0;
        let ram_usada = self.memoria.usada_bytes as f64 / bytes_por_gib;
        let ram_total = self.memoria.total_bytes as f64 / bytes_por_gib;
        let cpu_modelo = self.cpu.modelo.as_deref().unwrap_or("Modelo indisponível");

        painter.text(
            Pos2::new(area.center().x, area.bottom() - 28.0),
            Align2::CENTER_CENTER,
            format!(
                "{}  •  RAM {:.1} / {:.1} GB",
                cpu_modelo, ram_usada, ram_total
            ),
            FontId::proportional(12.0),
            MUTED,
        );
    }
}

fn desenhar_circulo(
    painter: &Painter,
    centro: Pos2,
    raio: f32,
    percentual: f32,
    cor: Color32,
    rotulo: &str,
    valor: &str,
    unidade: &str,
    principal: bool,
) {
    let percentual = percentual.clamp(0.0, 100.0);
    let largura_anel = if principal { 9.0 } else { 7.0 };

    painter.circle_filled(
        centro,
        raio,
        Color32::from_rgba_unmultiplied(35, 18, 30, 210),
    );
    painter.circle_stroke(
        centro,
        raio,
        Stroke::new(largura_anel, Color32::from_rgb(85, 49, 64)),
    );

    let pontos = (0..=96)
        .map(|passo| {
            let angulo = -std::f32::consts::FRAC_PI_2
                + std::f32::consts::TAU * percentual / 100.0 * passo as f32 / 96.0;
            Pos2::new(
                centro.x + angulo.cos() * raio,
                centro.y + angulo.sin() * raio,
            )
        })
        .collect::<Vec<_>>();

    if pontos.len() > 1 {
        painter.add(Shape::line(pontos.clone(), Stroke::new(largura_anel, cor)));
        if let Some(ponta) = pontos.last() {
            painter.circle_filled(*ponta, largura_anel / 2.0, cor);
        }
    }

    let escala = if principal { 1.0 } else { 0.72 };

    painter.text(
        Pos2::new(centro.x, centro.y - raio * 0.31),
        Align2::CENTER_CENTER,
        rotulo,
        FontId::proportional(18.0 * escala),
        TEXT,
    );
    painter.text(
        Pos2::new(centro.x, centro.y + 2.0),
        Align2::CENTER_CENTER,
        valor,
        FontId::proportional(46.0 * escala),
        cor,
    );
    painter.text(
        Pos2::new(centro.x, centro.y + raio * 0.34),
        Align2::CENTER_CENTER,
        unidade,
        FontId::proportional(16.0 * escala),
        MUTED,
    );
}

fn main() -> eframe::Result<()> {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Projeto - Terminal de Monitoramento")
            .with_inner_size(Vec2::new(760.0, 840.0))
            .with_min_inner_size(Vec2::new(520.0, 600.0)),
        ..Default::default()
    };

    eframe::run_native(
        "Projeto - Terminal de Monitoramento",
        opcoes,
        Box::new(|_creation_context| Ok(Box::new(MonitorApp::new()?))),
    )
}
