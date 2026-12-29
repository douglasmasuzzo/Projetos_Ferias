# Projetos de Ferias

Colecao de projetos praticos desenvolvidos para estudar desenvolvimento de software em diferentes tecnologias e niveis de arquitetura.

O repositorio comeca com exercicios de HTML, CSS e JavaScript e evolui para aplicacoes completas com APIs, bancos de dados, interfaces graficas, sistemas em nuvem e arquitetura modular.

## Projetos desenvolvidos

| Projeto | Area | Tecnologias | Status |
| --- | --- | --- | --- |
| [Animação - Bateria](./Projeto%20-%20Anima%C3%A7%C3%A3o%20(%20Bateria%20)/) | Front-end | HTML, CSS | Concluido |
| [Animação - Botão](./Projeto%20-%20Anima%C3%A7%C3%A3o%20(%20Bot%C3%A3o%20)/) | Front-end | HTML, CSS, JavaScript | Concluido |
| [Gerenciamento de Cursos](./Projeto%20-%20Gerenciamento%20de%20Cursos/) | Back-end / API REST | Node.js, Express, MySQL, CORS | Concluido |
| [Gerenciamento de Senhas](./Projeto%20-%20Gerenciamento%20de%20Senhas/) | Front-end | HTML, CSS, JavaScript | Concluido |
| [Interface Database](./Projeto%20-%20Interface%20Database/InterfaceCursos/) | Cliente desktop / API | Java, Swing, HttpClient, REST/JSON | Concluido |
| [Karaokê Premium](./Projeto%20-%20Karaok%C3%AA%20Premium/) | Desktop / Terminal | Python, MPV, yt-dlp, Pytest | Concluido |
| [Monitoramento de Bateria](./Projeto%20-%20Monitoramento%20de%20Bateria/) | Desktop / Dados | Python, Tkinter, MySQL, Supabase | Concluido |
| [Planejamento Semanal](./Projeto%20-%20Planejamento%20Semanal/) | Full-stack front-end | React, Vite, Supabase | Concluido |
| [PulseLab](./Projeto%20-%20PulseLab/) | Desktop / Monitoramento de sistema | Rust, eframe, egui, sysinfo, SQLite | Concluído |
| [Portfólio Web](./Projeto%20-%20Portf%C3%B3lio%20Web/) | Front-end / SPA | Vue 3, Vite | Concluido |
| [Verificador de Senhas](./Projeto%20-%20Verificador%20de%20Senhas/) | Front-end | HTML, CSS, JavaScript | Concluido |
| [Waves of Focus](./Projeto%20-%20Waves%20of%20Focus/) | Front-end / Player | React, Vite, YouTube API, Web Audio | Concluido |

## Destaques por projeto

### Front-end e interfaces

- **Animação - Bateria:** ilustracao de bateria construida apenas com HTML e CSS.
- **Animação - Botão:** botao interativo com efeito visual calculado a partir da posicao do cursor.
- **Gerenciamento de Senhas:** gera uma senha aleatoria e permite copiar o valor para a area de transferencia.
- **Verificador de Senhas:** interface com quatro campos para validar uma senha fixa definida no JavaScript.
- **Portfólio Web:** SPA em Vue 3 que apresenta os projetos do repositório, com busca por nome/tecnologia, filtros por categoria e links para os respectivos códigos-fonte.
- **Planejamento Semanal:** organiza atividades por dia e periodo, permite tipos personalizados e prioridades e sincroniza dados com Supabase.
- **Waves of Focus:** radio visual com estações, player customizado, Web Audio, persistencia local e fallback ambiente.

### Back-end e integracao

- **Gerenciamento de Cursos:** API REST em Node.js com Express, MySQL, CORS, Helmet, rotas e controllers organizados.
- **Interface Database:** aplicacao Java com Swing que consome a API de cursos e converte JSON em objetos Java.
- **Monitoramento de Bateria:** coleta dados com `psutil`, persiste no MySQL e no Supabase e mostra o estado em uma interface Tkinter.

### Sistemas e terminal

