<script setup>
/**
 * 配色灵感 —— 内置 64+ 套经典像素配色库。
 *
 * 左栏按分类浏览，右侧卡片网格展示；点色块复制 hex，
 * 卡片可一键「载入到调色轮 / 发送到挑战 / 导出 GPL / 存到我的调色板」。
 * 搜索与分类都在本地对 paletteAll() 的结果过滤，输入即时生效。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast, switchTab } from '../lib/state'
import { pickSave, copyText } from '../lib/util'

const cats = ref(['全部'])
const all = ref([])
const cat = ref('全部')
const keyword = ref('')
const busy = ref(false)
const expanded = ref({}) // id -> 是否展开 desc
const saving = ref('') // 正在收藏的色板 id

async function load() {
  busy.value = true
  try {
    const [list, categories] = await Promise.all([api.palette.paletteAll(), api.palette.paletteCategories()])
    all.value = list || []
    cats.value = ['全部', ...(categories || [])]
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

/** 分类 + 关键词本地过滤（后端 paletteFilter 的规则一致：名称/英文名/作者/描述） */
const list = computed(() => {
  const k = keyword.value.trim().toLowerCase()
  return all.value.filter((p) => {
    if (cat.value !== '全部' && p.category !== cat.value) return false
    if (!k) return true
    return [p.name, p.name_en, p.author, p.desc].some((s) => String(s || '').toLowerCase().includes(k))
  })
})

function countOf(c) {
  return c === '全部' ? all.value.length : all.value.filter((p) => p.category === c).length
}

function toggleDesc(p) {
  expanded.value = { ...expanded.value, [p.id]: !expanded.value[p.id] }
}

async function copy(hex) {
  if (await copyText(hex)) toast('已复制 ' + hex)
  else toast('复制失败')
}

/** 载入到调色轮：以第一个颜色作为基准色 */
function loadIntoWheel(p) {
  if (!p.colors?.length) return
  sessionStorage.setItem('pp.colorWheel.base', p.colors[0])
  switchTab(1)
  toast('已把「' + p.name + '」的主色送到调色轮')
}

/** 发送到调色板挑战：整组颜色走 sessionStorage */
function sendToChallenge(p) {
  if (!p.colors?.length) return
  sessionStorage.setItem('pp.challenge.palette', JSON.stringify(p.colors))
  switchTab(45)
  toast('已把「' + p.name + '」发送到挑战')
}

/** 导出 .gpl（GIMP / Aseprite 通用） */
async function exportGpl(p) {
  try {
    const path = await pickSave(`${p.id || p.name}.gpl`, 'gpl', 'GIMP 调色板')
    if (!path) return
    await api.palette.paletteExportGpl(p.name, p.colors, path)
    toast('已导出到 ' + path, 2600)
  } catch (e) {
    toast(String(e), 3000)
  }
}

/** 收藏到「我的调色板」 */
async function saveToVault(p) {
  saving.value = p.id
  try {
    await api.palette.vaultAdd(p.name, '内置色板', p.desc || p.name_en || '', p.colors)
    toast('已存入我的调色板')
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    saving.value = ''
  }
}

onMounted(load)
</script>

