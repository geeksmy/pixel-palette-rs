<script setup>
/**
 * 设置页 —— 外观 / 启动 / 导出 / 数据 / 关于。
 *
 * 所有设置改动都走 state.saveSettings()（它会先改本地 state、立刻 applyTheme，
 * 再把完整对象写回后端，因为后端 save_settings 是整体替换）。
 * 数据区的重操作（备份导入、清空）都带二次确认。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { state, saveSettings, applyTheme, toast } from '../lib/state'
import { pickSave, pickFile } from '../lib/util'

/* ------------------------------------------------------------ 本地镜像 */
/** 用本地副本编辑数字输入，blur/change 时才落盘，避免每敲一个字符就写文件 */
const form = ref({
  cold_tab_threshold_sec: 300,
  max_cold_tabs: 5
})
const defaultDir = ref('') // 后端建议的默认导出目录（未设置 export_dir 时展示）
const pickingDir = ref(false)

const info = computed(() => state.info || {})
const settings = computed(() => state.settings || {})
/** 关于区：拿到 name/version/dataDir 才算就绪，否则给空态 */
const infoReady = computed(() => !!(info.value.name && info.value.version))

const THEMES = [
  { id: 'light', label: '浅色' },
  { id: 'dark', label: '深色' },
  { id: 'system', label: '跟随系统' }
]
const FONTS = [
  { id: 'small', label: '小' },
  { id: 'medium', label: '中' },
  { id: 'large', label: '大' }
]

onMounted(async () => {
  syncForm()
  // 数据目录与日志路径可能来自初始 appInfo，若为空补拉一次
  if (!state.info.dataDir) {
    try {
      state.info = { ...state.info, ...(await api.app.appInfo()) }
    } catch {
      /* 拿不到就展示空态，不打断页面 */
    }
  }
  // 后端建议的默认导出目录，仅用于在未设置时给用户参考
  try {
    defaultDir.value = (await api.app.defaultExportDir()) || ''
  } catch {
    defaultDir.value = ''
  }
})

function syncForm() {
  form.value.cold_tab_threshold_sec = Number(settings.value.cold_tab_threshold_sec ?? 300)
  form.value.max_cold_tabs = Number(settings.value.max_cold_tabs ?? 5)
}

/* -------------------------------------------------------------- 外观 */
async function setTheme(id) {
  await saveSettings({ theme: id })
  applyTheme()
}
async function setFont(id) {
  await saveSettings({ font_size: id })
  applyTheme()
}

/* -------------------------------------------------------------- 启动 */
async function toggleShowHome(v) {
  await saveSettings({ show_home: !!v })
  toast(v ? '启动时打开首页' : '启动时回到上次的页面')
}
async function commitColdThreshold() {
  let v = Math.round(Number(form.value.cold_tab_threshold_sec))
  if (!Number.isFinite(v)) v = 300
  v = Math.max(10, Math.min(86400, v))
  form.value.cold_tab_threshold_sec = v
  await saveSettings({ cold_tab_threshold_sec: v })
}
async function commitMaxCold() {
  let v = Math.round(Number(form.value.max_cold_tabs))
  if (!Number.isFinite(v)) v = 5
  v = Math.max(1, Math.min(64, v))
  form.value.max_cold_tabs = v
  await saveSettings({ max_cold_tabs: v })
}

/* -------------------------------------------------------------- 导出 */

/** 目录选择：plugin-dialog 的 open 带 directory:true */
async function pickDir() {
  pickingDir.value = true
  try {
    const { open } = await import('@tauri-apps/plugin-dialog')
    const dir = await open({ directory: true, multiple: false, title: '选择默认导出目录' })
    if (!dir) return
    await saveSettings({ export_dir: dir })
    toast('导出目录已更新')
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    pickingDir.value = false
  }
}
async function clearExportDir() {
  await saveSettings({ export_dir: '' })
  toast('已恢复为系统默认目录')
}

/* -------------------------------------------------------------- 数据 */
const logLines = ref([])
const logOpen = ref(false)
const logLoading = ref(false)

async function openDataDir() {
  try {
    await api.app.openDataDir()
  } catch (e) {
    toast(String(e), 3000)
  }
}

async function viewLog() {
  logLoading.value = true
  logOpen.value = true
  try {
    const lines = await api.app.logTail(200)
    logLines.value = Array.isArray(lines) ? lines : []
  } catch (e) {
    logLines.value = []
    toast(String(e), 3000)
  } finally {
    logLoading.value = false
  }
}

