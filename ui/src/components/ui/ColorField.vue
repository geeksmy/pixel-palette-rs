<script setup>
/**
 * 颜色输入：色块 + 原生取色器 + HEX 文本框。
 * 值统一是 `#RRGGBB`（大写）。
 */
import { ref, watch, computed } from 'vue'

const props = defineProps({
  modelValue: { type: String, default: '#FF8C00' },
  label: { type: String, default: '' },
  showInput: { type: Boolean, default: true }
})
const emit = defineEmits(['update:modelValue'])

const text = ref(props.modelValue || '#FF8C00')

watch(
  () => props.modelValue,
  (v) => {
    if (v && v.toUpperCase() !== text.value.toUpperCase()) text.value = v.toUpperCase()
  }
)

const normalized = computed(() => (props.modelValue || '#000000').toUpperCase())

function commit(v) {
  let s = String(v || '').trim()
  if (!s.startsWith('#')) s = '#' + s
  if (/^#[0-9a-fA-F]{3}$/.test(s)) {
    s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3]
  }
  if (!/^#[0-9a-fA-F]{6}$/.test(s)) {
    text.value = normalized.value
    return
  }
  const up = s.toUpperCase()
  text.value = up
  emit('update:modelValue', up)
}

function onPicker(e) {
  commit(e.target.value)
}
</script>

<template>
  <label class="cf">
    <span v-if="label" class="cf-label">{{ label }}</span>
    <span class="cf-row">
      <span class="cf-swatch" :style="{ background: normalized }">
        <input class="cf-native" type="color" :value="normalized" @input="onPicker" />
      </span>
      <input
        v-if="showInput"
        class="input input-sm cf-text mono"
        :value="text"
        maxlength="7"
        spellcheck="false"
        @change="commit($event.target.value)"
        @keydown.enter="commit($event.target.value)"
      />
      <slot />
    </span>
  </label>
</template>

<style scoped>
.cf {
  display: inline-flex;
  flex-direction: column;
  gap: 3px;
}
.cf-label {
  font-size: 11.5px;
  color: var(--text-dim);
}
.cf-row {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.cf-swatch {
  position: relative;
  width: 26px;
  height: 26px;
  border-radius: 5px;
  border: 1px solid var(--border);
  cursor: pointer;
  flex: 0 0 auto;
  overflow: hidden;
}
.cf-native {
  position: absolute;
  inset: 0;
  opacity: 0;
  width: 100%;
  height: 100%;
  cursor: pointer;
  border: none;
  padding: 0;
}
.cf-text {
  width: 84px;
  font-size: 12px;
  text-align: center;
  letter-spacing: 0.3px;
}
</style>
