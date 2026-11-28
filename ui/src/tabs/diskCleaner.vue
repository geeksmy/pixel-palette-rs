<script setup>
/**
 * C 盘瘦身 —— 说明 + 快捷入口 + 手动清理指引。
 *
 * 后端没有「扫描磁盘」的命令，所以本页不做假进度条：
 * 只列出各平台常见的可清理位置，点「打开」用 api.app.openPath 打开系统文件管理器，
 * 由用户自己判断删什么。路径都是固定字符串，不存在时后端会返回错误，这里 toast 出来即可。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'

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

/* --------------------------------------------------- 可清理位置清单 */
/** 每条：名称、路径、体积提示、说明 */
const LOCATIONS = {
  windows: [
    {
      name: '用户临时目录',
      path: '%TEMP%',
      hint: '通常是 C:\\Users\\<你>\\AppData\\Local\\Temp',
      note: '安装包残留、软件临时文件最多的地方。可以先按修改时间排序，删一个月前的。'
    },
    {
      name: '系统临时目录',
      path: 'C:\\Windows\\Temp',
      hint: '系统级临时文件',
      note: '需要管理员权限。删不掉的通常正被占用，跳过即可。'
    },
    {
      name: '下载文件夹',
      path: '%USERPROFILE%\\Downloads',
      hint: '安装包、压缩包的重灾区',
      note: '按大小排序，先处理大于 100 MB 的文件，收益最高。'
    },
    {
      name: '回收站',
      path: 'C:\\$Recycle.Bin',
      hint: '已删除但未释放的空间',
      note: '直接在桌面右键回收站「清空」更稳妥；这里只是打开入口。'
    },
    {
      name: 'Windows 更新缓存',
      path: 'C:\\Windows\\SoftwareDistribution\\Download',
      hint: '已安装更新的安装包',
      note: '停止 Windows Update 服务后再删，否则会占用。不熟悉就别动。'
    },
    {
      name: '缩略图与图标缓存',
      path: '%LOCALAPPDATA%\\Microsoft\\Windows\\Explorer',
      hint: 'thumbcache_*.db 等',
      note: '删掉后系统会自动重建，副作用只是资源管理器首次打开略慢。'
    }
  ],
  macos: [
    {
      name: '用户临时目录',
      path: '/tmp',
      hint: '重启后部分会被清理',
      note: '系统级临时文件，删不掉的说明正在使用。'
    },
    {
      name: '用户缓存',
      path: '~/Library/Caches',
      hint: '各应用的缓存数据',
      note: '多数应用会自动重建缓存，删之前先退出对应应用。'
    },
    {
      name: '下载文件夹',
      path: '~/Downloads',
      hint: 'dmg、zip 集中地',
      note: '按大小排序处理最快。'
    },
    {
      name: 'Xcode 派生数据',
      path: '~/Library/Developer/Xcode/DerivedData',
      hint: '常占数 GB 到数十 GB',
      note: '纯编译产物，删掉后重新编译即可，开发者收益最大的一项。'
    },
    {
      name: 'iOS 备份',
      path: '~/Library/Application Support/MobileSync/Backup',
      hint: '每台设备一份完整备份',
      note: '确认 iCloud 有备份后再删；单份可能几十 GB。'
    },
    {
      name: '废纸篓',
      path: '~/.Trash',
      hint: '已删除文件',
      note: '右键程序坞废纸篓「清倒」更安全。'
    }
  ],
  linux: [
    {
      name: '临时目录',
      path: '/tmp',
      hint: '重启通常清空',
      note: '正在被进程使用的文件删不掉，正常。'
    },
    {
      name: '用户缓存',
      path: '~/.cache',
      hint: '应用缓存（含包管理器缓存）',
      note: '体积往往最大的一项，可以整个删，应用会重建。'
    },
    {
      name: '下载文件夹',
      path: '~/Downloads',
      hint: '安装包与压缩包',
      note: '按大小排序处理。'
    },
    {
      name: '包管理器缓存',
      path: '/var/cache/apt/archives',
      hint: 'Debian/Ubuntu 的 deb 包',
      note: '更推荐用 sudo apt clean 清理，避免权限问题。'
    },
    {
      name: 'systemd 日志',
      path: '/var/log/journal',
      hint: 'journald 持久日志',
      note: '推荐用 sudo journalctl --vacuum-size=200M 限制大小。'
    },
    {
      name: '回收站',
      path: '~/.local/share/Trash',
      hint: '已删除文件',
      note: '文件管理器里「清空回收站」更稳妥。'
    }
  ]
}

const locations = computed(() => LOCATIONS[platform.value] || LOCATIONS.linux)

/* --------------------------------------------------------- 打开目录 */
/** 把 ~ 与 Windows 环境变量展开成绝对路径（后端 open_path 不做 shell 展开） */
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
  if (p.startsWith('%USERPROFILE%')) return home + p.slice('%USERPROFILE%'.length)
  if (p.startsWith('%TEMP%')) return home + '\\AppData\\Local\\Temp' + p.slice('%TEMP%'.length)
  if (p.startsWith('%LOCALAPPDATA%')) return home + '\\AppData\\Local' + p.slice('%LOCALAPPDATA%'.length)
  if (p.startsWith('%APPDATA%')) return home + '\\AppData\\Roaming' + p.slice('%APPDATA%'.length)
  return p
}