const logText = computed(() => (logLines.value.length ? logLines.value.join('\n') : '（日志为空）'))

const busy = ref('') // 正在执行的重操作名，用来禁用按钮

async function doBackupExport() {
  busy.value = 'export'
  try {
    const path = await pickSave('pixelpalette-backup.pxbackup', 'pxbackup', 'PixelPalette 备份')
    if (!path) return
    const n = await api.app.backupExport(path)
    toast(`已导出 ${n} 个文件`)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = ''
  }
}

async function doBackupImport() {
  busy.value = 'import'
  try {
    const path = await pickFile(['pxbackup'], '选择 PixelPalette 备份')
    if (!path) return
    const ok = window.confirm('导入会覆盖同名数据文件，确定继续？\n\n' + path)
    if (!ok) return
    const n = await api.app.backupImport(path)
    toast(`已导入 ${n} 个文件，建议重启应用`)
    await refreshInfo()
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = ''
  }
}

async function doBackupClear() {
  const ok1 = window.confirm('⚠️ 清空全部数据会删除全部作品、调色板、学习记录与设置。\n\n确定继续？')
  if (!ok1) return
  const ok2 = window.confirm('此操作不可撤销。真的要清空吗？')
  if (!ok2) return
  busy.value = 'clear'
  try {
    const n = await api.app.backupClear()
    toast(`已清空 ${n} 个数据文件`)
    await refreshInfo()
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = ''
  }
}

async function refreshInfo() {
  try {
    state.info = { ...state.info, ...(await api.app.appInfo()) }
    state.settings = { ...state.settings, ...(state.info.settings || {}) }
    applyTheme()
    syncForm()
  } catch {
    /* 忽略：仅影响展示 */
  }
}

/* ------------------------------------------------------------- 恢复默认 */
const resetting = ref(false)
async function resetAll() {
  if (!window.confirm('恢复默认设置？外观、启动行为与导出目录都会重置（数据不受影响）。')) return
  resetting.value = true
  try {
    const defaults = await api.app.resetSettings()
    state.settings = { ...state.settings, ...(defaults || {}) }
    applyTheme()
    syncForm()
    toast('已恢复默认设置')
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    resetting.value = false
  }
}
</script>

