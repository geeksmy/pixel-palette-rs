<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'
import api from '../lib/api'
import { state, setTheme, themeIsDark, isMac } from '../lib/state'

/**
 * 仅用于 Windows / Linux 的自绘标题栏。
 * macOS 走系统原生标题栏（tauri.macos.conf.json 里 decorations=true），
 * 本组件在 macOS 下由 App.vue 整个不渲染，避免出现两条标题栏。
 */
const maximized = ref(false)
/** public/ 下的静态图标：用绑定字符串，避免被 Vite 当成模块解析 */
const LOGOSRC = 'assets/icons/app_32.png'

async function refresh() {
  try {
    maximized.value = await api.app.windowIsMaximized()
  } catch {
    maximized.value = false
  }
}

function onDown(e) {
  if (e.button !== 0) return
  // 只有按下标题栏空白处才拖窗，按钮自己会 stopPropagation
  api.app.windowStartDrag().catch(() => {})
}

function cycleTheme() {
  const order = ['light', 'dark', 'system']
  const i = order.indexOf(state.settings.theme)
  setTheme(order[(i + 1) % order.length])
}

const themeGlyph = computed(() =>
  state.settings.theme === 'dark' ? '☾' : state.settings.theme === 'system' ? '⚙' : '☀'
)

let t = 0
onMounted(() => {
  if (!isMac.value) {
    refresh()
    t = setInterval(refresh, 800)
  }
})
onUnmounted(() => clearInterval(t))
</script>

<template>
  <div v-if="!isMac" class="titlebar" @mousedown="onDown">
    <div class="tb-left">
      <img class="tb-logo" :src="LOGOSRC" alt="" />
      <span class="tb-title">PixelPalette</span>
      <span class="tb-ver">v{{ state.info.version }}</span>
    </div>

    <div class="tb-center">
      <span class="tb-dot" :class="themeIsDark ? 'on-dark' : 'on-light'"></span>
      <span class="tb-hint">{{ themeIsDark ? '深色主题' : '浅色主题' }}</span>
    </div>

    <div class="tb-right" @mousedown.stop>
      <button class="tb-btn" :title="'当前：' + state.settings.theme" @click="cycleTheme">
        {{ themeGlyph }}
      </button>
      <button class="tb-btn" title="最小化" @click="api.app.windowMinimize()">─</button>
      <button class="tb-btn" title="最大化" @click="api.app.windowToggleMaximize()">
        {{ maximized ? '❐' : '□' }}
      </button>
      <button class="tb-btn tb-close" title="关闭" @click="api.app.windowClose()">✕</button>
    </div>
  </div>
</template>

<style scoped>
.titlebar {
  height: var(--titlebar-h);
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0 0 0 12px;
  background: var(--bg-alt);
  border-bottom: 1px solid var(--border);
  flex: 0 0 auto;
  cursor: default;
}
.tb-left {
  display: flex;
  align-items: center;
  gap: 8px;
}
.tb-logo {
  width: 18px;
  height: 18px;
  image-rendering: pixelated;
}
.tb-title {
  font-weight: 600;
  font-size: 13px;
  letter-spacing: 0.2px;
}
.tb-ver {
  font-size: 11px;
  color: var(--text-dim);
  border: 1px solid var(--border-soft);
  border-radius: 4px;
  padding: 0 4px;
}
.tb-center {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  font-size: 11.5px;
  color: var(--text-dim);
  pointer-events: none;
}
.tb-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--accent);
}
.tb-dot.on-dark {
  background: #ffb74d;
}
.tb-right {
  display: flex;
  height: 100%;
}
.tb-btn {
  width: 44px;
  height: var(--titlebar-h);
  border: none;
  background: transparent;
  color: var(--text-2);
  font-size: 13px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}
.tb-btn:hover {
  background: var(--hover-bg);
  color: var(--accent);
}
.tb-close:hover {
  background: #e53935;
  color: #fff;
}
</style>