<template>
  <Page title="配色灵感" sub="64 套经典像素配色，点色块复制，一键载入调色轮或发起挑战">
    <div class="lib">
      <!-- 左侧分类 -->
      <aside class="card side">
        <div class="card-title">🎨 分类</div>
        <button
          v-for="c in cats"
          :key="c"
          class="cat"
          :class="{ active: c === cat }"
          @click="cat = c"
        >
          <span class="cat-name">{{ c }}</span>
          <span class="cat-num">{{ countOf(c) }}</span>
        </button>
      </aside>

      <div class="col">
        <!-- 筛选区 -->
        <div class="card">
          <div class="row-wrap">
            <input
              v-model="keyword"
              class="input grow"
              style="min-width: 200px"
              placeholder="搜索名称 / 英文名 / 作者 / 描述"
              spellcheck="false"
            />
            <span class="value-chip">共 {{ list.length }} 套</span>
          </div>
          <div class="segmented wrap" style="margin-top: 10px">
            <button
              v-for="c in cats"
              :key="'seg-' + c"
              :class="{ active: c === cat }"
              @click="cat = c"
            >
              {{ c }}
            </button>
          </div>
        </div>

        <!-- 色板卡片网格 -->
        <div v-if="list.length" class="cards">
          <div v-for="p in list" :key="p.id" class="pl-card">
            <div class="pl-head">
              <div class="pl-title">
                <span class="pl-name">{{ p.name }}</span>
                <span class="pl-en mono">{{ p.name_en }}</span>
              </div>
              <span class="badge">{{ p.colors.length }} 色</span>
            </div>

            <div class="pl-meta muted">
              <span>{{ p.category }}</span>
              <span v-if="p.author">· {{ p.author }}</span>
            </div>

            <!-- 色块条：点击复制 -->
            <div class="pl-swatches">
              <button
                v-for="(c, i) in p.colors"
                :key="p.id + '-' + i"
                class="pl-swatch"
                :style="{ background: c }"
                :title="c + '（点击复制）'"
                @click="copy(c)"
              ></button>
            </div>

            <!-- 展开的描述 -->
            <p v-if="p.desc" class="pl-desc" :class="{ open: expanded[p.id] }">
              {{ p.desc }}
            </p>
            <button v-if="p.desc" class="btn btn-ghost btn-sm pl-more" @click="toggleDesc(p)">
              {{ expanded[p.id] ? '收起说明' : '展开说明' }}
            </button>

            <div class="pl-actions">
              <button class="btn btn-sm btn-primary" @click="loadIntoWheel(p)">载入到调色轮</button>
              <button class="btn btn-sm" @click="sendToChallenge(p)">发送到挑战</button>
              <button class="btn btn-sm" @click="exportGpl(p)">导出 GPL</button>
              <button class="btn btn-sm" :disabled="saving === p.id" @click="saveToVault(p)">
                {{ saving === p.id ? '保存中…' : '存到我的调色板' }}
              </button>
            </div>
          </div>
        </div>

        <div v-else class="empty">
          <span class="big">🎨</span>
          <span>{{ busy ? '读取色板库…' : '没有匹配的色板，换个关键词或分类试试。' }}</span>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.lib {
  display: grid;
  grid-template-columns: 176px 1fr;
  gap: 14px;
  align-items: start;
}
.side {
  position: sticky;
  top: 0;
  padding: 12px 10px;
}
.cat {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  width: 100%;
  border: none;
  background: transparent;
  color: var(--text-2);
  padding: 7px 9px;
  border-radius: 6px;
  font-size: 12.5px;
  cursor: pointer;
  text-align: left;
}
.cat:hover {
  background: var(--hover-bg);
  color: var(--accent);
}
.cat.active {
  background: var(--accent-soft);
  color: var(--accent-ink);
  font-weight: 600;
}
.cat-num {
  font-size: 11px;
  color: var(--text-dim);
  font-variant-numeric: tabular-nums;
}
.segmented.wrap {
  flex-wrap: wrap;
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
  gap: 12px;
}
.pl-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  background: var(--card);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  padding: 12px 12px 10px;
}
.pl-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}
.pl-title {
  display: flex;
  flex-direction: column;
  min-width: 0;
}
.pl-name {
  font-weight: 600;
  color: var(--text);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.pl-en {
  font-size: 10.5px;
  color: var(--text-dim);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.pl-meta {
  display: flex;
  gap: 4px;
  font-size: 11px;
}
.pl-swatches {
  display: flex;
  height: 44px;
  border-radius: 6px;
  overflow: hidden;
  border: 1px solid var(--border-soft);
  margin: 2px 0 4px;
}
.pl-swatch {
  flex: 1;
  border: none;
  padding: 0;
  cursor: pointer;
  transition: transform 0.12s;
}
.pl-swatch:hover {
  transform: scaleY(1.06);
}
.pl-desc {
  margin: 0;
  font-size: 11.5px;
  line-height: 1.55;
  color: var(--text-2);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.pl-desc.open {
  display: block;
  -webkit-line-clamp: unset;
  line-clamp: unset;
}
.pl-more {
  align-self: flex-start;
  padding: 0 4px;
  font-size: 11px;
}
.pl-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 2px;
}
</style>
