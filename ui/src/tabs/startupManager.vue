<script setup>
/**
 * 启动项管理 —— 只读信息 + 指引页。
 *
 * 系统没有提供「枚举/禁用启动项」的 API，所以这里：
 *   1. 列出 Windows / macOS 上启动项实际所在的注册表位置与目录，给「打开目录」按钮；
 *   2. 展示 PixelPalette 自己的启动行为设置，并提供「启动时总是打开首页」开关；
 *   3. 给出精简启动项的建议。
 * 只用 api.app.getSettings / saveSettings / openPath。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { saveSettings, toast } from '../lib/state'

/* ------------------------------------------------------- 平台判断 */
const ua = (navigator.userAgent || '').toLowerCase()
const platform = computed(() => {
  if (ua.includes('windows') || ua.includes('win64')) return 'windows'
  if (ua.includes('mac')) return 'macos'
  return 'linux'
})
const platformName = computed(
  () => ({ windows: 'Windows', macos: 'macOS', linux: 'Linux' })[platform.value] || '未知系统'
)

/* ----------------------------------------------------- 启动项位置 */
/** kind: registry = 注册表键（不能打开目录，只能复制路径指引用户去 regedit） */
const ENTRIES = {
  windows: [
    {
      name: '当前用户启动项（注册表）',
      path: 'HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run',
      kind: 'registry',
      note: '最常见的自启位置。用 regedit 打开后，右侧每个值就是一个自启程序。'
    },
    {
      name: '所有用户启动项（注册表）',
      path: 'HKEY_LOCAL_MACHINE\\Software\\Microsoft\\Windows\\CurrentVersion\\Run',
      kind: 'registry',
      note: '需要管理员权限修改。第三方软件常往这里写。'
    },
    {
      name: '当前用户启动文件夹',
      path: '%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup',
      kind: 'folder',
      note: '这里的快捷方式会被直接执行，删掉快捷方式即可取消自启。'
    },
    {
      name: '所有用户启动文件夹',
      path: 'C:\\ProgramData\\Microsoft\\Windows\\Start Menu\\Programs\\Startup',
      kind: 'folder',
      note: '全局启动文件夹，影响本机所有账户。'
    },
    {
      name: '任务计划程序',
      path: 'C:\\Windows\\System32\\Tasks',
      kind: 'folder',
      note: '很多软件用计划任务实现「开机后启动」，在任务计划程序里搜索更直观。'
    }
  ],
  macos: [
    {
      name: '登录项（Login Items）',
      path: '~/Library/Application Support/com.apple.backgroundtaskmanagementagent',
      kind: 'folder',
      note: '系统设置 → 通用 → 登录项 里管理更直观，这里只是底层存储位置。'
    },
    {
      name: '用户 LaunchAgents',
      path: '~/Library/LaunchAgents',
      kind: 'folder',
      note: '每个 .plist 对应一个随登录启动的服务。删掉 plist 即可取消。'
    },
    {
      name: '全局 LaunchAgents',
      path: '/Library/LaunchAgents',
      kind: 'folder',
      note: '影响所有用户，写入需要管理员权限。'
    },
    {
      name: '全局 LaunchDaemons',
      path: '/Library/LaunchDaemons',
      kind: 'folder',
      note: '系统级后台服务，开机即启动。不确定用途的不要动。'
    },
    {
      name: '系统 LaunchAgents',
      path: '/System/Library/LaunchAgents',
      kind: 'folder',
      note: '⚠️ 属于系统本身，不要删除，仅用于对照排查。'
    }
  ],
  linux: [
    {
      name: '用户自启目录',
      path: '~/.config/autostart',
      kind: 'folder',
      note: '桌面环境登录时执行的 .desktop 文件，删掉即取消自启。'
    },
    {
      name: '全局自启目录',
      path: '/etc/xdg/autostart',
      kind: 'folder',
      note: '对所有用户生效，通常由软件包安装写入。'
    },
    {
      name: 'systemd 用户服务',
      path: '~/.config/systemd/user',
      kind: 'folder',
      note: '用 systemctl --user list-unit-files 查看更清楚。'
    },
    {
      name: 'systemd 系统服务',
      path: '/etc/systemd/system',
      kind: 'folder',
      note: '用 systemctl list-unit-files --state=enabled 查看已启用的服务。'
    }
  ]
}

const entries = computed(() => ENTRIES[platform.value] || ENTRIES.linux)

/* --------------------------------------------------------- 打开目录 */
/** 后端 open_path 不展开 ~ 与环境变量，这里先补成绝对路径 */
let homeCache = ''
async function expand(p) {
  if (!homeCache) {
    try {
      const { homeDir } = await import('@tauri-apps/api/path')
      homeCache = (await homeDir()) || ''
    } catch {
      homeCache = ''
    }
  }
  const home = homeCache.replace(/[\\/]+$/, '')
  if (!home) return p
  if (p === '~' || p.startsWith('~/')) return home + p.slice(1)
  if (p.startsWith('%APPDATA%')) return home + '\\AppData\\Roaming' + p.slice('%APPDATA%'.length)
  return p
}

const opening = ref('')
async function openEntry(e) {
  if (e.kind !== 'folder') {
    toast('注册表位置无法直接打开目录，请用 regedit 定位（上方路径可复制）', 3500)
    return
  }
  opening.value = e.path
  const target = await expand(e.path)
  try {
    await api.app.openPath(target)
  } catch (err) {
    toast(`打不开 ${target}：${err}`, 4000)
  } finally {
    opening.value = ''
  }
}

/* ------------------------------------------- PixelPalette 自身设置 */
const loading = ref(false)
const own = ref({ show_home: true, last_tab_index: 0 })
const saving = ref(false)

