use std::{thread, time::Duration};
use sysinfo::System;

pub struct InformacoesCpu {
    pub modelo: Option<String>,
    pub nucleos_logicos: usize,
    pub uso_global: f32,
}

pub fn coletar_informacoes(system: &mut System) -> InformacoesCpu {
    system.refresh_cpu_usage(); // atualização de dados da CPU

    thread::sleep(Duration::from_millis(250)); // aguarda obter uma outra amostra de dados

    system.refresh_cpu_usage(); // nova atualização 

    let cpus = system.cpus();

    InformacoesCpu {
        modelo: cpus.first().map(|cpu| cpu.brand().to_owned()),
        nucleos_logicos: cpus.len(),
        uso_global: system.global_cpu_usage(),
    }
}

// O parâmetro definido por 250 calcula o uso da CPU comparando amostras sucessivas.
