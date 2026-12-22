# Terminal de Monitoramento

Aplicacao de linha de comando escrita em Rust que coleta e exibe informacoes
basicas de CPU e memoria RAM em uma janela desenhada com caracteres ASCII.

## Requisitos

- Rust e Cargo instalados

## Executar

Na pasta do projeto, rode:

```bash
cargo run
```

O Cargo baixa as dependencias na primeira compilacao. A coleta da CPU aguarda
uma segunda amostra para calcular o uso; em seguida, o programa exibe os dados
e termina.

## Exemplo de saida

```text
+--------------------------------------+
| TERMINAL DE MONITORAMENTO            |
+--------------------------------------+
| PROCESSADOR                          |
| Modelo: <modelo detectado>           |
| Nucleos logicos: <quantidade>        |
| Uso global: <percentual>%            |
| MEMORIA RAM                          |
| Total: <valor> GB                    |
| Usada: <valor> GB                    |
| Percentual: <percentual>%            |
+--------------------------------------+
```

Os valores variam conforme o hardware e o estado do sistema.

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

- `src/main.rs`: coleta os dados e monta a janela de terminal.
- `src/system/cpu.rs`: coleta modelo, nucleos logicos e uso global da CPU.
- `src/system/memory.rs`: coleta memoria total, usada e percentual de uso.
- `Cargo.toml`: configura o pacote e suas dependencias.
- `Cargo.lock`: registra as versoes resolvidas das dependencias.

## Dependencia

O projeto usa [`sysinfo`](https://crates.io/crates/sysinfo) para consultar as
informacoes do sistema.
