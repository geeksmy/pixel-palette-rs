<script setup>
/**
 * 配色陷阱（id 22）—— 用一组颜色跑 palette_traps 体检。
 *
 * - 顶部：api.palette.paletteHealth(colors) 给总分与等级。
 * - 正文：api.palette.paletteTraps(colors) 返回 [{ level, title, detail, colors }]，
 *   level 后端用的是中文「危险 / 注意 / 提示」，这里映射成红 / 橙 / 灰三档徽标。
 */
import { ref, computed, watch } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'

// 默认 6 个颜色，覆盖「暗部 / 中间调 / 高光 / 对比色」几种常见冲突
const colors = ref(['#1E1E1E', '#3D5A80', '#98C1D9', '#EE6C4D', '#F4D35E', '#F7F7F7'])

const traps = ref([])
const health = ref(null)
const busy = ref(false)
const checked = ref(false)

const valid = computed(() => colors.value.filter((c) => /^#[0-9a-fA-F]{6}$/.test(c)))

/** level 中文 → 语义类名，未匹配时退回 info */
function levelClass(level) {
  const s = String(level || '').trim()
  if (s === '危险' || s === 'danger') return 'danger'
  if (s === '注意' || s === 'warn') return 'warn'
  return 'info'
}

/** 等级文字，保持后端原文，缺省给「提示」 */
function levelText(level) {
  const s = String(level || '').trim()
  if (s === 'danger') return '危险'
  if (s === 'warn') return '注意'
  if (s === 'info') return '提示'
  return s || '提示'
}

const scoreTone = computed(() => {
  const s = health.value?.score ?? 0
  if (s >= 80) return 'ok'
  if (s >= 60) return 'mid'
  return 'low'
})

async function analyze() {
  const list = valid.value
  if (!list.length) {
    toast('至少填一个有效的 #RRGGBB 颜色')
    return
  }
  // 去重后再送后端，避免重复色刷出一堆无意义陷阱
  const uniq = Array.from(new Set(list.map((c) => c.toUpperCase())))
  busy.value = true
  try {
    const [h, t] = await Promise.all([
      api.palette.paletteHealth(uniq),
      api.palette.paletteTraps(uniq)
    ])
    health.value = h
    // 按严重程度排序：危险 → 注意 → 提示
    const rank = { danger: 0, warn: 1, info: 2 }
    traps.value = [...(t || [])].sort((x, y) => rank[levelClass(x.level)] - rank[levelClass(y.level)])
    checked.value = true
  } catch (e) {
    toast('检测失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

function addColor() {
  if (colors.value.length >= 16) {
    toast('最多 16 个颜色')
    return
  }
  // 新颜色取一个中性灰，避免立刻又造出一个陷阱
  colors.value.push('#808080')
}

function removeColor(i) {
  if (colors.value.length <= 1) {
    toast('至少保留一个颜色')
    return
  }
  colors.value.splice(i, 1)
}

function reset() {
  colors.value = ['#1E1E1E', '#3D5A80', '#98C1D9', '#EE6C4D', '#F4D35E', '#F7F7F7']
  traps.value = []
  health.value = null
  checked.value = false
}

// 颜色变了就作废上一次结果，避免显示过期结论
watch(colors, () => {
  if (checked.value) checked.value = false
}, { deep: true })
</script>

<template>
  <Page title="配色陷阱" sub="把一组颜色过一遍体检，提前发现会糊在一起的地方">
    <template #head>
      <div class="row-wrap" style="margin: 6px 0 12px">
        <button class="btn btn-primary" :disabled="busy" @click="analyze">
          {{ busy ? '检测中…' : '开始体检' }}
        </button>
        <button class="btn btn-sm" @click="reset">↺ 重置</button>
      </div>
    </template>

    <div class="grid-2">
      <div class="card">
        <div class="card-title">🎨 配色（{{ colors.length }} 色）</div>
        <div class="col" style="gap: 8px">
          <div v-for="(c, i) in colors" :key="i" class="row">
            <ColorField v-model="colors[i]" />
            <span class="spacer"></span>
            <button class="btn btn-sm btn-danger" :disabled="colors.length <= 1" @click="removeColor(i)">
              删除
            </button>
          </div>
        </div>
        <button class="btn btn-sm" style="margin-top: 10px" @click="addColor">＋ 添加颜色</button>
      </div>

      <div class="card">
        <div class="card-title">🩺 配色健康度</div>
        <template v-if="health">
          <div class="score-row">
            <div class="score-num" :class="'s-' + scoreTone">{{ health.score }}</div>
            <div class="score-side">
              <span class="badge" :class="{ 'badge-accent': health.grade === 'A' }">等级 {{ health.grade }}</span>
              <div class="muted mono" style="margin-top: 4px">
                {{ health.unique }} 色 · {{ health.duplicate_pairs }} 对重复
              </div>
            </div>
          </div>
          <div class="progress" style="margin-top: 10px">
            <i :style="{ width: Math.max(1, health.score) + '%' }"></i>
          </div>
          <p class="muted" style="margin: 10px 0 0; line-height: 1.6">
            健康度综合了明度跨度、色相跨度、重复色与发灰的中间色数量。
          </p>
        </template>
        <div v-else class="muted" style="line-height: 1.6">
          还没有检测结果。点上方「开始体检」跑一次。
        </div>
      </div>
    </div>

    <div v-if="!checked" class="empty" style="margin-top: 14px">
      <div class="big">🚨</div>
      <div>填好颜色后点「开始体检」，看看有没有会翻车的地方</div>
    </div>

    <div v-else-if="!traps.length" class="empty" style="margin-top: 14px">
      <div class="big">👍</div>
      <div>没有发现明显陷阱，配色很稳 👍</div>
    </div>

    <div v-else style="margin-top: 14px">
      <div class="row" style="margin-bottom: 8px">
        <span class="muted">共 {{ traps.length }} 条</span>
      </div>
      <div class="col" style="gap: 10px">
        <div v-for="(t, i) in traps" :key="i" class="trap" :class="'lv-' + levelClass(t.level)">
          <div class="trap-head">
            <span class="badge" :class="'tb-' + levelClass(t.level)">{{ levelText(t.level) }}</span>
            <b class="trap-title">{{ t.title }}</b>
          </div>
          <div class="trap-detail">{{ t.detail }}</div>
          <div v-if="t.colors && t.colors.length" class="row" style="gap: 4px; margin-top: 8px">
            <span
              v-for="c in t.colors"
              :key="c"
              class="trap-swatch"
              :style="{ background: c }"
              :title="c"
            ></span>
            <span class="muted mono" style="margin-left: 4px">{{ t.colors.join('  ') }}</span>
          </div>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.score-row {
  display: flex;
  align-items: center;
  gap: 14px;
}
.score-num {
  font-size: 2.6em;
  font-weight: 700;
  line-height: 1;
  color: var(--accent);
}
.s-ok {
  color: var(--accent-ink);
}
.s-mid {
  color: var(--text-2);
}
.s-low {
  color: var(--text-dim);
}
.score-side {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.trap {
  border: 1px solid var(--border-soft);
  border-left-width: 3px;
  border-radius: var(--radius-card);
  background: var(--card-2);
  padding: 10px 12px;
}
/* 等级语义色：用页面本地 CSS 变量，浅色/深色主题各给一组 */
.lv-danger {
  --lv-border: #e53935;
  --lv-bg: #ffebee;
  --lv-ink: #c62828;
  border-left-color: var(--lv-border);
}
.lv-warn {
  --lv-border: #ffa726;
  --lv-bg: #fff3e0;
  --lv-ink: #e65100;
  border-left-color: var(--lv-border);
}
.lv-info {
  --lv-border: var(--border);
  --lv-bg: var(--bg-alt);
  --lv-ink: var(--text-2);
  border-left-color: var(--lv-border);
}
html[data-theme='dark'] .lv-danger {
  --lv-border: #e53935;
  --lv-bg: #4a1f24;
  --lv-ink: #ff8a80;
}
html[data-theme='dark'] .lv-warn {
  --lv-border: #ffa726;
  --lv-bg: #3a3020;
  --lv-ink: #ffb74d;
}
html[data-theme='dark'] .lv-info {
  --lv-border: var(--border);
  --lv-bg: var(--bg-alt);
  --lv-ink: var(--text-dim);
}
.trap-head {
  display: flex;
  align-items: center;
  gap: 8px;
}
.trap-title {
  font-size: 1em;
  color: var(--text);
}
.trap-detail {
  margin-top: 6px;
  font-size: 0.95em;
  line-height: 1.65;
  color: var(--text-2);
}
.tb-danger {
  background: var(--lv-bg);
  border-color: var(--lv-border);
  color: var(--lv-ink);
}
.tb-warn {
  background: var(--lv-bg);
  border-color: var(--lv-border);
  color: var(--lv-ink);
}
.tb-info {
  background: var(--lv-bg);
  border-color: var(--lv-border);
  color: var(--lv-ink);
}
.trap-swatch {
  width: 18px;
  height: 18px;
  border-radius: 4px;
  border: 1px solid var(--border);
  display: inline-block;
}
</style>
