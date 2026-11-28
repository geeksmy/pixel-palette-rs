<script setup>
defineProps({
  title: { type: String, default: '' },
  sub: { type: String, default: '' },
  icon: { type: String, default: '' }
})
</script>

<template>
  <div class="page">
    <header v-if="title" class="pg-head">
      <h1 class="page-title">
        <span v-if="icon" class="pg-icon">{{ icon }}</span>{{ title }}
      </h1>
      <p v-if="sub" class="page-sub">{{ sub }}</p>
      <slot name="head" />
    </header>
    <slot />
  </div>
</template>

<style scoped>
.pg-head {
  margin-bottom: 4px;
}
.pg-icon {
  margin-right: 6px;
}
</style>