const TAB_NAMES = { 0: '首页', 42: '番茄钟', 50: '材质质感', 52: '作画流程', 54: '像素动画', 56: '设置', 66: 'C 盘瘦身', 67: '启动项管理' }

onMounted(async () => {
  loading.value = true
  try {
    const s = await api.app.getSettings()
    own.value = {
      show_home: !!s.show_home,
      last_tab_index: Number(s.last_tab_index || 0)
    }
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    loading.value = false
  }
})

/** 快捷开关：只改 show_home，走 state.saveSettings 保证全量写回后端 */
async function toggleShowHome(v) {
  saving.value = true
  try {
    await saveSettings({ show_home: !!v })
    own.value.show_home = !!v
    toast(v ? '启动时将总是打开首页' : '启动时回到上次打开的页面')
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    saving.value = false
  }
}

const lastTabName = computed(() => TAB_NAMES[own.value.last_tab_index] || `Tab #${own.value.last_tab_index}`)

/* ----------------------------------------------------------- 建议 */
const TIPS = [
  '先看系统自带的管理界面：Windows 任务管理器「启动应用」、macOS「登录项」、Linux 的 systemd 服务列表，能关的直接关。',
  '只保留确实需要开机就跑的东西（输入法、云同步、驱动工具），聊天软件、更新器一律关掉。',
  '关掉一个启动项后重启一次再观察，别一次关十个 —— 出了问题不好定位。',
  '不要用「一键优化」类工具乱删注册表项，容易把系统组件也禁掉。',
  '笔记本用户尤其值得清：启动项越少，开机后的内存占用和耗电越低。'
]
</script>

<template>
  <Page title="启动项管理" icon="🚀" sub="启动项的存放位置 + 精简思路；本页只读，不直接改系统">
    <div class="card">
      <div class="card-title">💡 说明</div>
      <p class="lead">
        本页不枚举也不禁用系统启动项 —— 那需要管理员权限与平台专用接口。它做的是
        <b>告诉你启动项都存在哪儿</b>：点「打开目录」定位到对应文件夹，注册表位置则需要用
        <span class="mono">regedit</span> 粘贴打开。当前系统：<b>{{ platformName }}</b>。
      </p>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">📂 {{ platformName }} 启动项位置</div>
      <div v-if="!entries.length" class="empty">
        <div class="big">📂</div>
        <div>没有匹配当前系统的启动项位置</div>
      </div>
      <div v-else class="entry-list">
        <div v-for="e in entries" :key="e.path" class="entry">
          <div class="entry-main">
            <div class="entry-name">
              {{ e.name }}
              <span class="badge" :class="{ 'badge-accent': e.kind === 'registry' }">
                {{ e.kind === 'registry' ? '注册表' : '目录' }}
              </span>
            </div>
            <div class="entry-path mono">{{ e.path }}</div>
            <div class="entry-note">{{ e.note }}</div>
          </div>
          <button class="btn btn-sm" :disabled="opening === e.path" @click="openEntry(e)">
            {{ e.kind === 'registry' ? '复制说明' : opening === e.path ? '打开中…' : '打开目录' }}
          </button>
        </div>
      </div>
    </div>

    <div class="grid-2" style="margin-top: 14px">
      <!-- ------------------------------------------ PixelPalette 自身 -->
      <div class="card">
        <div class="card-title">🎨 PixelPalette 的启动行为</div>
        <div v-if="loading" class="empty">
          <div class="big">⏳</div>
          <div>读取设置中…</div>
        </div>
        <template v-else>
          <div class="kv"><span>启动时打开首页</span><span>{{ own.show_home ? '是' : '否' }}</span></div>
          <div class="kv"><span>否则打开</span><span>{{ lastTabName }}</span></div>
          <div class="hsep"></div>
          <label class="check row">
            <input type="checkbox" :checked="own.show_home" :disabled="saving" @change="toggleShowHome($event.target.checked)" />
            <span>启动时总是打开首页</span>
          </label>
          <p class="lead muted" style="margin-top: 8px">
            关掉这个开关后，应用会回到你上次停留的页面（当前记录的是「{{ lastTabName }}」）。
          </p>
          <div class="row" style="margin-top: 10px">
            <span class="spacer"></span>
            <span class="muted" style="font-size: 11.6px">更多启动相关设置见「⚙ 设置」页</span>
          </div>
        </template>
      </div>

      <!-- ------------------------------------------------------ 建议 -->
      <div class="card">
        <div class="card-title">🧭 如何精简启动项</div>
        <ol class="tips">
          <li v-for="(t, i) in TIPS" :key="i">{{ t }}</li>
        </ol>
        <p class="lead muted" style="margin-top: 10px">
          改完启动项建议重启验证一次；如果是笔记本，还能顺便观察开机时间与风扇噪音的变化。
        </p>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.lead {
  margin: 0;
  font-size: 12.8px;
  line-height: 1.8;
  color: var(--text-2);
}
.lead b {
  color: var(--accent);
}
.entry-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.entry {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 11px 12px;
  background: var(--card-2);
  border-radius: var(--radius-card);
}
.entry-main {
  flex: 1;
  min-width: 0;
}
.entry-name {
  display: flex;
  align-items: center;
  gap: 8px;
  font-weight: 600;
  font-size: 12.8px;
  color: var(--text);
  margin-bottom: 4px;
}
.entry-path {
  font-size: 11.8px;
  color: var(--accent);
  word-break: break-all;
  margin-bottom: 4px;
}
.entry-note {
  font-size: 12px;
  line-height: 1.65;
  color: var(--text-2);
}
.tips {
  margin: 0;
  padding-left: 20px;
  line-height: 1.9;
  font-size: 12.6px;
  color: var(--text-2);
}
</style>
