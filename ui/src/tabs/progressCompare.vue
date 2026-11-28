<script setup>
/**
 * 前后对比 —— 把旧作和新作并排比一比，看看进步在哪。
 *
 * 三路数据：
 * - ops.compareDraw(新作, 旧作, 30, 10)：逐像素相似度（旧作当参照）
 * - ops.extractColors：两图色数变化
 * - color.imageValueHistogram：明暗分布的迁移
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { bareB64, pct } from '../lib/util'

/* 两张图各自独立：old = 旧作（参照），next = 新作（待评估） */
const oldImg = ref(null)
const newImg = ref(null)

const busy = ref(false)
const done = ref(false)

const diff = ref(null) // DiffReport
const oldInfo = ref(null) // { colors: [] }
const newInfo = ref(null)
const oldHist = ref(null)
const newHist = ref(null)

const hasBoth = computed(() => !!oldImg.value?.png && !!newImg.value?.png)

/* ------------------------------------------------------------ 派生 */
const oldColorCount = computed(() => oldInfo.value?.colors?.length || 0)
const newColorCount = computed(() => newInfo.value?.colors?.length || 0)

/** 色数变化：正数=变多 */
const colorDelta = computed(() => newColorCount.value - oldColorCount.value)

/** 差异像素数 = 总像素 - 相同像素 */
const diffPixels = computed(() => {
  const d = diff.value
  if (!d) return 0
  return Math.max(0, (Number(d.total) || 0) - (Number(d.same) || 0))
})

const diffRatio = computed(() => {
  const t = Number(diff.value?.total) || 0
  return t ? diffPixels.value / t : 0
})

/** 色数分布（两边各取前 16 色的直方图，用于对比条） */
const colorBars = computed(() => {
  const a = oldColorCount.value
  const b = newColorCount.value
  const max = Math.max(1, a, b)
  return { a, b, max }
})

/** 明暗分布对比：把两边的 11 个桶归一化成百分比 */
const valueRows = computed(() => {
  const o = oldHist.value?.buckets || []
  const n = newHist.value?.buckets || []
  const ot = Number(oldHist.value?.total) || 0
  const nt = Number(newHist.value?.total) || 0
  const labels = oldHist.value?.labels || newHist.value?.labels || []
  return o.map((v, i) => ({
    label: labels[i] ?? String(i * 10),
    oldPct: ot ? v / ot : 0,
    newPct: nt ? (n[i] || 0) / nt : 0
  }))
})

/** 明暗最集中的一档，用于文字描述 */
function peakBucket(h) {
  const b = h?.buckets || []
  if (!b.length) return null
  const total = Number(h.total) || 0
  if (!total) return null
  let mi = 0
  for (let i = 1; i < b.length; i++) if (b[i] > b[mi]) mi = i
  return { value: mi * 10, pct: b[mi] / total }
}

/* ------------------------------------------------------------ 进步总结 */
const summary = computed(() => {
  const d = diff.value
  if (!d) return []
  const out = []

  // 1. 准确率
  const acc = Number(d.accuracy) || 0
  if (acc >= 0.9) {
    out.push(`和旧作相比相似度 ${pct(acc)}，整体走势几乎一致，属于同一路数的稳定发挥。`)
  } else if (acc >= 0.7) {
    out.push(`和旧作相似度 ${pct(acc)}，主体结构还在，改动集中在局部细节。`)
  } else {
    out.push(`和旧作相似度只有 ${pct(acc)}，两张图差别很大，更像是换了构图而不是打磨同一张。`)
  }

  // 2. 差异像素
  out.push(
    `共有 ${diffPixels.value} 个像素不同（占比 ${pct(diffRatio.value)}），其中你的多画 ${d.extra ?? 0} 个、漏画 ${d.missing ?? 0} 个、颜色偏差 ${d.color_off ?? 0} 个。`
  )

  // 3. 色数
  if (colorDelta.value > 0) {
    out.push(`色数从 ${oldColorCount.value} 增加到 ${newColorCount.value}（+${colorDelta.value}），细节更丰富，注意别让画面变脏。`)
  } else if (colorDelta.value < 0) {
    out.push(`色数从 ${oldColorCount.value} 精简到 ${newColorCount.value}（${colorDelta.value}），配色更克制，通常更耐看。`)
  } else {
    out.push(`两图都是 ${newColorCount.value} 色，色数没变，进步主要看形状与摆放。`)
  }

  // 4. 明暗
  const po = peakBucket(oldHist.value)
  const pn = peakBucket(newHist.value)
  if (po && pn) {
    if (pn.pct > po.pct + 0.1) {
      out.push(`明暗更集中了（最集中的一档从 ${pct(po.pct)} 升到 ${pct(pn.pct)}），画面更平但更统一。`)
    } else if (pn.pct < po.pct - 0.1) {
      out.push(`明暗拉开了（最集中的一档从 ${pct(po.pct)} 降到 ${pct(pn.pct)}），层次感有提升。`)
    } else {
      out.push(`明暗分布基本没变，最集中的一档都在 ${pct(pn.pct)} 左右。`)
    }
  }

  // 5. 平均明度走向
  const rv = Number(d.ref_value)
  const uv = Number(d.usr_value)
  if (Number.isFinite(rv) && Number.isFinite(uv) && Math.abs(uv - rv) > 8) {
    out.push(
      uv > rv
        ? `新作整体更亮（平均明度 ${rv.toFixed(0)} → ${uv.toFixed(0)}），注意别丢暗部细节。`
        : `新作整体更暗（平均明度 ${rv.toFixed(0)} → ${uv.toFixed(0)}），适当补一点高光。`
    )
  }

  return out
})

