use sysinfo::System;

pub struct InformacoesCpu {
    pub modelo: Option<String>,
    pub nucleos_logicos: usize,
    pub uso_global: f32,
}

pub fn coletar_informacoes(system: &mut System) -> InformacoesCpu {
    system.refresh_cpu_usage();

    let cpus = system.cpus();

    InformacoesCpu {
        modelo: cpus.first().map(|cpu| cpu.brand().to_owned()),
        nucleos_logicos: cpus.len(),
        uso_global: system.global_cpu_usage(),
    }
}
