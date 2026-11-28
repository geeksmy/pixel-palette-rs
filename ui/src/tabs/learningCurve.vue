<script setup>
/**
 * 学习曲线 —— 对齐 Qt 版 GrowthTab 的练习趋势。
 *
 * 数据来自 api.store.learningCurve(days)：按天聚合的准确率曲线；
 * 折线用 SVG 画（坐标轴 + 网格 + 圆点 + hover 提示），下方表格列出最近 10 条记录。
 */
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dt, pct } from '../lib/util'

const days = ref(30) // 7 / 30 / 90
const curve = ref(null)
const records = ref([])
const busy = ref(false)

/* ------------------------------------------------------------ 图表几何 */
const H = 240 // 图表总高（含坐标轴）
const PL = 46 // 左边距（放百分比刻度）
const PR = 16
const PT = 16
const PB = 30

const wrap = ref(null)
const boxW = ref(760) // 容器实际宽度，用 ResizeObserver 同步，避免 viewBox 拉伸
let ro = null

const innerW = computed(() => Math.max(40, boxW.value - PL - PR))
const innerH = H - PT - PB

// 后端按记录时间倒序聚合，画图要按日期正序（旧 → 新）
const list = computed(() =>
  [...(curve.value?.points || [])].sort((a, b) => String(a.date).localeCompare(String(b.date)))
)

/** 数据点坐标（准确率 0..1 → 从底部往上） */
const pts = computed(() => {
  const n = list.value.length
  if (!n) return []
  return list.value.map((p, i) => {
    const a = Math.max(0, Math.min(1, Number(p.accuracy) || 0))
    return {
      ...p,
      x: PL + (n === 1 ? innerW.value / 2 : (i / (n - 1)) * innerW.value),
      y: PT + (1 - a) * innerH
    }
  })
})

const line = computed(() => pts.value.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' '))

/** 折线下方填充区域 */
const areaPath = computed(() => {
  if (!pts.value.length) return ''
  const first = pts.value[0]
  const last = pts.value[pts.value.length - 1]
  const bottom = PT + innerH
  return `M ${first.x} ${bottom} L ${line.value.replace(/ /g, ' L ')} L ${last.x} ${bottom} Z`
})

/** y 轴网格：0 / 25 / 50 / 75 / 100% */
const gridLines = computed(() =>
  [0, 0.25, 0.5, 0.75, 1].map((v) => ({ v, y: PT + (1 - v) * innerH }))
)

const hover = ref(-1)
const hoverPt = computed(() => (hover.value >= 0 ? pts.value[hover.value] : null))

/** 提示框位置：贴边时往回收，避免超出画布 */
const tipX = computed(() => {
  const p = hoverPt.value
  if (!p) return 0
  const w = 138
  return Math.min(Math.max(p.x - w / 2, 4), boxW.value - w - 4)
})

/* ------------------------------------------------------------ 数据 */
/** 满刻度里最靠右的「最高准确率」：优先用后端返回的 best */
const best = computed(() => {
  if (typeof curve.value?.best === 'number') return curve.value.best
  return list.value.reduce((m, p) => Math.max(m, Number(p.accuracy) || 0), 0)
})

const empty = computed(() => !busy.value && !list.value.length)