/** 后端给的改进提示（compareDraw 的 suggestions） */
const suggestions = computed(() => diff.value?.suggestions || [])

/* ------------------------------------------------------------ 交互 */
function onOld(img) {
  oldImg.value = img
  done.value = false
  oldInfo.value = null
  oldHist.value = null
}
function onNew(img) {
  newImg.value = img
  done.value = false
  newInfo.value = null
  newHist.value = null
}

async function compare() {
  if (!hasBoth.value || busy.value) return
  busy.value = true
  try {
    const oldPng = bareB64(oldImg.value.png)
    const newPng = bareB64(newImg.value.png)
    // compareDraw(用户图, 参照图)：这里把旧作当参照
    const d = await api.ops.compareDraw(newPng, oldPng, 30, 10)
    diff.value = d
    // 色数与明暗：两边各自独立测量
    const [oc, nc, oh, nh] = await Promise.all([
      api.ops.extractColors(oldPng, 16),
      api.ops.extractColors(newPng, 16),
      api.color.imageValueHistogram(oldPng),
      api.color.imageValueHistogram(newPng)
    ])
    oldInfo.value = { colors: oc || [] }
    newInfo.value = { colors: nc || [] }
    oldHist.value = oh
    newHist.value = nh
    done.value = true
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

function reset() {
  oldImg.value = null
  newImg.value = null
  diff.value = null
  oldInfo.value = null
  newInfo.value = null
  oldHist.value = null
  newHist.value = null
  done.value = false
}
</script>

<template>
  <Page title="前后对比" sub="旧作 vs 新作，看看这次进步在哪">
    <!-- 载入区 -->
    <div class="grid-2" style="align-items: start; gap: 14px">
      <div class="card">
        <div class="card-title">📦 旧作</div>
        <ImageDrop label="旧作拖到这里，或点击选择" :height="150" @loaded="onOld" />
        <div v-if="oldImg" class="row-wrap" style="margin-top: 8px">
          <span class="badge">{{ oldImg.width }} × {{ oldImg.height }}</span>
          <span v-if="oldInfo" class="badge">{{ oldColorCount }} 色</span>
        </div>
      </div>
      <div class="card">
        <div class="card-title">✨ 新作</div>
        <ImageDrop label="新作拖到这里，或点击选择" :height="150" @loaded="onNew" />
        <div v-if="newImg" class="row-wrap" style="margin-top: 8px">
          <span class="badge">{{ newImg.width }} × {{ newImg.height }}</span>
          <span v-if="newInfo" class="badge">{{ newColorCount }} 色</span>
        </div>
      </div>
    </div>

    <div class="row-wrap" style="margin-top: 12px">
      <button class="btn btn-primary" :disabled="!hasBoth || busy" @click="compare">
        {{ busy ? '对比中…' : '🔍 开始对比' }}
      </button>
      <button class="btn btn-sm btn-ghost" :disabled="!hasBoth" @click="reset">清空</button>
      <span v-if="!hasBoth" class="muted">两张都载入后才能对比</span>
    </div>

    <!-- 空态 -->
    <div v-if="!hasBoth" class="empty" style="margin-top: 14px">
      <div class="big">📈</div>
      <div>先分别载入旧作和新作，再点「开始对比」</div>
    </div>

    <template v-else>
      <!-- 并排预览 -->
      <div class="card" style="margin-top: 14px">
        <div class="card-title">🖼 并排查看</div>
        <ImagePane
          :before="oldImg.png"
          :after="newImg.png"
          before-label="旧作"
          after-label="新作"
          :before-meta="`${oldImg.width} × ${oldImg.height}`"
          :after-meta="`${newImg.width} × ${newImg.height}`"
          :max-height="300"
        />
      </div>

      <template v-if="done">
        <!-- 核心指标 -->
        <div class="grid-3" style="margin-top: 14px; gap: 12px">
          <div class="card stat">
            <div class="stat-label">相似准确率</div>
            <div class="stat-value mono">{{ pct(diff?.accuracy) }}</div>
            <div class="progress" style="margin-top: 8px">
              <i :style="{ width: Math.round((Number(diff?.accuracy) || 0) * 100) + '%' }"></i>
            </div>
          </div>
          <div class="card stat">
            <div class="stat-label">差异像素</div>
            <div class="stat-value mono">{{ diffPixels }}</div>
            <div class="muted">占 {{ pct(diffRatio) }}（总 {{ diff?.total ?? 0 }}）</div>
          </div>
          <div class="card stat">
            <div class="stat-label">色数变化</div>
            <div class="stat-value mono">
              {{ colorDelta > 0 ? '+' : '' }}{{ colorDelta }}
            </div>
            <div class="muted">{{ oldColorCount }} → {{ newColorCount }} 色</div>
          </div>
        </div>

        <!-- 色数与明暗对比 -->
        <div class="grid-2" style="margin-top: 14px; gap: 12px">
          <div class="card">
            <div class="card-title">🎨 色数对比</div>
            <div class="cmp-row">
              <span class="cmp-label muted">旧作</span>
              <div class="cmp-track">
                <div class="cmp-bar old" :style="{ width: (colorBars.a / colorBars.max) * 100 + '%' }"></div>
              </div>
              <span class="mono cmp-num">{{ colorBars.a }}</span>
            </div>
            <div class="cmp-row">
              <span class="cmp-label muted">新作</span>
              <div class="cmp-track">
                <div class="cmp-bar new" :style="{ width: (colorBars.b / colorBars.max) * 100 + '%' }"></div>
              </div>
              <span class="mono cmp-num">{{ colorBars.b }}</span>
            </div>

            <div class="hsep"></div>
            <div class="muted small">旧作色板</div>
            <div class="pal">
              <Swatch v-for="(c, i) in oldInfo?.colors || []" :key="'o' + i + c" :color="c" :size="20" />
            </div>
            <div class="muted small" style="margin-top: 10px">新作色板</div>
            <div class="pal">
              <Swatch v-for="(c, i) in newInfo?.colors || []" :key="'n' + i + c" :color="c" :size="20" />
            </div>
          </div>

          <div class="card">
            <div class="card-title">🌗 明暗分布变化</div>
            <div class="hist">
              <div v-for="r in valueRows" :key="r.label" class="hist-col" :title="`明度 ${r.label}：旧 ${pct(r.oldPct)} / 新 ${pct(r.newPct)}`">
                <div class="hist-bars">
                  <div class="hist-bar old" :style="{ height: Math.max(1, r.oldPct * 90) + 'px' }"></div>
                  <div class="hist-bar new" :style="{ height: Math.max(1, r.newPct * 90) + 'px' }"></div>
                </div>
                <div class="hist-label muted">{{ r.label }}</div>
              </div>
            </div>
            <div class="legend">
              <span class="lg"><i class="dot old"></i>旧作</span>
              <span class="lg"><i class="dot new"></i>新作</span>
            </div>
          </div>
        </div>

        <!-- 进步总结 -->
        <div class="card" style="margin-top: 14px">
          <div class="card-title">📝 进步总结</div>
          <ul class="summary">
            <li v-for="(s, i) in summary" :key="i">{{ s }}</li>
          </ul>
          <template v-if="suggestions.length">
            <div class="hsep"></div>
            <div class="muted" style="margin-bottom: 6px">还可以继续改进：</div>
            <ul class="summary">
              <li v-for="(s, i) in suggestions" :key="'s' + i">{{ s }}</li>
            </ul>
          </template>
        </div>
      </template>
    </template>
  </Page>
</template>

<style scoped>
.stat {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.stat-label {
  font-size: 0.92em;
  color: var(--text-dim);
}
.stat-value {
  font-size: 1.7em;
  font-weight: 600;
  color: var(--text);
  line-height: 1.25;
}
.cmp-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 7px 0;
}
.cmp-label {
  width: 3em;
  flex: none;
  font-size: 0.9em;
}
.cmp-track {
  flex: 1;
  height: 12px;
  background: var(--card-2);
  border-radius: 6px;
  overflow: hidden;
}
.cmp-bar {
  height: 100%;
  border-radius: 6px;
  transition: width 0.25s;
}
.cmp-bar.old {
  background: var(--text-dim);
}
.cmp-bar.new {
  background: var(--accent);
}
.cmp-num {
  width: 2.2em;
  text-align: right;
  font-size: 0.9em;
}
.small {
  font-size: 0.84em;
}
.pal {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
  margin-top: 5px;
}
.hist {
  display: flex;
  align-items: flex-end;
  gap: 3px;
  padding-top: 6px;
}
.hist-col {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  min-width: 0;
}
.hist-bars {
  height: 92px;
  width: 100%;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  gap: 2px;
}
.hist-bar {
  width: 50%;
  max-width: 9px;
  border-radius: 2px 2px 0 0;
}
.hist-bar.old {
  background: var(--text-dim);
  opacity: 0.6;
}
.hist-bar.new {
  background: var(--accent);
}
.hist-label {
  font-size: 0.72em;
  white-space: nowrap;
}
.legend {
  display: flex;
  gap: 14px;
  margin-top: 10px;
  font-size: 0.86em;
  color: var(--text-2);
}
.lg {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}
.dot {
  display: inline-block;
  width: 9px;
  height: 9px;
  border-radius: 2px;
}
.dot.old {
  background: var(--text-dim);
  opacity: 0.6;
}
.dot.new {
  background: var(--accent);
}
.summary {
  margin: 4px 0 0;
  padding-left: 1.2em;
  display: flex;
  flex-direction: column;
  gap: 7px;
}
.summary li {
  line-height: 1.6;
  color: var(--text-2);
}
</style>
