<script setup>
import { computed, ref } from 'vue'
import ProjectCard from './components/ProjectCard.vue'
import { categories, projects } from './data/projects.js'

const activeCategory = ref('Todos')
const searchQuery = ref('')

const filteredProjects = computed(() => {
  const query = searchQuery.value.trim().toLocaleLowerCase('pt-BR')

  return projects.filter((project) => {
    const matchesCategory =
      activeCategory.value === 'Todos' || project.category === activeCategory.value
    const searchableText = [
      project.name,
      project.description,
      project.category,
      ...project.technologies,
    ]
      .join(' ')
      .toLocaleLowerCase('pt-BR')

    return matchesCategory && (!query || searchableText.includes(query))
  })
})

const sourceUrl = (path) =>
  `https://github.com/douglasmasuzzo/Projetos_Ferias/tree/main/${path
    .split('/')
    .map(encodeURIComponent)
    .join('/')}`
</script>

<template>
  <div class="portfolio-shell">
    <header class="site-header">
      <a class="wordmark" href="#inicio" aria-label="Portfólio, início">
        <span class="wordmark-mark" aria-hidden="true">p.</span>
        <span>projetos<span class="wordmark-dot">/</span>ferias</span>
      </a>

      <nav class="site-nav" aria-label="Navegação principal">
        <a href="#apresentacao">Apresentação</a>
        <a href="#projetos">Projetos</a>
        <a href="#sobre">Sobre o acervo</a>
        <a
          class="nav-github"
          href="https://github.com/douglasmasuzzo/Projetos_Ferias"
          target="_blank"
          rel="noreferrer"
        >
          GitHub <span aria-hidden="true">↗</span>
        </a>
      </nav>
    </header>

    <main>
      <section id="inicio" class="hero">
        <div class="hero-copy">
          <p class="eyebrow"><span class="eyebrow-line"></span> Perfil profissional</p>
          <h1>Suporte técnico.<br /><span>Na prática.</span></h1>
          <p class="hero-description">
            Atuação em unidades escolares no suporte a docentes e estudantes, com foco no
            uso de dispositivos e na organização de rotinas operacionais.
          </p>
          <a class="hero-link" href="#apresentacao">
            Minha experiência <span aria-hidden="true">↓</span>
          </a>
        </div>

        <div class="hero-art" aria-hidden="true">
          <div class="orbit orbit-one"></div>
          <div class="orbit orbit-two"></div>
          <div class="orbit orbit-three"></div>
          <div class="art-center">
            <span class="art-bracket">{</span>
            <span class="art-spark">✳</span>
            <span class="art-bracket">}</span>
          </div>
          <span class="art-label art-label-top">curiosidade</span>
          <span class="art-label art-label-bottom">→ construção</span>
          <span class="art-dot art-dot-one"></span>
          <span class="art-dot art-dot-two"></span>
        </div>

        <div class="hero-foot">
          <span>Apoio a docentes e estudantes</span>
          <span>Dispositivos · Operação · Processos</span>
        </div>
      </section>

      <section id="apresentacao" class="person-section" aria-labelledby="person-title">
        <div class="person-mark" aria-hidden="true">DM</div>
        <div class="person-content">
          <p class="eyebrow"><span class="eyebrow-line"></span> Experiência profissional</p>
          <h2 id="person-title">Suporte técnico em unidades escolares</h2>
          <p>
            No PROATI, apoio docentes e estudantes no uso de dispositivos e periféricos.
            Organizo a preparação e conferência de kits, registro ocorrências e documento
            rotinas para melhorar a disponibilidade dos equipamentos e agilizar o atendimento.
          </p>
        </div>
        <a
          class="linkedin-link"
          href="https://www.linkedin.com/in/douglas-masuzzo/"
          target="_blank"
          rel="noreferrer"
        >
          Meu perfil no LinkedIn <span aria-hidden="true">↗</span>
        </a>
      </section>

      <section id="projetos" class="projects-section">
        <div class="section-heading">
          <div>
            <p class="eyebrow"><span class="eyebrow-line"></span> O acervo</p>
            <h2>Projetos em destaque<span class="heading-period">.</span></h2>
          </div>
          <p class="section-count">
            <span>{{ filteredProjects.length.toString().padStart(2, '0') }}</span>
            / {{ projects.length.toString().padStart(2, '0') }} projetos
          </p>
        </div>

        <div class="project-tools">
          <div class="category-list" role="group" aria-label="Filtrar por categoria">
            <button
              v-for="category in categories"
              :key="category"
              type="button"
              class="category-button"
              :class="{ 'is-active': activeCategory === category }"
              :aria-pressed="activeCategory === category"
              @click="activeCategory = category"
            >
              {{ category }}
            </button>
          </div>
          <label class="search-box">
            <span class="search-icon" aria-hidden="true">⌕</span>
            <span class="visually-hidden">Buscar projetos</span>
            <input
              v-model="searchQuery"
              type="search"
              placeholder="Buscar projeto ou tecnologia"
            />
          </label>
        </div>

        <div v-if="filteredProjects.length" class="project-grid">
          <ProjectCard
            v-for="(project, index) in filteredProjects"
            :key="project.name"
            :project="project"
            :number="String(index + 1).padStart(2, '0')"
            :source-url="sourceUrl(project.path)"
          />
        </div>
        <p v-else class="empty-state" role="status">
          Nenhum projeto encontrado. Tente outra busca ou categoria.
        </p>
      </section>

      <section id="sobre" class="about-section">
        <div class="about-mark" aria-hidden="true">+</div>
        <div>
          <p class="eyebrow"><span class="eyebrow-line"></span> Sobre o acervo</p>
          <h2>Aprender fazendo.<br /><span>Melhorar sempre.</span></h2>
        </div>
        <p class="about-copy">
          Este portfólio reúne projetos independentes de diferentes áreas. Cada cartão leva
          ao código-fonte original; as aplicações continuam em seus próprios diretórios e
          ciclos de desenvolvimento.
        </p>
      </section>
    </main>

    <footer class="site-footer">
      <a class="wordmark footer-wordmark" href="#inicio">
        <span class="wordmark-mark" aria-hidden="true">p.</span>
        <span>projetos<span class="wordmark-dot">/</span>ferias</span>
      </a>
      <span>Suporte técnico · Operação de dispositivos · Melhoria contínua</span>
      <a
        class="footer-link"
        href="https://www.linkedin.com/in/douglas-masuzzo/"
        target="_blank"
        rel="noreferrer"
      >
        LinkedIn <span aria-hidden="true">↗</span>
      </a>
      <a
        class="footer-link"
        href="https://github.com/douglasmasuzzo/Projetos_Ferias"
        target="_blank"
        rel="noreferrer"
      >
        GitHub <span aria-hidden="true">↗</span>
      </a>
    </footer>
  </div>
</template>