- **PulseLab:** aplicativo desktop em Rust que monitora CPU, memoria e bateria, persiste amostras localmente em SQLite e apresenta historico com graficos e estatisticas.
- **Karaokê Premium:** sincroniza letras LRC com audio reproduzido pelo MPV, oferece busca interativa e memoriza ajustes de sincronizacao por musica.

## Tecnologias utilizadas

| Categoria | Tecnologias |
| --- | --- |
| Front-end | HTML5, CSS3, JavaScript, React 18, Vue 3, Vite |
| Back-end | Node.js, Express 5 |
| Linguagens | JavaScript, Python, Java, Rust |
| Bancos de dados | SQLite, MySQL, Supabase/PostgreSQL |
| Integracao | REST, JSON, HttpClient, YouTube IFrame API |
| Interfaces | eframe/egui, Swing, Tkinter, CSS responsivo, interface de terminal |
| Ferramentas | npm, Cargo, pip, Pytest, Git |

## Como executar os projetos

Cada projeto possui suas dependencias e configuracoes proprias. Os comandos abaixo cobrem os principais grupos.

### Projetos estaticos

Abra o `index.html` diretamente em um navegador ou use uma extensao de servidor local no VS Code:

- `Projeto - Animação ( Bateria )`
- `Projeto - Animação ( Botão )`
- `Projeto - Gerenciamento de Senhas`
- `Projeto - Verificador de Senhas`

### Gerenciamento de Cursos

Configure o MySQL e as variaveis de ambiente no projeto antes da execucao.

```bash
cd "Projeto - Gerenciamento de Cursos"
npm install
node index.js
```

API local: `http://localhost:3000/cursos`

### Interface Java

Com o JDK instalado e a API do Gerenciamento de Cursos em execucao:

```bash
cd "Projeto - Interface Database/InterfaceCursos"
javac -d out src/br/com/interfacecurso/**/*.java
java -cp out br.com.interfacecurso.app.Main
```

### Aplicacoes React

```bash
cd "Projeto - Planejamento Semanal"
npm install
npm run dev
```

```bash
cd "Projeto - Waves of Focus"
npm install
npm run dev
```

Os projetos React podem ser verificadas com:

```bash
npm run lint
npm run build
```

### Portfólio Web

```bash
cd "Projeto - Portfólio Web"
npm install
npm run dev
```

Para validar a versão estática de produção:

```bash
npm run build
npm run preview
```

### Monitoramento de Bateria

```bash
cd "Projeto - Monitoramento de Bateria"
pip install -r requirements.txt
python main.py
```

O projeto usa variaveis de ambiente para MySQL e Supabase. Veja o README interno para os detalhes de configuracao.

### Karaokê Premium

```bash
cd "Projeto - Karaokê Premium"
pip install syncedlyrics python-dotenv pytest yt-dlp
python main.py
```

Executar testes:

```bash
python -m pytest
```

O projeto depende de um player MPV configuravel por variavel de ambiente.

### PulseLab

```bash
cd "Projeto - PulseLab"
cargo run
```

Para executar os testes do projeto:

```bash
cargo test
```

## Estrutura do repositorio

```text
Projetos_Ferias/
├── Projeto - Animação ( Bateria )/
├── Projeto - Animação ( Botão )/
├── Projeto - Gerenciamento de Cursos/
├── Projeto - Gerenciamento de Senhas/
├── Projeto - Interface Database/
├── Projeto - Karaokê Premium/
├── Projeto - Monitoramento de Bateria/
├── Projeto - Planejamento Semanal/
├── Projeto - PulseLab/
├── Projeto - Portfólio Web/
├── Projeto - Verificador de Senhas/
└── Projeto - Waves of Focus/
```

## Objetivos de estudo

- praticar estrutura semantica e responsividade
- consolidar JavaScript basico e manipulacao do DOM
- construir componentes reutilizaveis em React
- aplicar arquitetura em camadas
- consumir e construir APIs REST
- integrar aplicacoes em diferentes linguagens
- utilizar bancos relacionais e servicos em nuvem
- trabalhar com interfaces desktop, terminal e web
- aplicar variaveis de ambiente, testes e controle de versoes

## Licenca

Consulte o arquivo [LICENSE](./LICENSE) para os termos de uso do repositorio.
