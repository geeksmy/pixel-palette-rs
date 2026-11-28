<script setup>
/**
 * 调色板对比（id 9）—— 两组调色板并排比较。
 *
 * 输入：左右各一个 textarea（每行一个 hex，也可用逗号 / 空格分隔）。
 * 解析后：色块行 + 色数统计 → Set 交集/差集 → 最近色对对比星级
 * → 两边各跑一次 paletteHealth 给出总分与等级。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import { toast } from '../lib/state'
import { stars } from '../lib/util'
import api from '../lib/api'

const leftText = ref('')
const rightText = ref('')
const allPalettes = ref([]) // 内置色板
const pickId = ref('')
const healthL = ref(null)
const healthR = ref(null)
const pairs = ref([])
const busy = ref(false)

/** 文本 → 去重后的 hex 数组（容忍 #、逗号、空格、换行） */
function parseHexList(text) {
  const raw = String(text || '')
    .split(/[\s,;]+/)
    .map((s) => s.trim())
    .filter(Boolean)
  const out = []
  for (let s of raw) {
    if (!s.startsWith('#')) s = '#' + s
    if (/^#[0-9a-fA-F]{3}$/.test(s)) s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3]
    if (!/^#[0-9a-fA-F]{6}$/.test(s)) continue
    const up = s.toUpperCase()
    if (!out.includes(up)) out.push(up)
  }
  return out
}

const left = computed(() => parseHexList(leftText.value))
const right = computed(() => parseHexList(rightText.value))

const onlyLeft = computed(() => left.value.filter((c) => !right.value.includes(c)))
const onlyRight = computed(() => right.value.filter((c) => !left.value.includes(c)))
const common = computed(() => left.value.filter((c) => right.value.includes(c)))

function rgb(hex) {
  const h = hex.replace('#', '')
  return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)]
}

/** 欧氏距离（RGB），用于找最接近的一对 */
function dist(a, b) {
  const [r1, g1, b1] = rgb(a)
  const [r2, g2, b2] = rgb(b)
  return Math.sqrt((r1 - r2) ** 2 + (g1 - g2) ** 2 + (b1 - b2) ** 2)
}

/** 对每个左色找右色里最近的一个，再逐对调 contrastScore */
async function buildPairs() {
  if (!left.value.length || !right.value.length) {
    pairs.value = []
    return
  }
  const matched = new Map()
  for (const a of left.value) {
    let best = null
    let bestD = Infinity
    for (const b of right.value) {
      const d = dist(a, b)
      if (d < bestD) {
        bestD = d
        best = b
      }
    }
    if (best) matched.set(a + '|' + best, { a, b: best, d: Math.round(bestD) })
  }
  const list = [...matched.values()]
  try {
    const scored = await Promise.all(
      list.map(async (p) => {
        try {
          const s = await api.color.contrastScore(p.a, p.b)
          return { ...p, stars: s.stars, comment: s.comment }
        } catch {
          return { ...p, stars: 0, comment: '' }
        }
      })
    )
    pairs.value = scored.sort((x, y) => y.stars - x.stars).slice(0, 6)
  } catch (e) {
    toast(String(e), 3000)
  }
}

/** 两边各跑一次健康度 */
async function buildHealth() {
  if (!left.value.length || !right.value.length) {
    healthL.value = null
    healthR.value = null
    return
  }
  try {
    const [l, r] = await Promise.all([
      api.palette.paletteHealth(left.value),
      api.palette.paletteHealth(right.value)
    ])
    healthL.value = l
    healthR.value = r
  } catch (e) {
    toast('健康度计算失败：' + e, 3000)
  }
}

async function analyze() {
  if (!left.value.length && !right.value.length) {
    toast('先在左右各填入一些颜色')
    return
  }
  busy.value = true
  try {
    await Promise.all([buildPairs(), buildHealth()])
  } finally {
    busy.value = false
  }
}

async function loadPalettes() {
  try {
    allPalettes.value = await api.palette.paletteAll()
  } catch (e) {
    toast('读取内置色板失败：' + e, 3000)
  }
}

/** 把选中的内置色板填到左侧 */
function fillLeft() {
  const p = allPalettes.value.find((x) => String(x.id) === String(pickId.value))
  if (!p) {
    toast('先选一套内置色板')
    return
  }
  leftText.value = (p.colors || []).join('\n')
  analyze()
}

onMounted(loadPalettes)

const statText = computed(() => {
  if (!left.value.length && !right.value.length) return ''
  return `共有 ${common.value.length} 色 · 仅左侧 ${onlyLeft.value.length} 色 · 仅右侧 ${onlyRight.value.length} 色`
})

function tone(score) {
  if (score >= 85) return 'ok'
  if (score >= 60) return 'mid'
  return 'low'
}
</script>

