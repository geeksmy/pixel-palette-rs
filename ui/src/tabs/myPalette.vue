<script setup>
/**
 * 我的调色板 —— 用户自己收藏的配色仓库。
 *
 * 顶部表单新建（名称 / 来源 / 备注 / 颜色），下面按保存顺序列出卡片；
 * 每张可载入调色轮、删除，底部可清空全部（二次确认）。
 * 后端 vault_remove 按数组下标删除，所以这里用列表索引。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast, switchTab } from '../lib/state'
import { copyText, dt } from '../lib/util'

const list = ref([])
const busy = ref(false)
const saving = ref(false)

const form = ref({
  name: '',
  source: '手动创建',
  note: '',
  colors: '#FF8C00\n#1E1E1E\n#4A90D9\n#F2C94C\n#E8E8E8'
})

const confirmClear = ref(false)

async function load() {
  busy.value = true
  try {
    list.value = (await api.palette.vaultList()) || []
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

/** 解析颜色 textarea，支持换行 / 逗号 / 空格 */
function parseColors(src) {
  const parts = String(src || '')
    .split(/[\s,;，；]+/)
    .map((s) => s.trim())
    .filter(Boolean)
  const out = []
  const bad = []
  for (const p of parts) {
    let s = p.startsWith('#') ? p : '#' + p
    if (/^#[0-9a-fA-F]{3}$/.test(s)) s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3]
    if (!/^#[0-9a-fA-F]{6}$/.test(s)) {
      bad.push(p)
      continue
    }
    out.push(s.toUpperCase())
  }
  return { out, bad }
}

const previewColors = computed(() => parseColors(form.value.colors).out)

async function add() {
  const { out, bad } = parseColors(form.value.colors)
  if (bad.length) toast(`忽略了 ${bad.length} 个不合法的色值`, 2600)
  if (!out.length) {
    toast('至少要有一个合法颜色')
    return
  }
  if (!form.value.name.trim()) {
    toast('给调色板起个名字')
    return
  }
  saving.value = true
  try {
    await api.palette.vaultAdd(
      form.value.name.trim(),
      form.value.source.trim() || '手动创建',
      form.value.note.trim(),
      out
    )
    toast('已保存')
    form.value.name = ''
    form.value.note = ''
    await load()
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    saving.value = false
  }
}

async function remove(i) {
  try {
    await api.palette.vaultRemove(i)
    toast('已删除')
    await load()
  } catch (e) {
    toast(String(e), 3000)
  }
}

async function clearAll() {
  try {
    await api.palette.vaultClear()
    confirmClear.value = false
    toast('已清空')
    await load()
  } catch (e) {
    toast(String(e), 3000)
  }
}

/** 载入到调色轮：拿第一个颜色当基准色 */
function loadIntoWheel(p) {
  if (!p.colors?.length) return
  sessionStorage.setItem('pp.colorWheel.base', p.colors[0])
  switchTab(1)
  toast('已把主色送到调色轮')
}

async function copy(hex) {
  if (await copyText(hex)) toast('已复制 ' + hex)
  else toast('复制失败')
}

onMounted(load)
</script>

<template>
  <Page title="我的调色板" sub="收藏、整理自己的配色，随时载入调色轮">
    <div class="grid-2">
      <!-- 新建 -->
      <div class="card">
        <div class="card-title">➕ 新建调色板</div>
        <div class="col">
          <div class="field">
            <label class="lab">名称</label>
            <input v-model="form.name" class="input" placeholder="例如：黄昏小镇" spellcheck="false" />
          </div>
          <div class="field">
            <label class="lab">来源</label>
            <input v-model="form.source" class="input" placeholder="手动创建 / 从某张图取色…" spellcheck="false" />
          </div>
          <div class="field">
            <label class="lab">备注</label>
            <input v-model="form.note" class="input" placeholder="这组颜色打算用在哪" spellcheck="false" />
          </div>
          <div class="field">
            <label class="lab">颜色（每行一个 hex）</label>
            <textarea v-model="form.colors" class="textarea mono" rows="5" spellcheck="false"></textarea>
          </div>
          <div v-if="previewColors.length" class="row-wrap">
            <span
              v-for="c in previewColors"
              :key="c"
              class="pv"
              :style="{ background: c }"
              :title="c"
              @click="copy(c)"
            ></span>
            <span class="value-chip">{{ previewColors.length }} 色</span>
          </div>
          <button class="btn btn-primary" :disabled="saving" @click="add">
            {{ saving ? '保存中…' : '添加' }}
          </button>
        </div>
      </div>

      <!-- 说明 / 统计 -->
      <div class="card">
        <div class="card-title">🗂 概览</div>
        <div class="kv"><span>已收藏</span><span class="mono">{{ list.length }} 套</span></div>
        <div class="kv"><span>颜色总数</span><span class="mono">{{ list.reduce((n, p) => n + (p.colors?.length || 0), 0) }}</span></div>
        <hr class="hsep" />
        <p class="muted" style="margin: 0; line-height: 1.7">
          在「配色灵感」页看到喜欢的色板，点「存到我的调色板」就会出现在这里。
          载入调色轮时会把第一个颜色设为基准色，其余颜色仍可手动取用。
        </p>
        <div class="row-wrap" style="margin-top: 12px">
          <button class="btn btn-sm" @click="switchTab(37)">去配色灵感挑一套</button>
          <button class="btn btn-sm" @click="load">刷新</button>
        </div>
        <hr class="hsep" />
        <template v-if="!confirmClear">
          <button class="btn btn-sm btn-danger" :disabled="!list.length" @click="confirmClear = true">
            清空全部
          </button>
        </template>
        <div v-else class="row-wrap confirm">
          <span class="muted">确定删除全部 {{ list.length }} 套？不可恢复。</span>
          <button class="btn btn-sm btn-danger" @click="clearAll">确定清空</button>
          <button class="btn btn-sm" @click="confirmClear = false">取消</button>
        </div>
      </div>
    </div>

    <!-- 列表 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        📚 我的收藏
        <span class="muted" style="font-weight: 400">{{ list.length }} 套</span>
      </div>

      <div v-if="list.length" class="vault-list">
        <div v-for="(p, i) in list" :key="i" class="vault">
          <div class="vault-head">
            <div class="vault-title">
              <span class="vault-name">{{ p.name || '未命名' }}</span>
              <span class="vault-sub muted">
                <span v-if="p.source">{{ p.source }}</span>
                <span v-if="p.source && p.created_at"> · </span>
                <span v-if="p.created_at">{{ dt(p.created_at) }}</span>
              </span>
            </div>
            <span class="badge">{{ p.colors?.length || 0 }} 色</span>
          </div>

          <p v-if="p.note" class="vault-note">{{ p.note }}</p>

          <div class="vault-swatches">
            <button
              v-for="(c, k) in p.colors"
              :key="k"
              class="vsw"
              :style="{ background: c }"
              :title="c + '（点击复制）'"
              @click="copy(c)"
            ></button>
          </div>

          <div class="row-wrap">
            <button class="btn btn-sm btn-primary" @click="loadIntoWheel(p)">载入到调色轮</button>
            <button class="btn btn-sm btn-danger" @click="remove(i)">删除</button>
          </div>
        </div>
      </div>

      <div v-else class="empty">
        <span class="big">🗂</span>
        <span>{{ busy ? '读取中…' : '还没有收藏。去「配色灵感」页挑一套，点「存到我的调色板」。' }}</span>
        <button class="btn btn-sm" @click="switchTab(37)">打开配色灵感</button>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.lab {
  font-size: 11.5px;
  color: var(--text-dim);
}
.pv {
  width: 26px;
  height: 26px;
  border-radius: 5px;
  border: 1px solid var(--border);
  cursor: pointer;
}
.confirm {
  background: var(--bg-alt);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
  padding: 8px 10px;
}
.vault-list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 12px;
}
.vault {
  display: flex;
  flex-direction: column;
  gap: 8px;
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  padding: 12px;
  background: var(--bg-alt);
}
.vault-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}
.vault-title {
  display: flex;
  flex-direction: column;
  min-width: 0;
}
.vault-name {
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.vault-sub {
  font-size: 11px;
  color: var(--text-dim);
}
.vault-note {
  margin: 0;
  font-size: 12px;
  color: var(--text-2);
  line-height: 1.55;
}
.vault-swatches {
  display: flex;
  height: 40px;
  border-radius: 6px;
  overflow: hidden;
  border: 1px solid var(--border-soft);
}
.vsw {
  flex: 1;
  border: none;
  padding: 0;
  cursor: pointer;
  transition: transform 0.12s;
}
.vsw:hover {
  transform: scaleY(1.06);
}
</style>
