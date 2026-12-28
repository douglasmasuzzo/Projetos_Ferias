#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MetricStatistics {
    /// Média aritmética das amostras válidas.
    pub average: Option<f64>,

    /// Menor valor registrado.
    pub minimum: Option<f64>,

    /// Maior valor registrado.
    pub maximum: Option<f64>,

    /// Quantidade de amostras utilizadas no cálculo.
    pub sample_count: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HistoryStatistics {
    /// Estatísticas de utilização do processador.
    pub cpu: MetricStatistics,

    /// Estatísticas de utilização da memória RAM.
    pub memory: MetricStatistics,

    /// Estatísticas do percentual da bateria.
    pub battery: MetricStatistics,
}
