import { reactive, computed } from 'vue'
import api from './api'

/** 首屏渲染前先按 UA 猜一次平台，避免标题栏闪一下 Windows 布局 */
function guessPlatform() {
  const ua = (navigator.userAgent || '').toLowerCase()
  if (ua.includes('mac os x') || ua.includes('macintosh')) return 'darwin'
  if (ua.includes('windows')) return 'windows'
  return 'linux'
}

/** 全局状态：设置、主题、当前 Tab、Toast */
export const state = reactive({
  ready: false,
  info: { name: 'PixelPalette', version: '1.8.0', dataDir: '', logFile: '', platform: guessPlatform() },
  settings: {
    theme: 'light',
    font_size: 'medium',
    show_home: true,
    last_tab_index: 0,
    cold_tab_threshold_sec: 300,
    max_cold_tabs: 5,
    export_dir: '',
    sidebar_collapsed: false
  },
  activeTab: 0,
  resolvedTheme: 'light',
  sidebarOpen: true,
  search: '',
  toast: { text: '', timer: 0 }
})

const FONT_PX = { small: '12px', medium: '13px', large: '15px' }

export function applyTheme() {
  const t = state.settings.theme || 'light'
  let resolved = t
  if (t === 'system') {
    resolved = window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
  }
  state.resolvedTheme = resolved
  document.documentElement.dataset.theme = resolved
  document.documentElement.style.setProperty('--font-size', FONT_PX[state.settings.font_size] || '13px')
  document.body.style.fontSize = FONT_PX[state.settings.font_size] || '13px'
}

export async function bootstrap() {
  try {
    state.info = await api.app.appInfo()
    state.settings = { ...state.settings, ...(state.info.settings || {}) }
    state.activeTab = state.settings.show_home ? 0 : state.settings.last_tab_index || 0
  } catch (e) {
    console.error('初始化失败', e)
  }
  applyTheme()
  window
    .matchMedia('(prefers-color-scheme: dark)')
    .addEventListener('change', () => {
      if (state.settings.theme === 'system') applyTheme()
    })
  state.ready = true
}

export async function saveSettings(patch) {
  Object.assign(state.settings, patch)
  applyTheme()
  try {
    state.settings = { ...state.settings, ...(await api.app.saveSettings(state.settings)) }
  } catch (e) {
    toast('设置保存失败：' + e)
  }
}

export async function setTheme(theme) {
  await saveSettings({ theme })
}

export function switchTab(index, record = true) {
  if (index === state.activeTab) return
  state.activeTab = index
  applyTheme()
  if (record) {
    api.app.setLastTab(index).catch(() => {})
    api.store.usageRecord(index).catch(() => {})
  }
}

export function toast(text, ms = 2000) {
  state.toast.text = text
  clearTimeout(state.toast.timer)
  state.toast.timer = setTimeout(() => {
    state.toast.text = ''
  }, ms)
}

export const themeIsDark = computed(() => state.resolvedTheme === 'dark')

/**
 * 是否 macOS。Rust 的 std::env::consts::OS 返回 "macos"，
 * 浏览器 UA 猜出来的是 "darwin"，两个都认。
 */
export const isMac = computed(() => {
  const p = state.info.platform
  return p === 'macos' || p === 'darwin'
})

