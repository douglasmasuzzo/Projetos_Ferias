# PulseLab

Aplicativo desktop local para monitorar recursos do computador e consultar seu histórico. O PulseLab coleta uso de CPU e memória, acompanha a bateria quando disponível e armazena amostras em SQLite.

![imagem ilustrada](docs/image.png)

## Funcionalidades

- Uso global da CPU e quantidade de núcleos lógicos.
- Memória total, utilizada e percentual de uso.
- Informações da bateria, quando o hardware e o sistema operacional as disponibilizam: carga, estado, energia, potência, saúde e estimativas de autonomia.
- Gráficos e estatísticas de CPU, RAM e carga da bateria para períodos de 60 segundos, 5 minutos ou 15 minutos.
- Histórico recente das amostras persistidas.
- Interface desktop feita com egui/eframe.

CPU e memória são atualizadas nominalmente a cada segundo. A leitura da bateria é atualizada a cada 10 segundos. A disponibilidade e os detalhes da bateria dependem do hardware e do suporte do sistema; quando não há leitura válida, o aplicativo apresenta a informação como indisponível.

## Requisitos

- Rust e Cargo compatíveis com a edição 2024.
- Ambiente desktop com suporte à janela gráfica usada pelo eframe.

## Executar

Na pasta do projeto:

```sh
cargo run
```

Para validar a compilação, executar os testes ou verificar a formatação:

```sh
cargo check
cargo test
cargo fmt --check
```

## Arquitetura

O código é dividido por responsabilidade:

| Diretório/módulo | Responsabilidade |
|---|---|
| `src/app.rs` | Estado da aplicação, atualização periódica do histórico e ligação entre telemetria e interface |
| `src/collectors/` | Leitura e validação das métricas de CPU, memória e bateria |
| `src/models/` | Estruturas de métricas e estatísticas |
| `src/services/telemetry.rs` | Coleta em uma thread separada da interface |
| `src/services/history.rs` | Consultas do histórico |
| `src/services/statistics.rs` | Cálculo de média, mínimo, máximo e quantidade de amostras válidas |
| `src/services/persistence.rs` | Conversão e gravação das amostras |
| `src/repositories/` | Consultas SQLite para inserir e recuperar snapshots |
| `src/database/` | Abertura da conexão e inicialização do schema |
| `src/ui/` | Dashboard, tema e componentes gráficos |

A thread de telemetria coleta CPU e memória e persiste os snapshots. A interface consulta o histórico periodicamente em uma conexão SQLite independente e apresenta os dados sem bloquear a coleta pelo tempo de renderização.

## Persistência

O banco SQLite é criado em `data/pulselab.db`, relativo ao diretório de trabalho usado para iniciar o aplicativo. A tabela `metric_snapshots` guarda timestamp, métricas de CPU e memória e campos opcionais da bateria. Os timestamps são armazenados como milissegundos desde Unix Epoch.

O diretório `data/` e o banco são dados locais de execução; não são necessários para compilar e podem conter o histórico da máquina. Faça cópia do banco antes de removê-lo se quiser preservar esse histórico.

## Dependências principais

- `eframe`: janela e interface egui.
- `egui_plot`: gráficos de histórico.
- `sysinfo`: métricas de CPU e memória.
- `starship-battery`: leitura da bateria.
- `rusqlite`: persistência SQLite.

As versões exatas estão fixadas ou registradas em `Cargo.toml` e `Cargo.lock`.

## Especificação técnica

[`docs/TECHNICAL-SPECIFICATIONS.md`](docs/TECHNICAL-SPECIFICATIONS.md) é uma proposta técnica anterior do produto. Ela contém planejamento e funcionalidades futuras; para saber o comportamento atual, use o código e este README como referência.
