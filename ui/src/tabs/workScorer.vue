<script setup>
/**
 * 作品评分 —— 一张图从四个维度打分，各 25 分，合计 100。
 *
 * 配色分：extractColors → paletteHealth.score
 * 明暗分：imageValueHistogram 的分布（挤在一两个桶里要扣分）
 * 规整分：gridAnalysis 的 is_pixel_perfect / suggested_scale
 * 结构分：symmetryCheck 的左右/上下对称百分比
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64, pct, stars } from '../lib/util'

const im = useImage()

const busy = ref(false)
const done = ref(false)

/* 四项原始结果 */
const colors = ref([]) // 提取出的色板
const health = ref(null) // paletteHealth
const hist = ref(null) // valueHistogram
const grid = ref(null) // gridAnalysis
const sym = ref(null) // symmetryCheck

/* ------------------------------------------------------------ 分项打分（各 0~25） */
const colorScore = computed(() => {
  const s = Number(health.value?.score)
  if (!Number.isFinite(s)) return 0
  return Math.round((s / 100) * 25)
})

/** 明暗：看用到几个桶 + 是否全挤在一个桶里 */
const valueScore = computed(() => {
  const b = hist.value?.buckets || []
  const total = Number(hist.value?.total) || 0
  if (!total || !b.length) return 0
  const used = b.filter((n) => n > 0).length
  const peak = Math.max(...b) / total // 最大桶占比
  // 用到的桶越多越好（6 个及以上算满分档）
  const spread = Math.min(1, used / 6)
  // 单桶占比超过 55% 开始扣分，完全集中时几乎归零
  const penalty = Math.max(0, peak - 0.55) / 0.45
  return Math.round(25 * spread * (1 - penalty * 0.85))
})

/** 规整：像素完美 + 干净的可整除倍率 */
const gridScore = computed(() => {
  const g = grid.value
  if (!g) return 0
  const c = Number(g.colors) || 0
  const scale = Number(g.suggested_scale) || 1
  // 基础分：像素完美 15，色数克制但不算完美 9，其余 4
  const base = g.is_pixel_perfect ? 15 : c <= 64 ? 9 : 4
  // 倍率分：倍率越大说明越像整格画出来的
  const bonus = scale >= 8 ? 10 : scale >= 4 ? 8 : scale >= 2 ? 6 : 2
  return Math.min(25, base + bonus)
})

/** 结构：取左右/上下里更好的那一侧 */
const symScore = computed(() => {
  const s = sym.value
  if (!s) return 0
  const h = Number(s.horizontal) || 0
  const v = Number(s.vertical) || 0
  return Math.round((Math.max(h, v) / 100) * 25)
})

/* ------------------------------------------------------------ 总分 */
const total = computed(() => colorScore.value + valueScore.value + gridScore.value + symScore.value)

/** 100 分制映射到 1~5 星 */
const starText = computed(() => stars(total.value / 20))

const grade = computed(() => {
  const t = total.value
  if (t >= 90) return 'S'
  if (t >= 80) return 'A'
  if (t >= 70) return 'B'
  if (t >= 60) return 'C'
  return 'D'
})

/** 四项：分数 + 一句评语 */
const items = computed(() => [
  {
    key: 'color',
    icon: '🎨',
    title: '配色',
    score: colorScore.value,
    text: health.value
      ? `共 ${health.value.count} 色（${health.value.unique} 个不重复），等级 ${health.value.grade}，明度跨度 ${health.value.value_spread}、色相跨度 ${health.value.hue_spread}。`
      : '还没有数据'
  },
  {
    key: 'value',
    icon: '🌗',
    title: '明暗',
    score: valueScore.value,
    text: hist.value
      ? (() => {
          const b = hist.value.buckets || []
          const used = b.filter((n) => n > 0).length
          const peak = Math.max(...b) / (Number(hist.value.total) || 1)
          if (peak > 0.75) return `明暗几乎全挤在 1 个色阶（占 ${pct(peak)}），画面偏平。`
          if (used <= 2) return `只用到 ${used} 个色阶，层次偏少。`
          return `覆盖 ${used} 个色阶，最集中的一档占 ${pct(peak)}，层次${used >= 5 ? '不错' : '可以再丰富些'}。`
        })()
      : '还没有数据'
  },
  {
    key: 'grid',
    icon: '📐',
    title: '规整',
    score: gridScore.value,
    text: grid.value
      ? `${grid.value.width}×${grid.value.height}，${grid.value.colors} 色，建议倍率 ${grid.value.suggested_scale}×，${grid.value.is_pixel_perfect ? '是像素画尺寸' : '不是标准像素画尺寸'}。`
      : '还没有数据'
  },
  {
    key: 'sym',
    icon: '🪞',
    title: '结构',
    score: symScore.value,
    text: sym.value
      ? `左右 ${pct((Number(sym.value.horizontal) || 0) / 100)}，上下 ${pct((Number(sym.value.vertical) || 0) / 100)}，${sym.value.best}。`
      : '还没有数据'
  }
])

/* ------------------------------------------------------------ 改进建议 */
const suggestions = computed(() => {
  const out = []
  if (colorScore.value < 18) {
    out.push(
      health.value?.tips?.length
        ? `配色：${health.value.tips[0]}`
        : '配色：减少重复色与脏色，把色相拉开一些，画面会更透气。'
    )
  }
  if (valueScore.value < 18) {
    out.push('明暗：现在层次压在少数色阶上，补 1～2 级亮部或暗部，体积感会明显变好。')
  }
  if (gridScore.value < 18) {
    out.push(
      grid.value && !grid.value.is_pixel_perfect
        ? '规整：画布尺寸不是常见像素规格，改成 16/32/64 的整数倍再画，缩放时不会糊。'
        : '规整：试着按整格作画（先定格子再填色），边缘会更干脆。'
    )
  }
  if (symScore.value < 18) {
    out.push('结构：左右或上下对齐程度不高，人像/物件可以先用中线定骨架再细化。')
  }
  if (!out.length) out.push('四项都不错，可以尝试更复杂的题材或减少色数挑战更高难度。')
  return out
})

