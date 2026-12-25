# PulseLab — Especificação Técnica

**System Telemetry & Analytics**  
**Versão do documento:** 1.0 — proposta para aprovação  
**Data:** 23/12/2026  
**Produto:** aplicação desktop local, versão inicial 0.1.0 (MVP)  
**Repositório de referência:** [douglasmasuzzo/Projetos_Ferias](https://github.com/douglasmasuzzo/Projetos_Ferias)  
**Diretório proposto:** `Projeto - PulseLab/`

> Este documento define a proposta técnica e os critérios de desenvolvimento. Não representa uma aplicação implementada ou testada. Os projetos originais permanecem independentes e intactos. Não foram feitas alterações no GitHub, commits ou criação de branches.

## Sumário

1. Visão e objetivos
2. Contexto e reaproveitamento
3. Escopo e prioridades
4. Requisitos funcionais
5. Requisitos não funcionais
6. Experiência visual
7. Arquitetura e fluxo de dados
8. Estratégia de coleta de métricas
9. Modelo de dados
10. Persistência SQLite e histórico
11. Estrutura de diretórios
12. Dependências e ambiente
13. Tratamento de erros e segurança
14. Estratégia de testes
15. Roadmap e critérios de aceite
16. Riscos, decisões e possibilidades de evolução
17. Referências técnicas

---

## 1. Visão e objetivos

### 1.1. Visão do produto

O PulseLab será um monitor de recursos computacionais capaz de coletar, apresentar, registrar e analisar métricas de um computador em uso. Ele consolida conhecimentos desenvolvidos anteriormente em uma aplicação desktop com identidade visual própria, sem depender de serviços externos para operar.

O produto deve responder a perguntas como:

- Qual é a utilização atual do processador e da memória?
- Qual é a situação da bateria e, quando possível, sua autonomia estimada?
- Como os recursos se comportaram durante a última hora ou durante o último dia?
- Quais foram os picos e as médias de utilização nas amostras registradas?

A aplicação não pretende substituir ferramentas avançadas de diagnóstico, fazer manutenção de hardware, gerenciar servidores remotos ou controlar o consumo energético diretamente. Seu papel inicial é observação e análise local.

### 1.2. Público e proposta de valor

- Estudantes e desenvolvedores que desejam observar o comportamento do próprio computador.
- Usuários de notebooks que desejam entender carga e descarga da bateria.
- Pessoas que preferem uma visualização gráfica concentrada em indicadores úteis.

**Diferencial para o portfólio:** demonstrar integração entre sistemas operacionais, programação Rust, concorrência, modelagem de dados, interfaces gráficas, persistência relacional e testes.

### 1.3. Princípios

1. Rust como linguagem principal: uma aplicação executável, com módulos internos, sem necessidade de uma API web ou processo Python auxiliar.
2. Local-first: coleta e histórico disponíveis sem conexão à internet.
3. Dados confiáveis: distinguir zero real, informação indisponível, leitura desatualizada e erro.
4. Baixo impacto: o monitor não deve consumir recursos desproporcionais para medi-los.
5. Evolução incremental: funcionalidades adicionadas apenas após estabilizar a versão anterior.
6. Identidade visual consistente com a referência estética escolhida pelo autor.

### 1.4. Plataforma inicial

Linux desktop (x86-64), com sessão gráfica Wayland ou X11 conforme disponibilidade da máquina de desenvolvimento. O MVP deve ser validado no ambiente efetivamente utilizado pelo autor; suporte a Windows, macOS, outras arquiteturas e distribuições é uma evolução a validar, não uma promessa inicial.

---

## 2. Contexto e reaproveitamento

A análise considera os arquivos e a documentação pública observados na branch `main` do repositório [Projetos_Ferias](https://github.com/douglasmasuzzo/Projetos_Ferias). O README geral ainda classifica o Terminal de Monitoramento como CLI/sistema; seu README interno e o código-fonte já descrevem uma aplicação gráfica, razão pela qual o código e a documentação específica têm precedência para esta proposta.

### 2.1. Diagnóstico do Terminal de Monitoramento

O projeto possui `eframe 0.31.1`, `sysinfo 0.40.5` e edição Rust 2024. A implementação gráfica concentra a configuração da janela, o estado, a periodicidade e a renderização em `src/main.rs`. Os coletores de CPU e RAM já estão isolados em módulos próprios.

| Origem | Capacidade observada | Destino e tratamento no PulseLab |
|---|---|---|
| `src/system/cpu.rs` | Modelo, núcleos lógicos e uso global | Reaproveitar e adaptar para `collectors/cpu.rs`; corrigir/validar aquecimento inicial da medição |
| `src/system/memory.rs` | Total, usado e cálculo percentual com proteção contra divisão por zero | Reaproveitar em `collectors/memory.rs`; total inválido deverá resultar em dado indisponível |
| `src/main.rs`: `MonitorApp` | Estado e atualização aproximada de 1 s | Adaptar em `app.rs` e `services/telemetry.rs` |
| `src/main.rs`: `desenhar_circulo` | Indicadores circulares desenhados com o painter do egui | Extrair e generalizar em `ui/components/gauge.rs` |
| Constantes de cor | Fundo vinho, CPU ciano, RAM magenta, destaque laranja | Consolidar em `ui/theme.rs` |
| `src/system/exhibiting` | Captura de tela versionada | Referência visual; não é módulo Rust |

**Estratégia:** copiar/adaptar somente os trechos necessários dentro do novo diretório, registrando sua origem no README do PulseLab. Não modificar nem estabelecer dependência de caminho para o projeto anterior. Assim ele permanece executável e a aplicação nova não depende da localização de pastas irmãs.

### 2.2. Diagnóstico do Monitoramento de Bateria

O projeto Python utiliza `psutil`, Tkinter, MySQL e Supabase.

| Origem | Capacidade observada | Destino e tratamento |
|---|---|---|
| `core/battery.py` | Carga, alimentação, tempo restante e cálculo de descarga por duas leituras | Portar a lógica para Rust; substituir o acesso ao sensor |
| `core/models.py` | `RegistroBateria` com timestamp, percent, plugged, running_time | Evoluir para modelo tipado, com opcionais e estado explícito |
| `db/repository.py` | Gravação independente em MySQL e Supabase (dual-write) | Aproveitar o conceito de repositório, não as conexões; usar apenas SQLite no MVP |
| `ui/app.py` | Rótulos de carga e autonomia, atualização manual e inicial | Aproveitar estados de apresentação; criar nova interface em egui |

**Pontos identificados:** o cálculo de autonomia por duas leituras requer argumentos de leitura anterior, mas a interface chama o coletor sem esses argumentos. O README descreve agendamento periódico de 60 s; o código de interface examinado não contém esse agendamento. O dual-write atual não garante atomicidade entre bancos; o PulseLab não reproduzirá esse mecanismo.

Não haverá migração automática da base MySQL/Supabase nem uso de credenciais existentes. Se necessário futuramente, prever importação explícita de dados antigos via CSV ou processo separado.

### 2.3. Referências complementares

A Animação de Bateria inspira indicadores de energia; Waves of Focus inspira gradientes, preferências e estados de fallback; Planejamento Semanal inspira persistência; Karaokê Premium inspira modularização e testes. Seus códigos não são dependências do MVP. Não é necessário reunir funcionalidades sem relação com telemetria.

---

## 3. Escopo e prioridades

**MVP** é a menor versão que demonstra o ciclo completo: leitura real → visualização → registro → consulta de histórico.

| Capacidade | MVP 0.1.0 | Evolução |
|---|---|---|
| CPU global, modelo e núcleos lógicos | Sim | Uso por núcleo e frequência |
| RAM total, usada e percentual | Sim | Swap e detalhamento |
| Bateria, carga/descarga, fonte e autonomia quando disponível | Sim | Saúde, ciclos, potência e múltiplas baterias agregadas |
| Dashboard gráfico escuro e indicadores circulares | Sim | Temas e modo compacto |
| Gráfico em tempo real de CPU/RAM (60 s) | Sim | Intervalos ajustáveis |
| SQLite e consulta de 1 h / 24 h | Sim | Longos períodos, comparação de sessões e exportação |
| Média e pico das amostras válidas | Sim | Agregações e detecção de eventos |
| Configuração mínima de armazenamento | Sim (local, componentes fixos) | Preferências editáveis, retenção configurável |
| Disco, rede e processos | Não | 0.2 |
| Alertas configuráveis, exportação CSV/JSON | Não | 0.2 |
| GPU, temperatura, análise avançada, nuvem | Não | 0.3+ após avaliação |

O MVP funciona enquanto a janela/aplicação estiver aberta. Não inclui daemon, serviço de inicialização automática, monitoramento durante suspensão ou coleta quando o programa está fechado. Sem preenchimento fictício das lacunas de histórico.

---

## 4. Requisitos funcionais

Prioridade M = obrigatória para o MVP; E = evolução. Os IDs acompanham os testes e o aceite.

| ID | Requisito | Prioridade | Regra de negócio |
|---|---|:---:|---|
| RF-01 | Abrir janela desktop e mostrar o estado do monitor | M | Inicialização, coleta ativa, coleta degradada ou falha; sem configuração de servidor |
| RF-02 | Coletar CPU global, modelo e núcleos lógicos | M | Uso percentual válido de 0 a 100; modelo/núcleos podem estar indisponíveis |
| RF-03 | Coletar memória | M | Bytes totais e usados; percentual calculado quando total > 0; exibição em GiB |
| RF-04 | Atualizar CPU e RAM automaticamente | M | Alvo: 1 amostra/s, respeitando intervalo mínimo do sysinfo |
| RF-05 | Coletar bateria e seu estado | M | Carga, estado, fonte externa quando conhecida; detectar ausência ou erro |
| RF-06 | Apresentar autonomia estimada | M | Somente se houver evidência válida de descarga; informar origem e caráter estimativo |
| RF-07 | Exibir dashboard e gráfico vivo | M | Valores numéricos, anéis, estados de disponibilidade; até 60 pontos de CPU/RAM |
| RF-08 | Persistir amostras em SQLite | M | Uma amostra atual por intervalo nominal de 10 s; sem duplicar artificialmente leituras |
| RF-09 | Consultar histórico persistido | M | Seletores “1 h” e “24 h”; ordenação temporal; permite consulta após reinício |
| RF-10 | Calcular média e pico de CPU/RAM | M | Estatísticas sobre amostras válidas persistidas no período; indicar quantidade de amostras |
| RF-11 | Tratar falhas de sensores e banco | M | Não fabricar zeros; informar degradação; manter métricas disponíveis quando possível |
| RF-12 | Aplicar retenção automática | M | Manter até 7 dias, purgar registros expirados no início e periodicamente; indicar política |
| RF-13 | Encerrar de forma controlada | M | Parar coleta, tentar drenar gravações pendentes dentro de prazo e fechar a conexão |
| RF-14 | Coletar disco/rede/processos | E | Unidades explícitas; tráfego baseado em deltas; processos restritos a leitura |
| RF-15 | Exportar CSV e JSON | E | Exportar período selecionado com data, unidades, versão e valores nulos |
| RF-16 | Configurar intervalos e alertas | E | Validar faixas, persistir preferências e evitar alertas repetitivos |

### 4.1. Casos de uso principais

| Caso | Fluxo normal | Exceção |
|---|---|---|
| UC-01 — Monitorar recursos | Abrir aplicativo → aguardar aquecimento → observar CPU/RAM/bateria | Sensor indisponível: indicador “N/D” com motivo resumido |
| UC-02 — Consultar histórico | Selecionar intervalo → consultar banco → visualizar gráfico e média/pico | Banco indisponível: feedback de falha; dados ao vivo continuam |
| UC-03 — Usar equipamento sem bateria | Aplicação identifica ausência → mantém CPU/RAM ativos | Erro de leitura é diferente de ausência confirmada |
| UC-04 — Reiniciar aplicação | Abrir novamente → banco é reaberto → histórico anterior acessível | Incompatibilidade de esquema: não sobrescrever arquivo; informar problema |

---

## 5. Requisitos não funcionais

Os limites a seguir são **metas propostas de engenharia**, não resultados medidos. A validação será feita em Linux x86-64, na máquina de desenvolvimento, com registro de hardware, distribuição, backend gráfico, versão Rust e perfil release.

| ID | Categoria | Requisito verificável |
|---|---|---|
| RNF-01 | Desempenho | CPU/RAM atualizam nominalmente a cada 1 s; em 10 min sem suspensão, pelo menos 95% das amostras consecutivas ficam entre 0,75 s e 1,5 s em carga moderada. Registrar desvios, sem forçar medições duplicadas. |
| RNF-02 | Responsividade | Coleta e operações SQLite correm fora da thread gráfica; mover/redimensionar janela e selecionar histórico não deve congelar a UI por uma operação de disco ou sensor. |
| RNF-03 | Recursos | Meta em release, teste de 10 min após aquecimento: CPU própria média ≤ 3% da capacidade lógica total; RSS ≤ 200 MiB. Metas dependem do backend gráfico e da máquina; medir em cenários documentados antes de declarar conformidade. |
| RNF-04 | Memória limitada | Histórico ao vivo limitado a 60 amostras; fila de persistência limitada a 60 mensagens; não há crescimento ilimitado por atraso do banco. |
| RNF-05 | Confiabilidade | Falha em bateria, ausência de bateria ou erro do banco não encerra a janela se o núcleo puder continuar; status visível e logs de diagnóstico. |
| RNF-06 | Portabilidade | Executar na distribuição Linux escolhida, em perfil release; validar X11/Wayland disponíveis e documentar dependências do sistema. Outras plataformas: não certificadas. |
| RNF-07 | Privacidade | Sem telemetria externa, rede, credenciais ou conta no MVP. Histórico fica na área de dados do usuário; não registrar nomes de processos, IPs, hostname ou identificadores de hardware desnecessários. |
| RNF-08 | Manutenibilidade | Separar UI, modelos, coleta, serviços e persistência. UI não chama sensores nem SQL diretamente. Sem `unsafe` próprio na versão inicial. |
| RNF-09 | Qualidade | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` e `cargo build --release --locked` passam no ambiente alvo. |
| RNF-10 | Legibilidade | Interface utilizável a partir de 800 × 600 pixels lógicos; estados não dependem apenas de cor; textos e gráficos não se sobrepõem. |
| RNF-11 | Operação offline | Após instalar e compilar dependências, abrir, monitorar e consultar SQLite funciona sem rede. |
| RNF-12 | Integridade | Migrações versionadas e transacionais, restrições de dados, consultas parametrizadas. Falha não implica apagar ou recriar automaticamente histórico. |

---

## 6. Experiência visual

### 6.1. Direção estética

A quarta imagem selecionada na conversa é uma referência obrigatória que precisa ser revisitada antes da aprovação visual; ela não está disponível para inspeção direta nesta elaboração. A captura já versionada no Terminal de Monitoramento constitui referência técnica complementar e não substitui a quarta imagem.

Preservar a intenção de uma interface escura, minimalista, com geometria circular, tipografia clara e cores luminosas. Não transformar a tela em um conjunto excessivo de cartões nem adicionar efeitos que prejudiquem a leitura ou o desempenho.

Paleta inicial (proposta sujeita à aprovação):

| Token | Cor | Aplicação |
|---|---|---|
| `background` | `#2B101D` | Fundo vinho escuro, presente na implementação de origem |
| `surface` | `#3D1926` | Cabeçalho e áreas de conteúdo |
| `text` | `#FFEDDC` | Texto principal |
| `muted` | `#D0AA9D` | Texto secundário |
| `accent` | `#FF9260` | Marca e destaques |
| `cpu` | `#37CDFF` | CPU |
| `memory` | `#DC30EF` | RAM |
| `battery` | `#64E6A0` | Bateria, cor adicional proposta |

### 6.2. Wireframe funcional

```text
┌───────────────────────────────────────────────────────┐
│ PulseLab                         ● Coleta ativa       │
│ Telemetria do sistema                                 │
├───────────────────────────────────────────────────────┤
│    CPU           MEMÓRIA         BATERIA              │
│     ◯               ◯               ◯                │
│    24%             52%             78%               │
│   16 cores       7,8/15 GiB      Fonte conectada       │
├───────────────────────────────────────────────────────┤
│ Utilização ao vivo · últimos 60 s                     │
│ 100%  ───────────────                                │
│       /\/\  CPU    ── RAM                            │
│   0%  ─────────────────────────────────              │
├───────────────────────────────────────────────────────┤
│ Histórico local                       [1 h] [24 h]    │
│ Média CPU | Pico CPU | Média RAM | Pico RAM            │
│ Gráfico histórico + quantidade de amostras            │
├───────────────────────────────────────────────────────┤
│ Última leitura ... | SQLite: ativo / degradado        │
└───────────────────────────────────────────────────────┘
```

Dados ilustrativos; não são medições. O arranjo exato será ajustado à imagem 4. Em largura reduzida, os indicadores refluem para não sobrepor texto; a área histórica pode rolar. Usar `egui::Painter`/widgets para anéis e linhas; o componente circular adapta valor, unidade, rótulo, cor, tamanho e condição de disponibilidade.

Regras visuais: “0%” significa uma medição válida; “N/D” significa ausência de dado; “Aguardando” significa aquecimento; “Desatualizado” indica atraso de coleta; erro de banco não altera incorretamente os indicadores ao vivo. Valores de picos e médias usam unidade percentual consistente. Não usar animações decorativas pesadas.

---

## 7. Arquitetura e fluxo de dados

### 7.1. Modelo de arquitetura

Monólito modular de desktop: inicialmente um pacote Cargo, com um binário `pulselab` e uma biblioteca interna testável. Não é necessário um Cargo workspace com várias crates no MVP.

```mermaid
flowchart LR
    OS[Sistema operacional / sensores] --> C[Coletores]
    C --> T[Worker de telemetria]
    T --> M[Último snapshot + buffer de 60 pontos]
    M --> UI[eframe / egui]
    T --> Q[Fila limitada de persistência]
    Q --> S[Worker de armazenamento]
    S --> DB[(SQLite)]
    UI -->|Pedido de histórico| S
    S -->|Resultado / erro| UI
```

| Camada | Responsabilidade | Não deve fazer |
|---|---|---|
| `models` | Tipos de dados, invariantes e estados | Ler hardware, desenhar, acessar banco |
| `collectors` | Ler sensores e normalizar valores | Persistir diretamente, chamar UI |
| `services` | Coordenar amostragem, buffer, estatísticas e ciclo de vida | Desenhar widgets |
| `storage` | Migrações, inserções, consultas, política de retenção | Ler sensores ou desenhar |
| `ui` | Apresentação, interação e pedidos de histórico | Executar SQL ou chamadas bloqueantes |
| `app` | Inicialização, composição, configuração e encerramento | Conter toda a lógica de coleta |
| `main` | Ponto de entrada, logging, janela nativa | Ser um monólito de funções de desenho e negócio |

### 7.2. Threads e propriedade dos dados

- **Thread principal:** executa `eframe::App::update`, renderiza o último estado disponível e responde ao usuário. Solicita repaint quando houver dados novos ou no intervalo de acompanhamento, sem loop ocupado.
- **Worker de telemetria:** possui uma instância de `sysinfo::System` e o coletor de bateria. Atualiza CPU/RAM a cada segundo, bateria nominalmente a cada 10 s; não recria objetos de coleta a cada frame. Um relógio monotônico controla cadência, idade das métricas e estimativa de descarga.
- **Estado compartilhado:** `Arc<Mutex<TelemetryView>>` com seção crítica curta para trocar snapshot e buffer de 60 amostras. A UI copia somente o necessário; nunca mantém lock enquanto desenha ou realiza I/O.
- **Worker SQLite:** possui sua conexão SQLite, recebe mensagens por canal limitado (por exemplo, `std::sync::mpsc::sync_channel`); executa migração, grave/consulte/purgue. Consultas de histórico são assíncronas em relação à UI, com ID de requisição; respostas obsoletas são ignoradas.
- **Backpressure:** `try_send` para amostras; se a fila estiver cheia, descartar a nova mensagem de persistência, contar a perda e sinalizar “histórico degradado”. Não travar a coleta nem criar fila ilimitada. Solicitações duplicadas de histórico podem ser agrupadas ou rejeitadas com feedback de espera.
- **Encerramento:** enviar sinal de cancelamento, finalizar coleta, solicitar drenagem do worker de armazenamento, aguardar até 3 s como meta e reportar gravações não terminadas nos logs. Após o prazo, não prender a janela indefinidamente; não prometer persistência de amostras ainda não confirmadas.

Não é necessário Tokio, servidor HTTP ou barramento distribuído para esta arquitetura.

### 7.3. Fluxo temporal

1. Inicializar estado e banco (em paralelo à UI).
2. Iniciar sessão nova; preparar coletores.
3. Efetuar leitura inicial de CPU, aguardar intervalo mínimo e realizar segunda leitura antes de sinalizar uso confiável.
4. Coletar CPU e memória a cada ciclo de 1 s; atualizar bateria a cada 10 s.
5. Normalizar e validar dados; anexar instante UTC para histórico e sequência crescente dentro da sessão.
6. Atualizar snapshot e buffer em memória.
7. Em cada ciclo de persistência de 10 s, encaminhar último snapshot disponível, se novo. Não preencher artificialmente amostras durante suspensão, fechamento ou atraso.
8. Consultar histórico conforme período escolhido e devolver agregações.
9. Em falhas, atualizar status e seguir coletando as métricas independentes possíveis.

---

## 8. Estratégia de coleta de métricas

### 8.1. CPU

Usar o coletor existente como base com a API de `sysinfo 0.40.5`. O uso global depende da diferença temporal entre leituras: a coleta inicial pode ser inválida, então o monitor deve aguardar pelo menos `sysinfo::MINIMUM_CPU_UPDATE_INTERVAL` e realizar nova atualização. Antes disso, exibir “Aguardando”. O período de 1 s deve respeitar esse limite da plataforma.

- Atualizar somente os dados necessários; evitar refresh integral de processos em cada ciclo.
- Manter modelo e número de CPUs lógicas quando disponíveis.
- Validar uso finito no intervalo [0, 100]; se inválido, marcar sem valor.
- Identificar explicitamente “núcleos lógicos”, sem confundir com núcleos físicos.

### 8.2. Memória

Usar valores de total e uso retornados pelo `sysinfo`; calcular `used_bytes / total_bytes × 100` com precisão decimal. Total zero ou uso superior ao total sinaliza leitura inválida, não 0% de uso. Armazenar bytes inteiros; exibir GiB dividindo por 1.073.741.824. Respeitar a semântica de memória usada do backend, que pode diferir de outros monitores.

### 8.3. Bateria — decisões propostas

**Backend principal candidato:** crate `starship-battery 0.12`, com abstração própria `BatteryProvider` e prova de conceito no Linux. Ela oferece acesso a estado e capacidades de baterias suportadas. Validar as APIs e unidade de cada medida durante o spike inicial. A estratégia não pressupõe que a crate exponha alimentação externa, autonomia ou todas as informações em todo hardware.

Alternativa Linux: adaptar a leitura da classe `power_supply` do sistema em modo somente leitura, caso necessário para identificar fonte externa (`online` quando exposta) ou dar suporte ao hardware alvo. Não escrever em sysfs, não solicitar root e não alterar configurações do sistema.

O MVP seleciona uma bateria de forma determinística e documentada quando houver várias; usa o mesmo dispositivo nas leituras da sessão, sem somar percentuais de baterias diferentes. Agregação por capacidade energética fica para evolução. Havendo mais de uma, apresentar indicação de que apenas uma é monitorada.

| Informação | Tratamento |
|---|---|
| Carga percentual | Converter para [0, 100], respeitando unidades da API; inválida = N/D |
| Estado | `Charging`, `Discharging`, `Full`, `Idle` se identificável, `Unknown` |
| Alimentação externa | `Option<bool>`; obter da fonte explicitamente quando disponível; não assumir que “carga cheia” comprova conexão |
| Tempo de descarga | Preferir valor informado pelo backend durante descarga quando finito, positivo e coerente |
| Ausência | Mostrar “Sem bateria” apenas quando não houver bateria detectada pelo backend |
| Erro | Mostrar “Bateria indisponível”; preservar distinção de ausência confirmada |
| Múltiplas baterias | Seleção determinística e aviso de cobertura; resetar estimador se dispositivo mudar |

### 8.4. Estimativa de autonomia (reaproveitamento conceitual de Python)

Ordem de preferência:

1. Durante descarga, usar estimativa fornecida pelo sistema/back-end, se for válida.
2. Se não existir, calcular uma estimativa a partir de leituras consecutivas de carga e tempo monotônico, adotando uma janela mínima de 120 s e queda de pelo menos 1 ponto percentual no mesmo estado de descarga e no mesmo dispositivo. Manter janela limitada de até 15 minutos; se não houver dados suficientes, N/D.
3. Não calcular durante carga, fonte externa confirmada, estado desconhecido, suspensão com lacuna de coleta superior a 30 s ou troca de bateria. Reiniciar janela quando ocorrer mudança de estado, aumento de carga ou descontinuidade. Se a carga não cair, não dividir por zero.

```text
taxa_pp_por_seg = (carga_anterior - carga_atual) / segundos
autonomia_seg  = carga_atual / taxa_pp_por_seg
```

Exemplo: 80% → 78% em 600 s, taxa de 0,00333 p.p./s; autonomia projetada de 23.400 s (6 h 30 min) se a taxa se mantiver. Esse valor é meramente ilustrativo e depende da variação de carga, uso e resolução do sensor. Validar resultados finitos/positivos, arredondar apenas na apresentação, identificar “Estimativa do sistema” ou “Estimativa por descarga”. Não representar autonomia desconhecida como -1 ou zero. Se estiver em 0% efetivamente, não projetar tempo positivo.

### 8.5. Disco, rede e processos (0.2)

- Disco: apresentar espaço total, livre e usado por volume selecionado, não somar montagens duplicadas.
- Rede: medir bytes recebidos/enviados por interface e taxa por delta de contador dividido pelo tempo efetivamente transcorrido; tratar reset de contador e troca de interface.
- Processos: lista de maior uso na leitura atual, somente leitura; sem encerrar processos e sem salvar nomes por padrão.
- GPU e temperatura: dependem de fornecedores e acesso específico, após estudo de plataforma.

---

## 9. Modelo de dados

### 9.1. Contratos de domínio

Código **conceitual** para orientar implementação, não fornecido como programa compilado. Os nomes em inglês mantêm consistência entre módulos e coluna SQLite; a UI pode permanecer em português.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryAvailability {
    Available,
    Absent,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryState {
    Charging, Discharging, Full, Idle, Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstimateSource {
    System, DischargeRate,
}

#[derive(Debug, Clone)]
pub struct CpuMetrics {
    pub usage_percent: Option<f64>,
    pub model: Option<String>,
    pub logical_cores: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct BatteryMetrics {
    pub measured_at_ms: i64,
    pub charge_percent: Option<f64>,
    pub state: BatteryState,
    pub plugged: Option<bool>,
    pub remaining_seconds: Option<u64>,
    pub estimate_source: Option<EstimateSource>,
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub sequence: u64,
    pub captured_at_ms: i64,
    pub cpu: CpuMetrics,
    pub memory: Option<MemoryMetrics>,
    pub battery_availability: BatteryAvailability,
    pub battery: Option<BatteryMetrics>,
}
```

`MemoryMetrics::usage_percent()` deverá retornar `Option<f64>` a partir de valores válidos. O construtor ou a validação do modelo garante que a disponibilidade da bateria concorde com a leitura e que tempo e origem estejam ambos presentes ou ausentes.

A sessão de persistência pertence ao serviço de armazenamento. `sequence` cresce dentro de cada execução; `captured_at_ms` usa UTC Unix em milissegundos; cronômetros para cadência e diferenças usam `Instant`. Se o relógio civil retroceder, a sequência ainda define a ordem de coleta dentro da sessão.

### 9.2. Unidades e semântica

| Campo | Tipo / unidade | Nulo significa |
|---|---|---|
| `captured_at_ms` | inteiro UTC ms | Não aplicável |
| `cpu_usage_percent` | REAL, 0–100% | Aguardando ou indisponível |
| `memory_total_bytes` / `memory_used_bytes` | inteiros não negativos | Leitura inválida/indisponível; ambos nulos |
| `battery_charge_percent` | REAL, 0–100% | Desconhecida, ausente ou inválida |
| `battery_plugged` | booleano armazenado em 0/1 | Fonte desconhecida |
| `battery_state` | enum textual | Não aplicável quando ausente/indisponível; unknown quando lida mas estado desconhecido |
| `battery_remaining_seconds` | inteiro > 0 | Não estimável |
| `battery_measured_at_ms` | inteiro UTC ms | Sem leitura de bateria válida |
| `estimate_source` | system ou discharge_rate | Sem estimativa |

Enquanto a bateria não for atualizada no ciclo de CPU/RAM, a UI pode exibir a última leitura com seu timestamp. Se uma aquisição falhar, não persistir valor antigo como novo: armazenar a disponibilidade atual, dados nulos se indisponíveis. A visualização deve sinalizar leitura que passou de 30 s de idade enquanto o coletor não produz nova medição.

### 9.3. Relações

```mermaid
erDiagram
    SESSIONS ||--o{ SAMPLES : contains
    SESSIONS {
        INTEGER id PK
        INTEGER started_at_ms
        INTEGER ended_at_ms
        TEXT app_version
    }
    SAMPLES {
        INTEGER id PK
        INTEGER session_id FK
        INTEGER sequence
        INTEGER captured_at_ms
        REAL cpu_usage_percent
        INTEGER memory_total_bytes
        INTEGER memory_used_bytes
        TEXT battery_availability
        REAL battery_charge_percent
        TEXT battery_state
    }
```

O modelo relacional é deliberadamente simples: uma linha por snapshot e uma sessão por execução, sem tabela independente para cada sensor no MVP. Metadados exibidos ao vivo, como modelo de CPU e núcleos, não precisam ser armazenados inicialmente.

---

## 10. Persistência SQLite e histórico

### 10.1. Estratégia

Usar `rusqlite` com SQLite incorporado (feature `bundled`, após confirmar compatibilidade de build). A base é criada na pasta de dados local do usuário, nunca na raiz do repositório. Em Linux, usar `${XDG_DATA_HOME:-$HOME/.local/share}/pulselab/pulselab.sqlite3`, com fallback documentado se a pasta não puder ser resolvida. Usar diretório temporário nos testes.

- Banco local é a única fonte persistente; sem MySQL/Supabase no MVP.
- Cada amostra nova é gravada a cada 10 s nominalmente. A 10 s são até 8.640 amostras/dia e 60.480 em 7 dias de execução contínua.
- Retenção padrão 7 dias; apagar por timestamp na abertura e no máximo uma vez por hora enquanto em execução. Remover sessões antigas sem amostras e preservar a sessão ativa.
- A retenção remove registros lógicos; não promete redução imediata do tamanho físico do arquivo. Avaliar compactação somente se necessária.
- Uma conexão usada pelo worker. Ativar `PRAGMA foreign_keys = ON` e timeout de ocupação de 2 s. Avaliar WAL se houver necessidade de conexões simultâneas e validar versão SQLite; não é obrigatório no MVP com uma única conexão.
- Migrações SQL inclusas no binário, versionadas via `PRAGMA user_version`; executar migração e atualizar versão na mesma transação. Se versão for mais nova que a aplicação ou houver erro, manter arquivo e informar usuário.
- Registrar início de sessão; finalizar com timestamp em encerramento normal. Sessão com `ended_at_ms = NULL` pode representar encerramento inesperado.
- Inserções parametrizadas, checagem de conversões `u64 → i64`, constraints e chave única por sessão/sequência para evitar duplicação.
- Não versionar DB, arquivos -wal/-shm, configurações locais ou logs.

### 10.2. Migração SQL proposta — `001_init.sql`

```sql
CREATE TABLE sessions (
    id              INTEGER PRIMARY KEY,
    started_at_ms   INTEGER NOT NULL,
    ended_at_ms     INTEGER,
    app_version     TEXT NOT NULL
);

CREATE TABLE samples (
    id                        INTEGER PRIMARY KEY,
    session_id                INTEGER NOT NULL
                              REFERENCES sessions(id) ON DELETE CASCADE,
    sequence                  INTEGER NOT NULL CHECK (sequence >= 0),
    captured_at_ms            INTEGER NOT NULL,
    cpu_usage_percent         REAL CHECK (cpu_usage_percent BETWEEN 0 AND 100),
    memory_total_bytes        INTEGER CHECK (memory_total_bytes > 0),
    memory_used_bytes         INTEGER CHECK (memory_used_bytes >= 0),
    battery_availability      TEXT NOT NULL
                              CHECK (battery_availability IN
                                   ('available', 'absent', 'unavailable')),
    battery_measured_at_ms    INTEGER,
    battery_charge_percent    REAL CHECK (battery_charge_percent BETWEEN 0 AND 100),
    battery_state             TEXT CHECK (battery_state IN
                              ('charging', 'discharging', 'full', 'idle', 'unknown')),
    battery_plugged           INTEGER CHECK (battery_plugged IN (0, 1)),
    battery_remaining_seconds INTEGER CHECK (battery_remaining_seconds > 0),
    estimate_source           TEXT CHECK (estimate_source IN
                              ('system', 'discharge_rate')),
    UNIQUE (session_id, sequence),
    CHECK (
        (memory_total_bytes IS NULL AND memory_used_bytes IS NULL)
        OR (memory_total_bytes IS NOT NULL AND memory_used_bytes IS NOT NULL
            AND memory_used_bytes <= memory_total_bytes)
    ),
    CHECK (
        (battery_availability = 'available'
         AND battery_measured_at_ms IS NOT NULL AND battery_state IS NOT NULL)
        OR (battery_availability IN ('absent', 'unavailable')
         AND battery_measured_at_ms IS NULL AND battery_charge_percent IS NULL
         AND battery_state IS NULL AND battery_plugged IS NULL
         AND battery_remaining_seconds IS NULL AND estimate_source IS NULL)
    ),
    CHECK (
        (battery_remaining_seconds IS NULL AND estimate_source IS NULL)
        OR (battery_remaining_seconds IS NOT NULL AND estimate_source IS NOT NULL
            AND battery_state IS 'discharging' AND battery_plugged IS NOT 1)
    )
);

CREATE INDEX idx_samples_captured_at
    ON samples(captured_at_ms);
```

A camada Rust valida tipos e invariantes além das restrições de SQLite. Não usar `INSERT OR REPLACE` indiscriminadamente; qualquer reenvio do mesmo snapshot usa conflito específico da chave única, sem alterar a medida original.

### 10.3. Consultas e análise

Para intervalo [início, fim), consultar valores no tempo UTC; exibir datas no fuso local. Lacunas de tempo são lacunas, não zeros. Para métricas estatísticas, calcular a média aritmética e máximo **das amostras válidas observadas**, não a média de tempo exato de uso ou o pico contínuo do hardware. Informar ao usuário a frequência de registro e quantidade válida.

```sql
SELECT
    COUNT(*) AS total_samples,
    COUNT(cpu_usage_percent) AS cpu_valid_samples,
    AVG(cpu_usage_percent) AS cpu_avg_percent,
    MAX(cpu_usage_percent) AS cpu_peak_percent,
    COUNT(memory_used_bytes) AS memory_valid_samples,
    AVG(100.0 * memory_used_bytes / NULLIF(memory_total_bytes, 0))
        AS memory_avg_percent,
    MAX(100.0 * memory_used_bytes / NULLIF(memory_total_bytes, 0))
        AS memory_peak_percent
FROM samples
WHERE captured_at_ms >= ?1 AND captured_at_ms < ?2;
```

- 1 h: exibir amostras de 10 s, tipicamente até 360 pontos.
- 24 h: agregar por janelas de 5 minutos (até 289 janelas em período móvel); plotar médias, com indicação de resolução. Estatísticas de pico usam amostras brutas.
- Buffer de 60 s ao vivo: `VecDeque`, com limite de 60 amostras e eixo temporal; sem persistência de todos os pontos a cada frame.
- História vazia: “Ainda não há medições neste período”; gráfico sem números artificiais.
- Se houver mais pontos que o previsto, limitar o conjunto renderizado por agregação temporal, sem truncar silenciosamente a janela consultada.

---

## 11. Estrutura de diretórios

```text
Projetos_Ferias/
├── Projeto - Terminal de Monitoramento/  # preservado
├── Projeto - Monitoramento de Bateria/  # preservado
├── ...                                  # demais projetos preservados
└── Projeto - PulseLab/
    ├── Cargo.toml
    ├── Cargo.lock
    ├── .gitignore
    ├── README.md
    ├── docs/
    │   ├── SPECIFICATION.md
    │   └── screenshots/
    ├── assets/
    ├── migrations/
    │   └── 001_init.sql
    ├── src/
    │   ├── main.rs
    │   ├── lib.rs
    │   ├── app.rs
    │   ├── models/
    │   │   ├── mod.rs
    │   │   └── metrics.rs
    │   ├── collectors/
    │   │   ├── mod.rs
    │   │   ├── cpu.rs
    │   │   ├── memory.rs
    │   │   └── battery.rs
    │   ├── services/
    │   │   ├── mod.rs
    │   │   ├── telemetry.rs
    │   │   ├── history.rs
    │   │   └── battery_forecast.rs
    │   ├── storage/
    │   │   ├── mod.rs
    │   │   └── sqlite.rs
    │   └── ui/
    │       ├── mod.rs
    │       ├── dashboard.rs
    │       ├── theme.rs
    │       └── components/
    │           ├── mod.rs
    │           ├── gauge.rs
    │           └── chart.rs
    └── tests/
        ├── storage_integration.rs
        └── telemetry_integration.rs
```

Criar arquivos conforme a necessidade, não apenas para preencher a estrutura. `lib.rs` disponibiliza modelos e serviços testáveis por testes de integração. O `main.rs` importa o necessário da biblioteca interna e inicializa o aplicativo. Mantemos `collectors/disk.rs`, `network.rs`, `processes.rs` e módulos de exportação/configurações para as etapas posteriores.

### Versionamento futuro (somente com autorização)

Sugestão de branch de trabalho: `feat/pulselab-mvp`. Commits pequenos e reversíveis, usando Conventional Commits:

- `feat(pulselab): initialize standalone Rust application`
- `refactor(pulselab): separate CPU and memory collectors`
- `feat(pulselab): integrate battery monitoring`
- `feat(pulselab): persist telemetry in SQLite`
- `test(pulselab): cover collectors and storage edge cases`

Nunca mover, excluir ou alterar projetos irmãos ao implementar o PulseLab. A eventual inclusão do novo projeto no README geral será avaliada após autorização. Licença, créditos e dependências transitivas devem ser verificadas antes da distribuição pública.

---

## 12. Dependências e ambiente

### 12.1. Stack inicial

| Dependência | Versão candidata | Finalidade |
|---|---|---|
| Rust / Cargo | Edição 2024; stable com versão registrada após build | Linguagem e gerenciamento de dependências |
| `eframe` | 0.31.1 | Integração desktop com egui; preservar base atual |
| `egui` | Via `eframe::egui` | Widgets, layout, pintura personalizada |
| `sysinfo` | 0.40.5 | CPU e memória |
| `starship-battery` | 0.12.0 | Abstração candidata de sensores da bateria |
| `rusqlite` | 0.44.0 + `bundled` | SQLite incorporado |
| `thiserror` | 2.x | Erros tipados, quando útil |
| `log` + `env_logger` | 0.4.x / 0.11.x | Logs de diagnóstico |
| `tempfile` (dev) | 3.x | Bancos/arquivos isolados de teste |

Dependências são propostas, não uma árvore Cargo já resolvida. Confirmar MSRV (minimum supported Rust version) de todas as dependências diretas e transitivas; a candidata `rusqlite 0.44.0`, por exemplo, declara rust-version 1.89.0. A edição Rust 2024 por si só não garante compatibilidade com todas as crates. Determinar toolchain real com `rustc -Vv` e registrar em documentação após o spike; versionar `Cargo.lock` do PulseLab.

### 12.2. Manifesto preliminar

```toml
[package]
name = "pulselab"
version = "0.1.0"
edition = "2024"

[dependencies]
eframe = "0.31.1"
sysinfo = "0.40.5"
starship-battery = "0.12.0"
rusqlite = { version = "0.44.0", features = ["bundled"] }
thiserror = "2"
log = "0.4"
env_logger = "0.11"

[dev-dependencies]
tempfile = "3"
```

Se o spike de bateria falhar, substituir o backend candidato por outro suportado ou adaptador Linux, sem mudar o contrato de domínio. Gráficos podem começar com o painter egui; se for adotado `egui_plot`, confirmar sua dependência de egui antes de adicionar a versão. Evitar duas versões diferentes de egui para os widgets.

`serde`, `serde_json` e `csv` ficam para exportação/configuração posterior. Nenhum serviço Python/Node/React é necessário. Dependências gráficas nativas e ferramentas C/C++ exigidas pelo build variam conforme distribuição; identificar e documentar no README a partir do build real.

### 12.3. Procedimento de desenvolvimento (planejado)

A executar apenas depois de criada a pasta do novo projeto, sem interferir nos anteriores:

```bash
cd "Projeto - PulseLab"
rustc -Vv
cargo -V

# Primeira resolução de dependências, se Cargo.lock ainda não existir:
cargo check

# Verificação após gerar e revisar o Cargo.lock:
cargo check --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked

# Executar em ambiente gráfico:
cargo run --release --locked
```

Os comandos são roteiro de validação, não evidência de que o PulseLab já foi criado.

---

## 13. Tratamento de erros, privacidade e observabilidade

| Situação | Resposta esperada |
|---|---|
| CPU antes do aquecimento | “Aguardando”; não persistir zero fictício |
| Métrica inválida | Transformar em ausência de valor e logar razão |
| Bateria não encontrada | “Sem bateria”; demais coletores permanecem ativos |
| Sensor de bateria indisponível | “N/D”; tentar recuperação nas próximas coletas |
| Base inacessível, sem permissão, disco cheio ou bloqueio | Manter monitor ao vivo, mostrar histórico degradado; tentativa limitada de reabertura/recuperação com intervalo crescente (até 60 s), sem perder responsividade |
| Erro de migração ou versão desconhecida | Não sobrescrever nem rebaixar base; informar versão/erro |
| Fila cheia | Contabilizar amostras descartadas; não bloquear UI ou coletor |
| Worker encerrado inesperadamente | Atualizar status de desconexão do worker e registrar erro; não apresentar histórico como atualizado |
| Suspensão ou salto do relógio | Reiniciar janela de previsão quando necessário e deixar lacunas reais na série |

Erros de domínio distinguem falta de leitura, indisponibilidade de backend, entrada inválida, falha de persistência e falha de migração. Evitar `unwrap()`/`expect()` em hardware e I/O em execução normal.

Registrar níveis INFO/WARN/ERROR e mensagens suficientemente contextualizadas, sem expor dados pessoais. Persistência de logs em arquivo é opcional e, se adotada, deve possuir retenção. Dados do MVP permanecem locais, sem criptografia de banco específica por padrão; permissões normais do usuário devem limitar acesso. Não executar como root nem consultar dados de outros usuários sem necessidade.

---

## 14. Estratégia de testes

### 14.1. Testes unitários (determinísticos, sem hardware)

| ID | Componente | Cenários |
|---|---|---|
| T-01 | Modelo CPU/RAM | 0%, 100%, total zero, uso maior que total, NaN, infinito, conversão byte/GiB |
| T-02 | Estimador de bateria | Descarga válida, janela insuficiente, delta zero, aumento de carga, fonte conectada, carga zero, tempo inválido, mudança de estado/dispositivo, lacuna/suspensão |
| T-03 | Buffer de histórico | Limite 60, descarte do ponto mais antigo, preservação de ordem e lacunas |
| T-04 | Estatísticas | Média e pico com nulos, histórico vazio, somente zeros válidos, todos indisponíveis |
| T-05 | Telemetria | Scheduler com relógio/sensor falso, cadência mínima, sem duplicar snapshot em persistência |
| T-06 | Estados e erros | Ausência de bateria, sensor indisponível, leitura vencida, armazenamento degradado |

Introduzir interfaces simples de coleta (por exemplo, `BatteryProvider`) e relógios simulados onde a dependência do ambiente prejudicar previsibilidade. Não exigir sensor real para `cargo test`.

### 14.2. Testes de integração

| ID | Cenário | Resultado esperado |
|---|---|---|
| T-07 | Abrir banco vazio e migrar duas vezes | Schema válido, migração idempotente por versionamento, sem duplicar objetos |
| T-08 | Inserir amostras e reabrir arquivo temporário | Dados persistem; valores e nulos são preservados |
| T-09 | Inserção duplicada e dados inválidos | Restrição bloqueia duplicação/inconsistência; amostra original preservada |
| T-10 | Consultar 1 h/24 h e limpeza de sete dias | Filtragem, estatísticas e retenção corretas com relógio simulado |
| T-11 | Falha do banco simulada, fila cheia | Worker/serviço informa a condição e a leitura continua; memória limitada |
| T-12 | Reinício de sessão e encerramento controlado | Sequências reiniciam em nova sessão sem colisões; registros confirmados persistem |
| T-13 | Versão futura do banco ou migração com falha | Arquivo não apagado e versão não adulterada |

SQLite em arquivo temporário para teste de reabertura e de falhas persistentes; SQLite em memória pode servir para testes de consulta isolados. Nunca usar o banco real dos projetos anteriores.

### 14.3. Testes manuais e de desempenho

- T-14 — testar em sessão gráfica real: abertura, resize 800 × 600, troca de períodos, contraste, dados ausentes e legibilidade em diferentes escalas.
- T-15 — validar notebook em fonte externa e em descarga, sem provocar descarga excessiva; verificar estados, autonomia opcional e retorno à alimentação. Testar máquina sem bateria (ou simulação controlada, sem alegar validação física).
- T-16 — comparar CPU/RAM com utilitários do sistema no mesmo período, respeitando diferenças de janela e definição; não exigir igualdade instantânea.
- T-17 — manter aberto por 10 minutos em release, registrar métricas da própria aplicação, intervalos e quantidade de amostras perdidas; registrar ambiente.
- T-18 — consultar históricos depois de fechar/reabrir, simular caminho de banco inacessível em fixture de teste, reconectar e verificar recuperação.
- T-19 — executar sem rede, confirmar que a coleta e leitura local permanecem utilizáveis.
- T-20 — revisar documentação, captura de tela da versão final e identidade visual em relação à imagem 4, após ela ser disponibilizada.

### 14.4. Evidências de qualidade

Guardar na documentação futura: versão Rust, distribuição, backend gráfico, resultados de checks e testes, duração e metodologia das medições, limitações observadas e capturas reais. Não declarar sistema multiplataforma testado sem evidência correspondente.

---

## 15. Roadmap e critérios de aceite

### 15.1. Etapas de implementação

Estimativa inicial de 6–9 sessões de 1,5–3 horas de trabalho focado (aproximadamente 9–27 h). Trata-se de planejamento, não prazo garantido; instalação de dependências, backend da bateria, ajuste visual e testes reais podem exigir tempo adicional.

| Etapa | Entrega | Estimativa em sessões | Dependência / condição de conclusão |
|---|---|---:|---|
| E0 — Preparação e spike | Confirmar toolchain, build inicial, leitura de bateria, referência visual | 1 | Aprovação de escopo; crate escolhida e testada no Linux |
| E1 — Fundação | Novo pacote, reutilização CPU/RAM, separação de módulos, snapshot, UI inicial | 1–2 | CPU/RAM reais; warm-up; arquitetura clara |
| E2 — Energia | Backend bateria, estados e estimativa de descarga | 1–2 | Testes unitários, ausência de bateria sem travamento |
| E3 — Telemetria e histórico | Workers, buffer vivo, SQLite, migração, consultas e retenção | 2 | Registro e consulta após reinício, falha degradada |
| E4 — Consolidação | Estatísticas, acabamento visual, testes de qualidade e documentação | 1–2 | Checklist MVP aprovado; 0.1.0 candidata |
| E5 — Evolução 0.2 | Disco, rede, processos, exportação e alertas | Posterior | Só após MVP funcional |

**Ordem pedagógica:** começar com reutilização consciente e testar módulo por módulo. Não antecipar cloud, aprendizado de máquina, arquitetura de microsserviços ou integração web no período de recesso.

### 15.2. Critérios de aceite do MVP (definition of done)

Todos os critérios seguintes devem ser atendidos ou marcados explicitamente como bloqueadores; critérios manuais precisam de evidências.

| ID | Critério verificável | Rastreabilidade |
|---|---|---|
| CA-01 | Nova aplicação em diretório próprio, executada com `cargo run --release --locked`, sem alterar projetos irmãos | RF-01 / RNF-06 |
| CA-02 | CPU exibe uso válido após aquecimento, modelo e CPUs lógicas quando disponíveis; dados reais variam com atividade | RF-02, RF-04 / T-01, T-05, T-16 |
| CA-03 | RAM apresenta GiB e percentual coerentes com bytes; total inválido exibe N/D | RF-03 / T-01, T-16 |
| CA-04 | Bateria apresenta carga, estado e fonte quando conhecidos, ou ausência/erro distintos. Estimativa indica origem e nunca inventa valor | RF-05, RF-06 / T-02, T-06, T-15 |
| CA-05 | Dashboard tem indicadores circulares e gráfico real de até 60 amostras, ajusta-se a 800 × 600 e a estética da imagem 4 é validada pelo autor | RF-07 / RNF-10 / T-03, T-14, T-20 |
| CA-06 | Após 30 s de coleta normal, há pelo menos duas amostras persistidas válidas como registros (sensores individuais podem estar nulos); reiniciar preserva histórico | RF-08, RF-09 / T-07, T-08, T-12, T-18 |
| CA-07 | Selecionar 1 h/24 h retorna dados do período correto, médias e picos de amostras válidas, com contagens; períodos vazios não fabricam zeros | RF-09, RF-10 / T-04, T-10 |
| CA-08 | Falha de bateria ou SQLite simulada não derruba a UI nem impede as métricas disponíveis; fila não cresce sem limite | RF-11 / RNF-02, RNF-04, RNF-05 / T-11, T-13, T-18 |
| CA-09 | Retenção de sete dias funciona em dados simulados e preserva registros recentes; sessão ativa não é eliminada | RF-12 / T-10 |
| CA-10 | Encerramento interrompe a coleta e fecha ou finaliza a persistência de modo controlado dentro da política documentada | RF-13 / T-12 |
| CA-11 | Formatação, Clippy, testes e build release passam; ferramentas e limitações documentadas | RNF-09 |
| CA-12 | Teste de 10 min registra duração, consumo e cadência; confrontar metas RNF-01 e RNF-03 e registrar qualquer desvio antes de considerar o MVP aceito | RNF-01, RNF-03 / T-17 |
| CA-13 | Aplicação funciona offline sem credenciais, banco fora do código-fonte e sem envio de dados | RNF-07, RNF-11 / T-19 |
| CA-14 | README próprio com objetivos, instalação, arquitetura, origem dos componentes, captura real, limitações e licença/créditos | RNF-08 / T-20 |

### 15.3. Entregáveis esperados da versão 0.1.0

- Código Rust em `Projeto - PulseLab/`.
- Manifesto, lockfile, migração SQL e testes.
- README com instruções Linux verificadas e capturas reais.
- Especificação revisada e notas de decisões técnicas.
- Evidências de teste manual e de desempenho.
- Versão de portfólio executável localmente e utilizável sem internet após instalação.

Não se exige instalador multiplataforma, deploy web ou integração em nuvem na primeira versão.

---

## 16. Riscos, decisões e possibilidades de evolução

### 16.1. Registro de decisões (ADR resumido)

| Decisão | Escolha | Justificativa | Alternativa |
|---|---|---|---|
| ADR-01 | Novo diretório independente | Preservar experimentos e mostrar evolução no portfólio | Renomear projeto anterior, rejeitado neste escopo |
| ADR-02 | Monólito modular Rust | Um processo e responsabilidades bem definidas | Rust + Python/React, postergado pela complexidade |
| ADR-03 | eframe/egui | Reaproveitar renderização nativa atual | Tauri/web ou outro toolkit, sem necessidade imediata |
| ADR-04 | sysinfo e abstração de bateria separada | Reaproveitar CPU/RAM e isolar backend específico | Leitura manual de todas as métricas, desnecessária |
| ADR-05 | SQLite local, worker único | Sem servidor/credenciais, consultas simples | MySQL/Supabase dual-write, maior complexidade |
| ADR-06 | 1 s ao vivo, 10 s persistido, 7 dias de retenção | Limitar custo e volume, mantendo histórico útil | Persistir todos os frames ou retenção ilimitada |
| ADR-07 | Linux primeiro | Reduzir risco de compatibilidade do hardware | Certificar várias plataformas desde início |
| ADR-08 | Valores opcionais e estados explícitos | Não confundir ausência, erro, aquecimento e zero | Sentinelas -1 ou zeros artificiais |

### 16.2. Riscos

| Risco | Impacto | Mitigação |
|---|---|---|
| Backend gráfico não compila/abre na distribuição alvo | Alto | Spike E0; atualizar dependências somente com teste de regressão |
| Bateria expõe informações incompletas | Alto | Interface de backend, opcionais, fallback Linux; exibir N/D |
| Primeira medição de CPU imprecisa | Médio | Segunda leitura após mínimo da API, warm-up explícito |
| SQLite bloqueado ou indisponível | Médio | Worker dedicado, timeout, fila limitada, feedback |
| Crescimento de histórico | Médio | Retenção e agregação; limites de renderização |
| Estimativa de autonomia instável | Médio | Preferência pelo sistema, janela mínima, reset em transições e rótulo estimativo |
| Monitor impacta o próprio desempenho | Médio | Refresh seletivo, release, medir CPU/RSS e ajustar |
| Escopo excessivo para o recesso | Alto | MVP limitado; adiar disco/rede/processos e nuvem |
| Referência estética incompleta | Médio | Revalidar imagem 4 antes da aprovação do layout; tema modular |
| Dependências Rust incompatíveis entre si | Alto | Cargo check, cargo tree, toolchain/documentação e lockfile revisado |

### 16.3. Evolução posterior

- 0.2: disco, rede, lista de processos, exportação CSV/JSON e alertas configuráveis.
- 0.3: comparação de sessões, padrões de utilização e painéis adicionais, estimativa de descarga com mais evidências.
- 0.4+: eventual suporte Windows/macOS, distribuição empacotada, modo de coleta em background se houver necessidade explícita.
- Sincronização remota ou Python de análise: somente após definir propósito, autorização do usuário, privacidade, autenticação e requisitos de confiabilidade.

### 16.4. Pendências antes de codificar

- Aprovar escopo do MVP, decisões ADR e prazo realista de sessões.
- Recuperar/revisar a quarta imagem e validar estética, proporções e hierarquia.
- Confirmar sistema/distribuição, versão Rust e suporte a sensores da máquina.
- Confirmar compatibilidade de crates e versão SQLite efetivamente incorporada.
- Definir licença aplicável e atribuições antes de eventual publicação.
- Obter autorização explícita antes de criar arquivos/branches/commits no GitHub.

---

## 17. Referências técnicas

### Repositório e arquivos de origem

- [README geral — Projetos_Ferias](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/README.md)
- [Terminal de Monitoramento — documentação](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Terminal%20de%20Monitoramento/README.md)
- [Terminal de Monitoramento — Cargo.toml](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Terminal%20de%20Monitoramento/Cargo.toml)
- [Terminal de Monitoramento — main.rs](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Terminal%20de%20Monitoramento/src/main.rs)
- [Terminal de Monitoramento — cpu.rs](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Terminal%20de%20Monitoramento/src/system/cpu.rs)
- [Terminal de Monitoramento — memory.rs](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Terminal%20de%20Monitoramento/src/system/memory.rs)
- [Captura de tela original — exhibiting](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Terminal%20de%20Monitoramento/src/system/exhibiting)
- [Monitoramento de Bateria — documentação](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Monitoramento%20de%20Bateria/README.md)
- [Monitoramento de Bateria — core/battery.py](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Monitoramento%20de%20Bateria/core/battery.py)
- [Monitoramento de Bateria — core/models.py](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Monitoramento%20de%20Bateria/core/models.py)
- [Monitoramento de Bateria — db/repository.py](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Monitoramento%20de%20Bateria/db/repository.py)
- [Monitoramento de Bateria — ui/app.py](https://github.com/douglasmasuzzo/Projetos_Ferias/blob/main/Projeto%20-%20Monitoramento%20de%20Bateria/ui/app.py)

### Documentação técnica consultada

- [sysinfo — System e refresh_cpu_usage](https://docs.rs/sysinfo/latest/sysinfo/struct.System.html)
- [sysinfo — intervalo mínimo de CPU](https://docs.rs/sysinfo/latest/sysinfo/constant.MINIMUM_CPU_UPDATE_INTERVAL.html)
- [eframe 0.31.1 — integração nativa egui](https://docs.rs/eframe/0.31.1/eframe/)
- [egui — Context e atualização](https://docs.rs/egui/latest/egui/struct.Context.html) (consultar assinatura da versão adotada na implementação)
- [starship-battery — suporte de plataformas e tipos](https://docs.rs/starship-battery/latest/starship_battery/)
- [rusqlite — API e uso de SQLite](https://docs.rs/rusqlite/latest/rusqlite/)
- [rusqlite — recurso bundled e versões](https://docs.rs/crate/rusqlite/latest)
- [SQLite — Write-Ahead Logging](https://sqlite.org/wal.html)
- [egui_plot 0.32.1 — referência para avaliação futura](https://docs.rs/egui_plot/0.32.1/egui_plot/)

---

**Conclusão:** PulseLab 0.1.0 é uma proposta de evolução dos experimentos já versionados para um monitor desktop local, integrado, testável e documentado. A prioridade não é quantidade de métricas, e sim completar uma trajetória de engenharia de software: sensor → modelo → coleta → interface → persistência → análise. O escopo, as versões candidatas e os alvos de desempenho/compatibilidade serão validados durante a implementação. Qualquer alteração no repositório depende de autorização explícita.
