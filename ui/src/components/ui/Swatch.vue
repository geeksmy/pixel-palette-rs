<script setup>
import { computed } from 'vue'

const props = defineProps({
  color: { type: String, required: true },
  size: { type: [Number, String], default: 28 },
  title: { type: String, default: '' },
  showHex: { type: Boolean, default: false }
})
const emit = defineEmits(['pick'])

const style = computed(() => ({
  width: typeof props.size === 'number' ? props.size + 'px' : props.size,
  height: typeof props.size === 'number' ? props.size + 'px' : props.size,
  background: props.color
}))
</script>

<template>
  <div class="sw-wrap">
    <div class="swatch" :style="style" :title="title || color" @click="emit('pick', color)"></div>
    <span v-if="showHex" class="sw-hex mono">{{ color }}</span>
  </div>
</template>

<style scoped>
.sw-wrap {
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
}
.sw-hex {
  font-size: 10.5px;
  color: var(--text-dim);
}
</style>