async function load() {
  busy.value = true
  try {
    const [c, r] = await Promise.all([api.store.learningCurve(days.value), api.store.records()])
    curve.value = c
    records.value = r || []
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

watch(days, load)

onMounted(() => {
  load()
  if (typeof ResizeObserver !== 'undefined') {
    ro = new ResizeObserver((es) => {
      const w = es[0]?.contentRect?.width || 0
      if (w > 0) boxW.value = w
    })
    if (wrap.value) ro.observe(wrap.value)
  }
})
onUnmounted(() => ro?.disconnect())
</script>

<template>
  <Page title="学习曲线" sub="按天看准确率走势，练习记录越密曲线越有意义">
    <div class="card">
      <div class="row-wrap">
        <span class="muted">时间范围</span>
        <div class="segmented">
          <button v-for="d in [7, 30, 90]" :key="d" :class="{ active: d === days }" @click="days = d">
            {{ d }} 天
          </button>
        </div>
        <span class="spacer"></span>
        <span v-if="busy" class="muted">读取中…</span>
      </div>
    </div>

    <!-- 三个统计卡 -->
    <div class="grid-3" style="margin-top: 14px">
      <div class="card stat">
        <div class="stat-label">总练习次数</div>
        <div class="stat-value mono">{{ curve?.total ?? 0 }}</div>
        <div class="muted">次</div>
      </div>
      <div class="card stat">
        <div class="stat-label">平均准确率</div>
        <div class="stat-value mono">{{ pct(curve?.average ?? 0) }}</div>
        <div class="progress" style="margin-top: 8px">
          <i :style="{ width: Math.round((curve?.average || 0) * 100) + '%' }"></i>
        </div>
      </div>
      <div class="card stat">
        <div class="stat-label">最高准确率</div>
        <div class="stat-value mono">{{ pct(best) }}</div>
        <div class="muted">单次最好成绩</div>
      </div>
    </div>

    <!-- 折线图 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">📈 准确率趋势</div>
      <div ref="wrap" class="chart-wrap">
        <div v-if="empty" class="empty">
          <div class="big">📈</div>
          <div>还没有练习记录，去学习中心练一张吧</div>
        </div>
        <svg
          v-else
          :width="boxW"
          :height="H"
          :viewBox="`0 0 ${boxW} ${H}`"
          class="chart"
          @mouseleave="hover = -1"
        >
          <!-- 网格线与 y 轴刻度 -->
          <g v-for="g in gridLines" :key="g.v">
            <line :x1="PL" :x2="boxW - PR" :y1="g.y" :y2="g.y" class="grid" />
            <text :x="PL - 8" :y="g.y + 4" class="axis-text" text-anchor="end">
              {{ Math.round(g.v * 100) }}%
            </text>
          </g>
          <!-- 坐标轴 -->
          <line :x1="PL" :x2="PL" :y1="PT" :y2="PT + innerH" class="axis" />
          <line :x1="PL" :x2="boxW - PR" :y1="PT + innerH" :y2="PT + innerH" class="axis" />

          <!-- 面积 + 折线 -->
          <path v-if="pts.length > 1" :d="areaPath" class="area" />
          <polyline v-if="pts.length > 1" :points="line" class="series" />
          <polyline v-else-if="pts.length === 1" :points="line" class="series" />

          <!-- 数据点（半径大一点方便 hover） -->
          <g v-for="(p, i) in pts" :key="p.date">
            <circle :cx="p.x" :cy="p.y" :r="hover === i ? 5 : 3.5" class="dot" />
            <circle :cx="p.x" :cy="p.y" r="12" class="hit" @mouseenter="hover = i" />
          </g>

          <!-- x 轴日期：点少时全标，点多时抽稀 -->
          <text
            v-for="(p, i) in pts"
            v-show="pts.length <= 8 || i % Math.ceil(pts.length / 7) === 0 || i === pts.length - 1"
            :key="'x' + p.date"
            :x="p.x"
            :y="H - 10"
            class="axis-text"
            text-anchor="middle"
          >
            {{ String(p.date).slice(5) }}
          </text>

          <!-- hover 提示框 -->
          <g v-if="hoverPt" :transform="`translate(${tipX}, ${Math.max(4, hoverPt.y - 58)})`">
            <rect width="138" height="52" rx="6" class="tip-bg" />
            <text x="10" y="19" class="tip-title">{{ hoverPt.date }}</text>
            <text x="10" y="36" class="tip-line">准确率 {{ pct(hoverPt.accuracy) }}</text>
            <text x="10" y="49" class="tip-line">练习 {{ hoverPt.count }} 次</text>
          </g>
        </svg>
      </div>
    </div>

    <!-- 最近 10 条记录 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">🗒 最近记录</div>
      <div v-if="!records.length" class="empty">
        <div class="big">🗒</div>
        <div>还没有练习记录，去学习中心练一张吧</div>
      </div>
      <table v-else class="table">
        <thead>
          <tr>
            <th>时间</th>
            <th>准确率</th>
            <th>技能</th>
            <th>画布</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(r, i) in records.slice(0, 10)" :key="r.id || i">
            <td class="mono">{{ dt(r.time) }}</td>
            <td>
              <span class="mono">{{ pct(r.accuracy) }}</span>
            </td>
            <td>
              <span class="badge">{{ r.skill_id || '综合' }}</span>
            </td>
            <td class="mono">{{ r.canvas_w }} × {{ r.canvas_h }}</td>
          </tr>
        </tbody>
      </table>
    </div>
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
  font-size: 1.75em;
  font-weight: 600;
  color: var(--text);
  line-height: 1.25;
}
.chart-wrap {
  position: relative;
  width: 100%;
  min-height: 240px;
}
.chart {
  display: block;
  width: 100%;
  overflow: visible;
}
.grid {
  stroke: var(--border-soft);
  stroke-width: 1;
  stroke-dasharray: 3 4;
}
.axis {
  stroke: var(--border);
  stroke-width: 1;
}
.axis-text {
  fill: var(--text-dim);
  font-size: 10.5px;
}
.area {
  fill: var(--accent);
  opacity: 0.1;
}
.series {
  fill: none;
  stroke: var(--accent);
  stroke-width: 2;
  stroke-linejoin: round;
  stroke-linecap: round;
}
.dot {
  fill: var(--card);
  stroke: var(--accent);
  stroke-width: 2;
}
.hit {
  fill: transparent;
  cursor: pointer;
}
.tip-bg {
  fill: var(--card);
  stroke: var(--border);
  stroke-width: 1;
}
.tip-title {
  fill: var(--text);
  font-size: 11px;
  font-weight: 600;
}
.tip-line {
  fill: var(--text-2);
  font-size: 10.5px;
}
</style>
