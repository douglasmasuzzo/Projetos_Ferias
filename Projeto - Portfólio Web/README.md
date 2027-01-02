# Portfólio Web

SPA em Vue 3 e Vite para apresentar os projetos deste repositório. O catálogo é mantido em `src/data/projects.js`; cada cartão aponta para o código-fonte original no GitHub, sem incorporar as aplicações ou suas dependências.

## Executar localmente

```bash
npm install
npm run dev
```

## Gerar a versão estática

```bash
npm run build
npm run preview
```

O resultado de produção é gerado em `dist/` e pode ser hospedado como site estático.

## Publicar no GitHub Pages

O workflow em `../.github/workflows/deploy-portfolio.yml` compila o portfólio ao enviar
alterações para `main`. Nas configurações do repositório, em **Settings → Pages → Build
and deployment**, selecione **GitHub Actions** como origem. Após a execução do workflow,
o site ficará disponível em <https://douglasmasuzzo.github.io/Projetos_Ferias/>.
