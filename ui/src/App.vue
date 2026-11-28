<script setup>
import { onMounted, computed } from 'vue'
import TitleBar from './components/TitleBar.vue'
import SideBar from './components/SideBar.vue'
import TabHost from './components/TabHost.vue'
import { state, bootstrap, setTheme, isMac } from './lib/state'
import { tabById } from './lib/tabs'

onMounted(bootstrap)

const meta = computed(() => tabById(state.activeTab))

/** macOS 用系统原生标题栏，标题栏组件自身不渲染；主题切换挪到面包屑右侧 */
function cycleTheme() {
  const order = ['light', 'dark', 'system']
  const i = order.indexOf(state.settings.theme)
  setTheme(order[(i + 1) % order.length])
}
const themeGlyph = computed(() =>
  state.settings.theme === 'dark' ? '☾' : state.settings.theme === 'system' ? '⚙' : '☀'
)
</script>

<template>
  <div class="app-shell" :class="{ mac: isMac }">
    <TitleBar />
    <div class="body">
      <SideBar />
      <div class="main-col">
        <div class="crumb" v-if="meta">
          <span class="crumb-emoji">{{ meta.title.split(' ')[0] }}</span>
          <span class="crumb-name">{{ meta.title.split(' ').slice(1).join(' ') }}</span>
          <span class="crumb-group badge">{{ meta.group }}</span>
          <span class="spacer"></span>
          <button
            v-if="isMac"
            class="crumb-theme"
            :title="'当前：' + state.settings.theme"
            @click="cycleTheme"
          >
            {{ themeGlyph }}
          </button>
        </div>
        <TabHost />
        <footer class="statusbar">
          <span class="st-item">{{ state.info.name }} v{{ state.info.version }}</span>
          <span class="st-sep"></span>
          <span class="st-item muted">{{ meta ? meta.title : '—' }}</span>
          <span class="spacer"></span>
          <span class="st-item muted" :title="state.info.dataDir">数据目录已就绪</span>
        </footer>
      </div>
    </div>

    <transition name="fade">
      <div v-if="state.toast.text" class="toast">{{ state.toast.text }}</div>
    </transition>
  </div>
</template>

<style scoped>
.body {
  flex: 1;
  min-height: 0;
  display: flex;
}
.main-col {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}
.crumb {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 18px;
  border-bottom: 1px solid var(--border-soft);
  background: var(--bg-alt);
  flex: 0 0 auto;
  height: var(--nav-h);
}
.crumb-emoji {
  font-size: 15px;
}
.crumb-name {
  font-size: 13px;
  font-weight: 600;
  color: var(--text);
}
.crumb-group {
  margin-left: 2px;
}
.crumb-theme {
  width: 26px;
  height: 22px;
  margin-right: 4px;
  border: 1px solid var(--border-soft);
  background: var(--card);
  color: var(--text-2);
  border-radius: 6px;
  font-size: 12px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}
.crumb-theme:hover {
  color: var(--accent);
  border-color: var(--accent);
  background: var(--hover-bg);
}
.statusbar {
  height: var(--status-h);
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 14px;
  border-top: 1px solid var(--border);
  background: var(--bg-alt);
  font-size: 11.5px;
  color: var(--text-2);
  flex: 0 0 auto;
}
.st-sep {
  width: 1px;
  height: 12px;
  background: var(--border);
}
.spacer {
  flex: 1;
}
</style>
