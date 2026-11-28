<script setup>
/**
 * 图片拖放入口（Tauri 2）。
 *
 * Tauri 2 默认 `dragDropEnabled: true` 会拦下 HTML5 的 drop 事件，
 * 文件路径只能从 `getCurrentWebview().onDragDropEvent` 拿到，
 * 所以这里同时保留浏览器兜底（e.dataTransfer.files）。
 */
import { ref, onMounted, onUnmounted } from 'vue'
import api from '../../lib/api'
import { pickImage } from '../../lib/util'

const props = defineProps({
  label: { type: String, default: '把图片拖到这里，或点击选择' },
  height: { type: Number, default: 180 },
  accept: { type: String, default: '' } // 预留：只接受特定后缀
})
const emit = defineEmits(['loaded'])

const busy = ref(false)
const dragOver = ref(false)
const err = ref('')

async function openDialog() {
  try {
    const path = await pickImage()
    if (!path) return
    await load(path)
  } catch (e) {
    err.value = String(e)
  }
}

async function load(path) {
  if (!path) return
  busy.value = true
  err.value = ''
  try {
    const img = await api.image.loadImage(path)
    emit('loaded', img)
  } catch (e) {
    err.value = String(e)
  } finally {
    busy.value = false
  }
}

/* ---- Tauri 原生拖放 ---- */
let unlisten = null
onMounted(async () => {
  try {
    const { getCurrentWebview } = await import('@tauri-apps/api/webview')
    unlisten = await getCurrentWebview().onDragDropEvent((ev) => {
      const p = ev.payload
      if (p.type === 'over' || p.type === 'enter') dragOver.value = true
      else if (p.type === 'leave') dragOver.value = false
      else if (p.type === 'drop') {
        dragOver.value = false
        const first = (p.paths || [])[0]
        if (first) load(first)
      }
    })
  } catch {
    /* 非 Tauri 环境忽略 */
  }
})
onUnmounted(() => {
  if (unlisten) unlisten()
})

/* ---- 浏览器兜底 ---- */
function onDrop(e) {
  dragOver.value = false
  const f = e.dataTransfer?.files?.[0]
  if (!f) return
  if (f.path) load(f.path)
}

defineExpose({ openDialog, load })
</script>

<template>
  <div
    class="drop"
    :class="{ over: dragOver, busy }"
    :style="{ minHeight: height + 'px' }"
    @click="openDialog"
    @dragover.prevent="dragOver = true"
    @dragleave="dragOver = false"
    @drop.prevent="onDrop"
  >
    <div class="d-icon">🖼</div>
    <div class="d-label">{{ busy ? '读取中…' : label }}</div>
    <div class="d-hint">PNG / JPG / BMP / WEBP / GIF</div>
    <div v-if="err" class="d-err">{{ err }}</div>
  </div>
</template>

<style scoped>
.drop {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border: 1px dashed var(--border);
  border-radius: var(--radius-card);
  background: var(--bg-alt);
  cursor: pointer;
  transition: border-color 0.12s, background 0.12s;
  padding: 18px;
  text-align: center;
}
.drop:hover,
.drop.over {
  border-color: var(--accent);
  background: var(--hover-bg);
}
.drop.busy {
  cursor: progress;
}
.d-icon {
  font-size: 1.8em;
  opacity: 0.65;
}
.d-label {
  font-size: 13px;
  color: var(--text-2);
}
.d-hint {
  font-size: 11.5px;
  color: var(--text-dim);
}
.d-err {
  color: #e53935;
  font-size: 12px;
  margin-top: 4px;
  max-width: 100%;
  word-break: break-all;
}
</style>