const opening = ref('')
async function openLocation(loc) {
  opening.value = loc.path
  const target = await expand(loc.path)
  try {
    await api.app.openPath(target)
  } catch (e) {
    // 目录不存在或没权限：后端返回错误，直接提示
    toast(`打不开 ${target}：${e}`, 4000)
  } finally {
    opening.value = ''
  }
}

/* ----------------------------------------------------------- 建议 */
const TIPS = [
  '先看「存储」设置里的大类占比，再决定清哪儿，别一上来就删文件。',
  '按大小排序，优先处理单个 100 MB 以上的安装包与镜像，收益最高。',
  '临时目录可以放心删，正在使用的文件会提示占用，跳过就好。',
  '不要手动删 C:\\Windows 或 /usr、/System 下的文件，很容易把系统弄坏。',
  '应用缓存删掉只是下次启动变慢，但正在运行的应用缓存不要动。',
  '养成习惯：每月清一次下载文件夹和回收站，比一次性大扫除更省心。'
]

/** 各平台自带工具的推荐入口文案 */
const NATIVE = {
  windows: 'Windows 自带「设置 → 系统 → 存储 → 临时文件」，比手删更安全。',
  macos: 'macOS 可用「系统设置 → 通用 → 储存空间 → 管理」，或 OmniDiskSweeper 这类可视化工具。',
  linux: 'Linux 可用 ncdu 或 baobab 扫目录体积：ncdu / 或 ncdu ~。'
}
</script>

<template>
  <Page title="C 盘瘦身" icon="🧹" sub="列出常见可清理位置，点开目录自己判断；也可当作手动清理的检查表">
    <div class="card">
      <div class="card-title">💡 使用方式</div>
      <p class="lead">
        本页不扫描磁盘 —— 像素调色板没有系统级磁盘权限。它做的是
        <b>告诉你该去哪儿清</b>：下面按当前系统（{{ platformName }}）列出常见可清理位置，
        点「打开」会调系统文件管理器定位到该目录，剩下的删除操作交给系统完成，最安全。
      </p>
      <p class="lead muted">{{ NATIVE[platform] }}</p>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">📁 {{ platformName }} 常见可清理位置</div>
      <div v-if="!locations.length" class="empty">
        <div class="big">📁</div>
        <div>没有匹配当前系统的清理位置</div>
      </div>
      <div v-else class="loc-list">
        <div v-for="loc in locations" :key="loc.path" class="loc">
          <div class="loc-main">
            <div class="loc-name">{{ loc.name }}</div>
            <div class="loc-path mono">{{ loc.path }}</div>
            <div class="loc-hint">{{ loc.hint }}</div>
            <div class="loc-note">{{ loc.note }}</div>
          </div>
          <button class="btn btn-sm" :disabled="opening === loc.path" @click="openLocation(loc)">
            {{ opening === loc.path ? '打开中…' : '打开该目录' }}
          </button>
        </div>
      </div>
    </div>

    <div class="grid-2" style="margin-top: 14px">
      <div class="card">
        <div class="card-title">📋 Disk Cleaner 使用建议</div>
        <ol class="tips">
          <li v-for="(t, i) in TIPS" :key="i">{{ t }}</li>
        </ol>
      </div>

      <div class="card">
        <div class="card-title">⚠️ 别碰这些</div>
        <ul class="tips warn">
          <li>系统目录（C:\Windows、/usr、/System、/Library）里的文件，除非你明确知道它是什么。</li>
          <li>任何带 <span class="mono">.sys</span> / <span class="mono">.dll</span> / <span class="mono">.kext</span> 的东西。</li>
          <li>应用安装目录里的文件 —— 卸载请走系统卸载流程，不要手删。</li>
          <li>不认识的用户目录下的隐藏文件（如 <span class="mono">.ssh</span>、<span class="mono">.gnupg</span>）。</li>
        </ul>
        <p class="lead muted" style="margin-top: 10px">
          像素调色板自己的缓存很小，通常几 MB；如果你的数据目录异常大，先看看是不是存了太多大尺寸作品。
        </p>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.lead {
  margin: 0 0 8px;
  font-size: 12.8px;
  line-height: 1.8;
  color: var(--text-2);
}
.lead b {
  color: var(--accent);
}
.loc-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.loc {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 11px 12px;
  background: var(--card-2);
  border-radius: var(--radius-card);
}
.loc-main {
  flex: 1;
  min-width: 0;
}
.loc-name {
  font-weight: 600;
  font-size: 12.8px;
  color: var(--text);
  margin-bottom: 3px;
}
.loc-path {
  font-size: 11.8px;
  color: var(--accent);
  word-break: break-all;
  margin-bottom: 3px;
}
.loc-hint {
  font-size: 11.6px;
  color: var(--text-dim);
  margin-bottom: 4px;
}
.loc-note {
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
.tips.warn li::marker {
  color: var(--accent);
}
</style>
