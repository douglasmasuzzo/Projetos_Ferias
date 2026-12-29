<script setup>
defineProps({
  project: {
    type: Object,
    required: true,
  },
  number: {
    type: String,
    required: true,
  },
  sourceUrl: {
    type: String,
    required: true,
  },
})
</script>

<template>
  <article class="project-card" :class="`tone-${project.tone}`">
    <div class="card-topline">
      <span class="card-number">{{ number }}</span>
      <span class="card-category">{{ project.category }}</span>
    </div>

    <div class="project-mark" aria-hidden="true">
      <span>{{ project.mark }}</span>
      <span class="mark-corner"></span>
    </div>

    <div class="card-content">
      <h3>{{ project.name }}</h3>
      <p class="card-description">{{ project.description }}</p>
    </div>

    <ul class="technology-list" :aria-label="`Tecnologias de ${project.name}`">
      <li v-for="technology in project.technologies" :key="technology">
        {{ technology }}
      </li>
    </ul>

    <a
      class="project-link"
      :href="sourceUrl"
      target="_blank"
      rel="noreferrer"
      :aria-label="`Ver código-fonte de ${project.name} no GitHub`"
    >
      Ver código <span aria-hidden="true">↗</span>
    </a>
  </article>
</template>
