use sysinfo::System;

pub struct InformacoesMemoria {
    pub total_bytes: u64,
    pub usada_bytes: u64,
    pub percentual_usado: f64,
}

pub fn coletar_informacoes(system: &mut System) -> InformacoesMemoria {
    system.refresh_memory();

    let memoria_total = system.total_memory();
    let memoria_usada = system.used_memory();

    let percentual = if memoria_total > 0 {
        (memoria_usada as f64 / memoria_total as f64) * 100.0
    } else {
        0.0
    };

    InformacoesMemoria {
        total_bytes: memoria_total,
        usada_bytes: memoria_usada,
        percentual_usado: percentual,
    }
}
