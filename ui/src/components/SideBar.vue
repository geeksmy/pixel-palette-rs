<script setup>
import { computed, ref } from 'vue'
import { TABS, TAB_GROUPS } from '../lib/tabs'
import { state, switchTab } from '../lib/state'

const collapsed = ref(false)
const openGroups = ref(
  Object.fromEntries(TAB_GROUPS.map((g) => [g, g === '常驻' || g === '光影']))
)

const filtered = computed(() => {
  const q = state.search.trim().toLowerCase()
  if (!q) return TABS
  return TABS.filter((t) => t.title.toLowerCase().includes(q) || t.key.toLowerCase().includes(q))
})

const grouped = computed(() => {
  const map = new Map()
  for (const g of TAB_GROUPS) map.set(g, [])
  for (const t of filtered.value) {
    if (!map.has(t.group)) map.set(t.group, [])
    map.get(t.group).push(t)
  }
  return [...map.entries()].filter(([, list]) => list.length > 0)
})

function toggle(g) {
  openGroups.value[g] = !openGroups.value[g]
}

function pick(id) {
  switchTab(id)
}

function isActive(id) {
  return state.activeTab === id
}
</script>

<template>
  <aside class="sidebar" :class="{ collapsed }">
    <div class="sb-head">
      <button v-if="!collapsed" class="sb-home" :class="{ active: state.activeTab === 0 }" @click="pick(0)">
        <span>🏠</span><span class="lbl">首页</span>
      </button>
      <button class="sb-collapse" :title="collapsed ? '展开' : '收起'" @click="collapsed = !collapsed">
        {{ collapsed ? '»' : '«' }}
      </button>
    </div>

    <div v-if="!collapsed" class="sb-search">
      <input v-model="state.search" class="input input-sm" placeholder="搜索功能…" />
    </div>

    <nav class="sb-list">
      <template v-for="[group, list] in grouped" :key="group">
        <button v-if="!collapsed" class="sb-group" @click="toggle(group)">
          <span class="caret" :class="{ open: openGroups[group] }">▸</span>
          <span>{{ group }}</span>
          <span class="cnt">{{ list.length }}</span>
        </button>
        <template v-if="collapsed || openGroups[group] || state.search">
          <button
            v-for="t in list"
            :key="t.id"
            class="sb-item"
            :class="{ active: isActive(t.id) }"
            :title="t.title"
            @click="pick(t.id)"
          >
            <span class="emoji">{{ t.title.split(' ')[0] }}</span>
            <span v-if="!collapsed" class="lbl">{{ t.title.split(' ').slice(1).join(' ') }}</span>
          </button>
        </template>
      </template>
      <div v-if="filtered.length === 0" class="sb-empty">没找到匹配的功能</div>
    </nav>

    <div v-if="!collapsed" class="sb-foot">
      <span class="muted">{{ TABS.length }} 个工具</span>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 196px;
  flex: 0 0 auto;
  display: flex;
  flex-direction: column;
  background: var(--bg-alt);
  border-right: 1px solid var(--border);
  overflow: hidden;
  transition: width 0.15s ease;
}
.sidebar.collapsed {
  width: 52px;
}
.sb-head {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 8px 8px 4px;
}
.sb-home {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 7px;
  border: 1px solid var(--border-soft);
  background: var(--card);
  color: var(--text);
  border-radius: var(--radius-btn);
  padding: 5px 9px;
  cursor: pointer;
  font-size: 13px;
}
.sb-home:hover {
  border-color: var(--accent);
  color: var(--accent);
  background: var(--hover-bg);
}
.sb-home.active {
  border-color: var(--accent);
  background: var(--accent-soft);
  color: var(--accent);
}
html[data-theme='dark'] .sb-home.active {
  background: #3a3020;
}
.sb-collapse {
  width: 26px;
  height: 28px;
  border: 1px solid var(--border-soft);
  background: var(--card);
  color: var(--text-dim);
  border-radius: 6px;
  cursor: pointer;
  font-size: 12px;
}
.sb-collapse:hover {
  color: var(--accent);
  border-color: var(--accent);
}
.sb-search {
  padding: 4px 8px 8px;
}
.sb-list {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 0 6px 10px;
}
.sb-group {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 5px;
  border: none;
  background: transparent;
  color: var(--text-dim);
  font-size: 11.5px;
  padding: 8px 6px 4px;
  cursor: pointer;
  text-align: left;
}
.sb-group:hover {
  color: var(--accent);
}
.caret {
  display: inline-block;
  transition: transform 0.12s;
  font-size: 9px;
}
.caret.open {
  transform: rotate(90deg);
}
.cnt {
  margin-left: auto;
  opacity: 0.6;
}
.sb-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  border: none;
  background: transparent;
  color: var(--text-2);
  padding: 5px 8px;
  border-radius: 6px;
  cursor: pointer;
  font-size: 12.5px;
  text-align: left;
  white-space: nowrap;
  overflow: hidden;
}
.sb-item:hover {
  background: var(--hover-bg);
  color: var(--accent);
}
.sb-item.active {
  background: var(--accent);
  color: #fff;
  font-weight: 500;
}
.emoji {
  width: 16px;
  text-align: center;
  flex: 0 0 auto;
}
.lbl {
  overflow: hidden;
  text-overflow: ellipsis;
}
.sb-empty {
  padding: 16px 8px;
  color: var(--text-dim);
  font-size: 12px;
  text-align: center;
}
.sb-foot {
  padding: 6px 12px;
  border-top: 1px solid var(--border-soft);
  font-size: 11px;
}
</style>