<template>
  <Page title="调色板对比" sub="两组配色并排比较：交集、差集、最近色对与健康度">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">◀ 左侧调色板</div>
        <textarea
          v-model="leftText"
          class="textarea mono"
          rows="6"
          placeholder="#FF8C00&#10;#2D2D30&#10;#F5F5F5  …（每行一个，或用逗号分隔）"
          spellcheck="false"
        ></textarea>
        <div class="row-wrap" style="margin-top: 8px">
          <select v-model="pickId" class="input" style="width: 180px">
            <option value="">从内置色板填入…</option>
            <option v-for="p in allPalettes" :key="p.id" :value="p.id">
              {{ p.name }}（{{ (p.colors || []).length }} 色）
            </option>
          </select>
          <button class="btn btn-sm" :disabled="!pickId" @click="fillLeft">填入左侧</button>
          <span class="spacer"></span>
          <span class="badge">{{ left.length }} 色</span>
        </div>
        <div v-if="left.length" class="sw-row">
          <span
            v-for="c in left"
            :key="c"
            class="sw"
            :style="{ background: c }"
            :title="c"
          ></span>
        </div>
      </div>

      <div class="card">
        <div class="card-title">右侧调色板 ▶</div>
        <textarea
          v-model="rightText"
          class="textarea mono"
          rows="6"
          placeholder="#1E1E1E&#10;#FFB74D&#10;#FFFFFF  …"
          spellcheck="false"
        ></textarea>
        <div class="row-wrap" style="margin-top: 8px">
          <button class="btn btn-primary" :disabled="busy" @click="analyze">
            {{ busy ? '比较中…' : '开始比较' }}
          </button>
          <span class="spacer"></span>
          <span class="badge">{{ right.length }} 色</span>
        </div>
        <div v-if="right.length" class="sw-row">
          <span
            v-for="c in right"
            :key="c"
            class="sw"
            :style="{ background: c }"
            :title="c"
          ></span>
        </div>
      </div>
    </div>

    <div v-if="!left.length && !right.length" class="empty" style="margin-top: 14px">
      <div class="big">⚖</div>
      <div>把两组 hex 填进上面的输入框，点「开始比较」</div>
    </div>

    <template v-else>
      <div class="card" style="margin-top: 14px">
        <div class="card-title">🔀 交集 / 差集</div>
        <div class="kv">
          <span>统计</span>
          <span>{{ statText }}</span>
        </div>
        <div class="hsep"></div>
        <div class="diff-block">
          <div class="diff-label">共有（{{ common.length }}）</div>
          <div class="sw-row">
            <span v-for="c in common" :key="c" class="sw" :style="{ background: c }" :title="c"></span>
            <span v-if="!common.length" class="muted">没有完全相同的颜色</span>
          </div>
        </div>
        <div class="diff-block">
          <div class="diff-label">仅左侧（{{ onlyLeft.length }}）</div>
          <div class="sw-row">
            <span v-for="c in onlyLeft" :key="c" class="sw" :style="{ background: c }" :title="c"></span>
            <span v-if="!onlyLeft.length" class="muted">—</span>
          </div>
        </div>
        <div class="diff-block">
          <div class="diff-label">仅右侧（{{ onlyRight.length }}）</div>
          <div class="sw-row">
            <span v-for="c in onlyRight" :key="c" class="sw" :style="{ background: c }" :title="c"></span>
            <span v-if="!onlyRight.length" class="muted">—</span>
          </div>
        </div>
      </div>

      <div class="grid-2" style="margin-top: 14px">
        <div class="card">
          <div class="card-title">⭐ 最接近的颜色对</div>
          <div v-if="pairs.length" class="col">
            <div v-for="p in pairs" :key="p.a + p.b" class="pair">
              <span class="sw" :style="{ background: p.a }" :title="p.a"></span>
              <span class="mono pair-hex">{{ p.a }}</span>
              <span class="muted">↔</span>
              <span class="sw" :style="{ background: p.b }" :title="p.b"></span>
              <span class="mono pair-hex">{{ p.b }}</span>
              <span class="spacer"></span>
              <span class="stars">{{ stars(p.stars) }}</span>
              <span class="muted mono">Δ{{ p.d }}</span>
            </div>
          </div>
          <div v-else class="muted">两边都有颜色时才计算最近色对。</div>
        </div>

        <div class="card">
          <div class="card-title">🩺 健康度</div>
          <div v-if="healthL" class="health">
            <div class="row">
              <span class="muted" style="width: 42px">左</span>
              <div class="progress grow">
                <i :style="{ width: Math.max(0, Math.min(100, healthL.score)) + '%' }"></i>
              </div>
              <span class="value-chip mono">{{ healthL.score }}</span>
              <span class="badge" :class="'g-' + tone(healthL.score)">{{ healthL.grade }}</span>
            </div>
          </div>
          <div v-if="healthR" class="health" style="margin-top: 8px">
            <div class="row">
              <span class="muted" style="width: 42px">右</span>
              <div class="progress grow">
                <i :style="{ width: Math.max(0, Math.min(100, healthR.score)) + '%' }"></i>
              </div>
              <span class="value-chip mono">{{ healthR.score }}</span>
              <span class="badge" :class="'g-' + tone(healthR.score)">{{ healthR.grade }}</span>
            </div>
          </div>
          <div v-if="!healthL && !healthR" class="muted">点「开始比较」后给出两组的分数。</div>
          <template v-else>
            <div class="hsep"></div>
            <div v-for="(t, i) in (healthL?.tips || []).slice(0, 2)" :key="'l' + i" class="tip">
              <span class="badge">左</span><span class="muted">{{ t }}</span>
            </div>
            <div v-for="(t, i) in (healthR?.tips || []).slice(0, 2)" :key="'r' + i" class="tip">
              <span class="badge">右</span><span class="muted">{{ t }}</span>
            </div>
          </template>
        </div>
      </div>
    </template>
  </Page>
</template>

<style scoped>
.sw-row {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 8px;
}
.sw {
  width: 22px;
  height: 22px;
  border-radius: 4px;
  border: 1px solid var(--border);
  display: inline-block;
}
.diff-block {
  margin-top: 8px;
}
.diff-label {
  font-size: 0.92em;
  color: var(--text-2);
}
.pair {
  display: flex;
  align-items: center;
  gap: 6px;
}
.pair-hex {
  font-size: 0.85em;
  color: var(--text-2);
}
.stars {
  color: var(--accent);
  letter-spacing: 1px;
}
.health {
  min-height: 22px;
}
.tip {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  margin-top: 6px;
}
.g-ok {
  border-color: var(--accent);
  color: var(--accent-ink);
}
.g-mid {
  color: var(--text-2);
}
.g-low {
  color: var(--text-dim);
}
</style>
