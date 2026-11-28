<script setup>
import { ref, watch, shallowRef, defineAsyncComponent, onUnmounted, computed } from 'vue'
import { loadTab, tabById } from '../lib/tabs'
import { state } from '../lib/state'

/**
 * Tab 宿主 —— 对齐 Qt 版 MainWindow 的懒加载 + 冷 Tab 回收：
 *   · 首次访问才创建组件（defineAsyncComponent + 动态 import）
 *   · 切走后超过 coldTabThresholdSec 秒且超出 maxColdTabs 数量就卸载
 */
const cache = ref(new Map()) // id -> { comp, lastVisit }
const current = shallowRef(null)
const loading = ref(false)

const COLD_MS = computed(() => (state.settings.cold_tab_threshold_sec || 300) * 1000)
const MAX_COLD = computed(() => state.settings.max_cold_tabs || 5)

function ensure(id) {
  if (!cache.value.has(id)) {
    const meta = tabById(id)
    if (!meta) return null
    const loader = loadTab(meta.key)
    if (!loader) return null
    const comp = defineAsyncComponent({
      loader,
      delay: 60,
      timeout: 20000
    })
    cache.value.set(id, { comp, lastVisit: Date.now() })
  }
  const entry = cache.value.get(id)
  entry.lastVisit = Date.now()
  return entry.comp
}

async function show(id) {
  loading.value = true
  const comp = ensure(id)
  current.value = comp
  loading.value = false
}

watch(
  () => state.activeTab,
  (id) => show(id),
  { immediate: true }
)

/* 每 30s 巡检一次，回收冷 Tab（保留当前 Tab） */
const timer = setInterval(() => {
  const now = Date.now()
  const active = state.activeTab
  const cold = [...cache.value.entries()]
    .filter(([id]) => id !== active && now - cache.value.get(id).lastVisit > COLD_MS.value)
    .sort((a, b) => a[1].lastVisit - b[1].lastVisit)
  const over = cache.value.size - 1 - MAX_COLD.value
  if (over <= 0) return
  for (const [id] of cold.slice(0, over)) cache.value.delete(id)
}, 30000)
onUnmounted(() => clearInterval(timer))

const meta = computed(() => tabById(state.activeTab))
</script>

<template>
  <main class="tabhost">
    <div v-if="loading" class="th-loading">载入中…</div>
    <component v-else-if="current" :is="current" :key="state.activeTab" />
    <div v-else class="empty" style="margin: 24px">
      <div class="big">🧩</div>
      <div>「{{ meta ? meta.title : '这个页面' }}」还没有实现</div>
      <div class="muted">对应源文件 ui/tabs/{{ meta ? meta.key : '' }}.vue</div>
    </div>
  </main>
</template>

<style scoped>
.tabhost {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  background: var(--bg);
  position: relative;
}
.th-loading {
  padding: 30px;
  color: var(--text-dim);
  font-size: 13px;
}
</style>
