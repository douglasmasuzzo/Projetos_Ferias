# Waves of Focus

Rádio de ambientes visuais e sonoros para foco e relaxamento. O app apresenta **4 estações** com vídeos incorporados do YouTube, identidade visual própria e preferências salvas localmente. Quando um vídeo falha, o app oferece uma alternativa ambiente local.

## Estações

| Estação | Reprodução |
| --- | --- |
| Céu Lofi | **Above the Clouds** — Fantasy Lofi Lounge |
| Cidade à noite (chuva) | **Shibuya After Dark – Lofi Rain & Cozy Neon Balcony Nights \| 4K** — Shibuya After Rain |
| Chuva Lofi | **Lofi Rain Ambience** — 90's City Night |
| Cyberpunk (chuva neon) | **Neon Cyberpunk City Rain** — Lofi Ambient |

> A disponibilidade e a permissão de incorporação dos vídeos podem mudar. Se um vídeo falhar,
> a estação troca para uma animação e áudio ambiente locais. Não é necessário procurar outra URL.
> O áudio local começa após uma ação do usuário, conforme as regras de autoplay do navegador.

## Funcionalidades

- **Player dividido por estações**: prev/next com wraparound, chips de seleção e atalhos de teclado (`Espaço` play/pause, `←`/`→` trocar estação)
- **Player customizado**: play/pause, volume com mute, sem depender dos controles nativos do embed
- **Tratamento de falhas**: fallback local se o vídeo falhar ou não começar a tocar após uma tentativa
- **Modo ambiente local**: cenas animadas em CSS e ruído ambiente sintetizado com Web Audio API
- **Cidade à noite**: vídeo de Shibuya com fallback ambiente local
- **Metadados**: estação, título e artista do vídeo, com link para assistir no YouTube quando aplicável
- **Persistência**: estação e volume salvos no `localStorage`
- **Acessibilidade**: overlays com `role`/`aria`, foco visível e suporte a `prefers-reduced-motion`
- **Layout responsivo**: suporte a telas móveis em retrato e paisagem, tablets e desktops

## Stack

- [React 18](https://react.dev/) + [Vite](https://vitejs.dev/)
- [YouTube IFrame Player API](https://developers.google.com/youtube/iframe_api_reference)
- CSS puro (glassmorphism, gradientes por ambiente)

## Como rodar localmente

```bash
npm install
npm run dev
```

## Build de produção

```bash
npm run build
npm run preview
```

## Qualidade

```bash
npm run lint
npm run build
```

## Estrutura

```
src/
  components/
    FocusPlayer.jsx         # Orquestrador: estações, navegação, atalhos
    PlayerFrame.jsx         # Player, cena local e estados de reprodução
    PlayerControls.jsx      # Play/pause, prev/next, volume + mute
    EnvironmentSelector.jsx # Chips de seleção de estação
    AmbientScene.jsx        # Animações locais de cada ambiente
    icons.jsx               # Ícones SVG (sem dependências externas)
  hooks/
    useAmbientAudio.js      # Áudio ambiente gerado com Web Audio API
    useYouTubePlayer.js     # Integração robusta com a YouTube IFrame API
    useLocalStorage.js      # Persistência de preferências
  constants.js              # Catálogo de estações e configuração local/YouTube
  App.jsx / App.css
  main.jsx / index.css
public/
  favicon.svg               # Favicon original (waves)
```

## Observações

- Os vídeos e metadados das estações ficam configurados em `src/constants.js`.
- Vídeos externos podem deixar de funcionar; nesse caso, o fallback local mantém a estação utilizável.

## Possíveis evoluções

- Temporizador Pomodoro sobreposto ao player
- Modo tela cheia dedicado
- Sondagem automática das estações (health check) com badge de "fora do ar"
- Sons ambiente adicionais mixáveis (não só um vídeo por vez)