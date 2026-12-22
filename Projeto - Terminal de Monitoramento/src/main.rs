mod system;
use sysinfo::System;

fn main() {
    let mut sistema = System::new_all().expect("Failed to create System Informations");

    let cpu = system::cpu::coletar_informacoes(&mut sistema);
    let memoria = system::memory::coletar_informacoes(&mut sistema);
    let modelo_cpu = cpu.modelo.as_deref().unwrap_or("Nao disponivel");
    let bytes_por_gib = 1_073_741_824.0;
    let linhas = vec![
        "PROCESSADOR".to_owned(),
        format!("Modelo: {modelo_cpu}"),
        format!("Nucleos logicos: {}", cpu.nucleos_logicos),
        format!("Uso global: {:.2}%", cpu.uso_global),
        "MEMORIA RAM".to_owned(),
        format!(
            "Total: {:.2} GB",
            memoria.total_bytes as f64 / bytes_por_gib
        ),
        format!(
            "Usada: {:.2} GB",
            memoria.usada_bytes as f64 / bytes_por_gib
        ),
        format!("Percentual: {:.2}%", memoria.percentual_usado),
    ];

    imprimir_janela("TERMINAL DE MONITORAMENTO", &linhas);
}

fn imprimir_janela(titulo: &str, linhas: &[String]) {
    let largura = linhas
        .iter()
        .map(String::len)
        .chain(std::iter::once(titulo.len()))
        .max()
        .unwrap_or(0);
    let borda = format!("+{}+", "-".repeat(largura + 2));

    println!("{borda}");
    println!("| {titulo:<largura$} |");
    println!("{borda}");

    for linha in linhas {
        println!("| {linha:<largura$} |");
    }

    println!("{borda}");
}
