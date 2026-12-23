# Terminal de Monitoramento

Aplicacao grafica desktop escrita em Rust que monitora o uso da CPU e da
memoria RAM. Os indicadores sao atualizados em tempo real, aproximadamente a
cada segundo.

![Imagem Ilustrativa](/src/system/exhibiting)

## Requisitos

- Rust e Cargo instalados
- Ambiente desktop compativel com a abertura de janelas nativas

## Executar

Na pasta do projeto, rode:

```bash
cargo run
```

O Cargo baixa e compila as dependencias na primeira execucao. A janela mostra
o uso global da CPU, o uso da memoria RAM e, quando disponiveis, o modelo do
processador, a quantidade de nucleos logicos e a memoria total e usada.

## Formatar o codigo

Para formatar os arquivos Rust:

```bash
cargo fmt
```

Para verificar a formatacao sem alterar arquivos:

```bash
cargo fmt --check
```

O `rustfmt` formata codigo Rust; ele nao formata o arquivo `Cargo.toml`.

## Estrutura

```text
.
|-- Cargo.toml
|-- Cargo.lock
|-- README.md
`-- src
    |-- main.rs
    `-- system
        |-- mod.rs
        |-- cpu.rs
        `-- memory.rs
```

- `src/main.rs`: configura a janela, desenha os indicadores e atualiza os dados.
- `src/system/cpu.rs`: coleta modelo, nucleos logicos e uso global da CPU.
- `src/system/memory.rs`: coleta memoria total, usada e percentual de uso.
- `Cargo.toml`: configura o pacote e suas dependencias.
- `Cargo.lock`: registra as versoes resolvidas das dependencias.

## Dependencias

- [`eframe`](https://crates.io/crates/eframe): janela nativa e interface baseada
  em egui.
- [`sysinfo`](https://crates.io/crates/sysinfo): consulta informacoes do sistema.
