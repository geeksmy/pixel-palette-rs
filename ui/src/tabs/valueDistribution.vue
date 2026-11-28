<script setup>
/**
 * 明暗分阶（id 20）—— 图片明暗分布分析。
 *
 * 1) api.color.imageValueHistogram(png) → { buckets[11], total, labels[11] }
 *    画 11 根柱子（高度按最大值归一化，柱下 label，柱上数量）。
 * 2) api.ops.quantize(png, 6) 取调色板，对每个色调 api.color.valueReading(hex)
 *    得灰度，按灰度排序成一条「明暗阶梯」横向色带。
 * 3) 右侧按柱状分布做简单阈值判断，给 2~3 条文字建议。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64, inkOn } from '../lib/util'

const im = useImage()

const hist = ref(null) // { buckets, total, labels }
const ladder = ref([]) // [{ hex, gray, band }]
const busy = ref(false)

const hasData = computed(() => !!hist.value?.buckets?.length)

const maxBucket = computed(() => {
  if (!hasData.value) return 1
  return Math.max(1, ...hist.value.buckets)
})

/** 柱子高度（%） */
function hPct(v) {
  return Math.max(0.8, (v / maxBucket.value) * 100) + '%'
}

/** 每档占比 */
function share(v) {
  const t = hist.value?.total || 0
  if (!t) return '0%'
  return ((v / t) * 100).toFixed(1) + '%'
}

/** 更规整的柱顶数量：过千用 k 缩写 */
function cnt(v) {
  if (v >= 10000) return (v / 1000).toFixed(0) + 'k'
  if (v >= 1000) return (v / 1000).toFixed(1) + 'k'
  return String(v)
}