/* ------------------------------------------------------------ 执行 */
function onLoaded(img) {
  im.set(img)
  done.value = false
  colors.value = []
  health.value = null
  hist.value = null
  grid.value = null
  sym.value = null
}

async function score() {
  if (!im.image.value?.png || busy.value) return
  busy.value = true
  try {
    const png = bareB64(im.image.value.png)
    // 四个后端命令互不依赖，并行跑
    const [cols, hv, gv, sv] = await Promise.all([
      api.ops.extractColors(png, 16),
      api.color.imageValueHistogram(png),
      api.ops.gridAnalysis(png),
      api.ops.symmetryCheck(png)
    ])
    colors.value = cols || []
    hist.value = hv
    grid.value = gv
    sym.value = sv
    // paletteHealth 依赖 extractColors 的结果，只能串行
    if (colors.value.length) {
      health.value = await api.palette.paletteHealth(colors.value)
    }
    done.value = true
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

function reset() {
  im.clear()
  done.value = false
  colors.value = []
  health.value = null
  hist.value = null
  grid.value = null
  sym.value = null
}
</script>

<template>
  <Page title="作品评分" sub="从配色、明暗、规整、结构四个角度给作品打分">
    <div class="grid-2" style="align-items: start; gap: 14px">
      <!-- 左：载图 + 总分 -->
      <div class="col" style="gap: 14px">
        <div class="card">
          <div class="card-title">1️⃣ 载入作品</div>
          <ImageDrop label="把作品拖到这里，或点击选择" :height="190" @loaded="onLoaded" />
          <div v-if="im.image.value" class="row-wrap" style="margin-top: 8px">
            <span class="badge">{{ im.image.value.width }} × {{ im.image.value.height }}</span>
            <span class="badge">{{ im.image.value.colors }} 色</span>
            <span class="spacer"></span>
            <button class="btn btn-sm btn-ghost" @click="reset">清除</button>
          </div>
          <div class="row-wrap" style="margin-top: 12px">
            <button class="btn btn-primary" :disabled="!im.image.value || busy" @click="score">
              {{ busy ? '评分中…' : '⭐ 开始评分' }}
            </button>
          </div>
        </div>

        <div v-if="done" class="card total-card">
          <div class="row" style="align-items: flex-end; gap: 10px">
            <span class="total-num mono">{{ total }}</span>
            <span class="muted" style="padding-bottom: 6px">/ 100</span>
            <span class="spacer"></span>
            <span class="badge badge-accent grade">{{ grade }}</span>
          </div>
          <div class="star-line">{{ starText }}</div>
          <div class="progress" style="margin-top: 10px">
            <i :style="{ width: total + '%' }"></i>
          </div>
          <div class="muted" style="margin-top: 8px; font-size: 0.86em">
            四项各 25 分，按下方细则相加。
          </div>
        </div>
      </div>

      <!-- 右：四项 + 建议 -->
      <div class="col" style="gap: 14px">
        <div v-if="!im.image.value" class="card">
          <div class="empty">
            <div class="big">⭐</div>
            <div>先载入一张作品，再点「开始评分」</div>
          </div>
        </div>

        <template v-else-if="done">
          <div class="grid-2" style="gap: 12px">
            <div v-for="it in items" :key="it.key" class="card item">
              <div class="item-head">
                <span class="item-title">{{ it.icon }} {{ it.title }}</span>
                <span class="item-score mono">{{ it.score }}<span class="muted">/25</span></span>
              </div>
              <div class="progress" style="margin: 8px 0">
                <i :style="{ width: (it.score / 25) * 100 + '%' }"></i>
              </div>
              <div class="item-text muted">{{ it.text }}</div>
            </div>
          </div>

          <div class="card">
            <div class="card-title">🛠 改进建议</div>
            <ul class="tips">
              <li v-for="(s, i) in suggestions" :key="i">{{ s }}</li>
            </ul>
          </div>

          <div class="card">
            <div class="card-title">🎨 提取到的色板（前 16 色）</div>
            <div class="pal">
              <Swatch v-for="(c, i) in colors" :key="c + i" :color="c" :size="24" />
            </div>
            <div class="muted" style="margin-top: 8px; font-size: 0.86em">
              配色分基于这 {{ colors.length }} 个颜色计算。
            </div>
          </div>
        </template>

        <div v-else class="card">
          <span class="muted">点「开始评分」后在这里显示四项明细。</span>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.total-card {
  display: flex;
  flex-direction: column;
}
.total-num {
  font-size: 3.1em;
  font-weight: 700;
  line-height: 1;
  color: var(--accent);
}
.grade {
  font-size: 1.05em;
  padding: 3px 10px;
}
.star-line {
  margin-top: 6px;
  font-size: 1.25em;
  color: var(--accent);
  letter-spacing: 2px;
}
.item {
  display: flex;
  flex-direction: column;
}
.item-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
}
.item-title {
  font-weight: 600;
  font-size: 0.96em;
}
.item-score {
  font-size: 1.15em;
  font-weight: 600;
  color: var(--text);
}
.item-text {
  font-size: 0.86em;
  line-height: 1.55;
}
.tips {
  margin: 4px 0 0;
  padding-left: 1.2em;
  display: flex;
  flex-direction: column;
  gap: 7px;
}
.tips li {
  line-height: 1.6;
  color: var(--text-2);
}
.pal {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
  margin-top: 8px;
}
</style>