<template>
  <Page title="设置" icon="⚙" sub="外观、启动行为、导出目录与本地数据">
    <div class="grid-2">
      <!-- ------------------------------------------------------ 外观 -->
      <div class="card">
        <div class="card-title">🎨 外观</div>

        <div class="field">
          <span class="label">主题</span>
          <div class="segmented">
            <button v-for="t in THEMES" :key="t.id" :class="{ active: settings.theme === t.id }" @click="setTheme(t.id)">
              {{ t.label }}
            </button>
          </div>
        </div>

        <div class="field">
          <span class="label">字号</span>
          <div class="segmented">
            <button
              v-for="f in FONTS"
              :key="f.id"
              :class="{ active: settings.font_size === f.id }"
              @click="setFont(f.id)"
            >
              {{ f.label }}
            </button>
          </div>
        </div>

        <p class="hint">当前生效主题：{{ state.resolvedTheme === 'dark' ? '深色' : '浅色' }}</p>
      </div>

      <!-- ------------------------------------------------------ 启动 -->
      <div class="card">
        <div class="card-title">🚀 启动</div>

        <label class="check row" style="margin-bottom: 12px">
          <input type="checkbox" :checked="settings.show_home" @change="toggleShowHome($event.target.checked)" />
          <span>启动时总是打开首页</span>
        </label>

        <div class="field">
          <span class="label">冷 Tab 回收阈值</span>
          <div class="row">
            <input
              v-model.number="form.cold_tab_threshold_sec"
              class="input num"
              type="number"
              min="10"
              max="86400"
              step="10"
              style="width: 110px"
              @change="commitColdThreshold"
            />
            <span class="muted">秒（空闲超过该时长的 Tab 会被回收）</span>
          </div>
        </div>

        <div class="field">
          <span class="label">最大保留冷 Tab 数</span>
          <div class="row">
            <input
              v-model.number="form.max_cold_tabs"
              class="input num"
              type="number"
              min="1"
              max="64"
              style="width: 110px"
              @change="commitMaxCold"
            />
            <span class="muted">个</span>
          </div>
        </div>

        <p class="hint">回收只释放页面组件内存，不会丢数据。</p>
      </div>

      <!-- ------------------------------------------------------ 导出 -->
      <div class="card">
        <div class="card-title">📤 导出</div>
        <div class="field">
          <span class="label">默认导出目录</span>
          <div class="path-box mono">{{ settings.export_dir || '（未设置，跟随系统默认）' }}</div>
          <div v-if="!settings.export_dir && defaultDir" class="hint mono">系统默认：{{ defaultDir }}</div>
        </div>
        <div class="row">
          <button class="btn btn-primary" :disabled="pickingDir" @click="pickDir">
            {{ pickingDir ? '选择中…' : '更改目录' }}
          </button>
          <button v-if="settings.export_dir" class="btn btn-ghost" @click="clearExportDir">恢复默认</button>
        </div>
      </div>

      <!-- ------------------------------------------------------ 关于 -->
      <div class="card">
        <div class="card-title">ℹ️ 关于</div>
        <div v-if="!infoReady" class="empty">
          <div class="big">ℹ️</div>
          <div>还没有拿到应用信息</div>
          <div class="muted">后端未就绪时会显示这个空态，稍后重开本页即可</div>
        </div>
        <template v-else>
          <div class="kv"><span>名称</span><span>{{ info.name || 'PixelPalette' }}</span></div>
          <div class="kv"><span>版本</span><span class="mono">{{ info.version || '—' }}</span></div>
          <div class="kv"><span>数据目录</span><span class="mono break">{{ info.dataDir || '—' }}</span></div>
          <div class="hint" style="margin-top: 10px">本地优先：所有作品、调色板与记录都存放在上面的目录里。</div>
        </template>
      </div>
    </div>

    <!-- --------------------------------------------------------- 数据 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">🗄 数据</div>

      <div class="data-row">
        <div class="grow">
          <div class="label">数据目录</div>
          <div class="path-box mono">{{ info.dataDir || '未获取到' }}</div>
        </div>
        <button class="btn" @click="openDataDir">打开</button>
      </div>

      <div class="data-row">
        <div class="grow">
          <div class="label">日志文件</div>
          <div class="path-box mono">{{ info.logFile || '未获取到' }}</div>
        </div>
        <button class="btn" :disabled="logLoading" @click="viewLog">
          {{ logLoading ? '读取中…' : '查看日志' }}
        </button>
      </div>

      <div v-if="logOpen" class="log-wrap">
        <div class="row" style="margin-bottom: 6px">
          <span class="muted">最近 {{ logLines.length }} 行</span>
          <span class="spacer"></span>
          <button class="btn btn-sm btn-ghost" @click="logOpen = false">收起</button>
        </div>
        <textarea class="textarea mono" readonly :value="logText" rows="12"></textarea>
      </div>

      <div class="hsep"></div>

      <div class="row-wrap">
        <button class="btn" :disabled="busy === 'export'" @click="doBackupExport">
          📦 备份导出
        </button>
        <button class="btn" :disabled="busy === 'import'" @click="doBackupImport">
          📥 备份导入
        </button>
        <span class="spacer"></span>
        <button class="btn btn-danger" :disabled="busy === 'clear'" @click="doBackupClear">
          🗑 清空全部数据
        </button>
      </div>
      <p class="hint" style="margin-top: 10px">
        备份文件为 <span class="mono">.pxbackup</span>，包含数据目录下的全部文件，可在另一台机器导入还原。
      </p>
    </div>

    <!-- ----------------------------------------------------- 恢复默认 -->
    <div class="row" style="margin-top: 16px">
      <span class="spacer"></span>
      <button class="btn btn-ghost" :disabled="resetting" @click="resetAll">
        {{ resetting ? '恢复中…' : '↺ 恢复默认设置' }}
      </button>
    </div>
  </Page>
</template>

<style scoped>
.field {
  margin-bottom: 14px;
}
.label {
  display: block;
  font-size: 12.2px;
  color: var(--text-dim);
  margin-bottom: 6px;
}
.hint {
  margin: 0;
  font-size: 12px;
  line-height: 1.6;
  color: var(--text-dim);
}
.path-box {
  background: var(--input-bg);
  border: 1px solid var(--input-border);
  border-radius: var(--radius-input);
  padding: 7px 10px;
  font-size: 12px;
  color: var(--text-2);
  word-break: break-all;
}
.break {
  word-break: break-all;
}
.data-row {
  display: flex;
  align-items: flex-end;
  gap: 10px;
  margin-bottom: 12px;
}
.log-wrap {
  background: var(--card-2);
  border-radius: var(--radius-card);
  padding: 10px;
  margin-bottom: 12px;
}
</style>