async function run() {
  if (!im.image.value) {
    toast('请先选择一张图片')
    return
  }
  busy.value = true
  try {
    const png = bareB64(im.image.value.png)
    hist.value = await api.color.imageValueHistogram(png)

    // 取 6 色 → 逐色读明度 → 按灰度升序排成阶梯
    const q = await api.ops.quantize(png, 6)
    const hexes = q?.palette || []
    const readings = await Promise.all(
      hexes.map(async (hex) => {
        try {
          const r = await api.color.valueReading(hex)
          return { hex, gray: r.gray, band: r.band }
        } catch {
          return { hex, gray: 0, band: '' }
        }
      })
    )
    ladder.value = readings.sort((a, b) => a.gray - b.gray)
  } catch (e) {
    toast('分析失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

/** 换图：清掉分析结果 */
function clearImage() {
  im.clear()
  hist.value = null
  ladder.value = []
}

/** 分布解读：把 11 档分成暗部 0-2 / 中间调 3-7 / 高光 8-10 */
const reading = computed(() => {
  if (!hasData.value) return []
  const b = hist.value.buckets
  const total = hist.value.total || 1
  const ratio = (arr) => arr.reduce((s, v) => s + v, 0) / total

  const dark = ratio(b.slice(0, 3))
  const mid = ratio(b.slice(3, 8))
  const light = ratio(b.slice(8))
  const out = []

  if (dark > 0.6) {
    out.push({
      tone: 'warn',
      text: `暗部占比 ${(dark * 100).toFixed(0)}%，画面偏闷，可以提亮中间调或加一个高光台阶。`
    })
  } else if (dark < 0.06) {
    out.push({
      tone: 'info',
      text: `暗部只有 ${(dark * 100).toFixed(0)}%，缺少压得住画面的深色，容易发飘。`
    })
  }

  if (mid > 0.75) {
    out.push({
      tone: 'warn',
      text: `中间调占了 ${(mid * 100).toFixed(0)}%，明暗层次挤在一起，建议拉开两端。`
    })
  }

  if (light > 0.55) {
    out.push({
      tone: 'warn',
      text: `高光占比 ${(light * 100).toFixed(0)}%，亮部过曝会吃掉体积感，收一点高光范围。`
    })
  } else if (light < 0.03) {
    out.push({
      tone: 'info',
      text: '几乎没有高光，画面会显得平，主角/金属面可以补一点亮部。'
    })
  }

  // 极端档位是否被占满（0 和 10 都有像素说明宽容度不错）
  if (b[0] > 0 && b[10] > 0) {
    out.push({ tone: 'ok', text: '黑场与白场都有落点，明度跨度是完整的。' })
  }

  if (!out.length) {
    out.push({ tone: 'ok', text: '三档分布比较均衡，明暗结构健康。' })
  }
  return out.slice(0, 3)
})
</script>

<template>
  <Page title="明暗分阶" sub="看清画面的 11 档明度分布，再排一条明暗阶梯">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 图片</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="im.set" />
        <template v-else>
          <div class="thumb checker">
            <img :src="'data:image/png;base64,' + bareB64(im.image.value.png)" class="pixelated" alt="" />
          </div>
          <div class="row" style="margin-top: 10px">
            <span class="muted mono">
              {{ im.image.value.width }}×{{ im.image.value.height }} ·
              {{ im.image.value.colors }} 色
            </span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="clearImage">换一张</button>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">🎛 分析</div>
        <button class="btn btn-primary" :disabled="busy || !im.hasImage.value" @click="run">
          {{ busy ? '分析中…' : '开始分析' }}
        </button>
        <p class="muted" style="margin: 12px 0 0; line-height: 1.6">
          直方图把 0~255 的灰度均分成 11 档（每档 25.5 级），
          柱高是该档像素数相对最大值的比例。左暗右亮。
        </p>
        <div v-if="hasData" class="kv" style="margin-top: 10px">
          <span>不透明像素</span><span class="mono">{{ hist.total }}</span>
        </div>
      </div>
    </div>

    <div v-if="!hasData" class="empty" style="margin-top: 14px">
      <div class="big">📊</div>
      <div>载入图片后点「开始分析」，看明暗分布与阶梯</div>
    </div>

    <template v-else>
      <div class="card" style="margin-top: 14px">
        <div class="card-title">📊 明度直方图（11 档）</div>
        <div class="chart">
          <div v-for="(v, i) in hist.buckets" :key="i" class="bar-col">
            <div class="bar-num mono">{{ cnt(v) }}</div>
            <div class="bar-track">
              <div class="bar" :style="{ height: hPct(v) }" :title="`${hist.labels[i]} · ${v} px（${share(v)}）`"></div>
            </div>
            <div class="bar-label mono">{{ hist.labels[i] }}</div>
          </div>
        </div>
      </div>

      <div class="grid-2" style="margin-top: 14px">
        <div class="card">
          <div class="card-title">🪜 明暗阶梯</div>
          <div v-if="ladder.length" class="ladder">
            <div
              v-for="c in ladder"
              :key="c.hex"
              class="rung"
              :style="{ background: c.hex, color: inkOn(c.hex) }"
              :title="`${c.hex} · gray ${c.gray}`"
            >
              <span class="rung-hex mono">{{ c.hex }}</span>
              <span class="rung-gray mono">gray {{ c.gray }}</span>
            </div>
          </div>
          <div v-else class="muted">量化后没有取到颜色。</div>
          <p class="muted" style="margin: 10px 0 0; line-height: 1.6">
            按灰度从小到大排列。相邻两格 gray 差小于 12 就容易糊在一起。
          </p>
        </div>

        <div class="card">
          <div class="card-title">🔎 分布解读</div>
          <div class="col" style="gap: 8px">
            <div v-for="(r, i) in reading" :key="i" class="advice" :class="'t-' + r.tone">
              <span class="dot"></span>
              <span>{{ r.text }}</span>
            </div>
          </div>
        </div>
      </div>
    </template>
  </Page>
</template>

<style scoped>
.thumb {
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background: var(--preview-bg);
  padding: 8px;
  min-height: 160px;
}
.thumb img {
  max-width: 100%;
  max-height: 240px;
  object-fit: contain;
  display: block;
}
.chart {
  display: flex;
  align-items: flex-end;
  gap: 6px;
  height: 210px;
  padding-top: 6px;
}
.bar-col {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  height: 100%;
}
.bar-num {
  font-size: 0.77em;
  color: var(--text-dim);
  margin-bottom: 3px;
  white-space: nowrap;
}
.bar-track {
  flex: 1;
  width: 100%;
  display: flex;
  align-items: flex-end;
  background: var(--bg-alt);
  border-radius: 3px;
  overflow: hidden;
}
.bar {
  width: 100%;
  background: var(--accent);
  border-radius: 3px 3px 0 0;
  transition: height 0.25s;
  min-height: 2px;
}
.bar-label {
  font-size: 0.8em;
  color: var(--text-dim);
  margin-top: 4px;
}
.ladder {
  display: flex;
  border-radius: 8px;
  overflow: hidden;
  border: 1px solid var(--border);
}
.rung {
  flex: 1;
  min-width: 0;
  height: 96px;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  align-items: center;
  padding-bottom: 6px;
  gap: 2px;
}
.rung-hex,
.rung-gray {
  font-size: 0.73em;
  /* 文字色由 inkOn(hex) 按底色明暗给，避免浅色格上看不清 */
  white-space: nowrap;
}
.advice {
  display: flex;
  gap: 8px;
  align-items: flex-start;
  font-size: 0.96em;
  color: var(--text-2);
  line-height: 1.6;
}
.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  margin-top: 6px;
  flex: 0 0 auto;
  background: var(--text-dim);
}
.t-warn .dot {
  background: var(--accent);
}
.t-ok .dot {
  background: var(--accent);
  opacity: 0.55;
}
.t-info .dot {
  background: var(--border);
  border: 1px solid var(--text-dim);
}
</style>
