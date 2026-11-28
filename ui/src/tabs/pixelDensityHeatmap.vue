<script setup>
/**
 * 密度热力图 —— 对齐 Qt 版 PixelDensityHeatmapTab。
 * 后端把图切成 gridW×gridH 的格子，统计每格「不透明像素占比」，
 * 返回叠加图 + cells 数组；前端再用 CSS grid 画一张同数据的彩色方格图，
 * 鼠标悬停显示该格密度，右侧给出最密集的格子坐标。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64, pickSave } from '../lib/util'

const im = useImage()
const gridW = ref(12)
const gridH = ref(12)
const busy = ref(false)
const report = ref(null)
const hover = ref(null)

/* 五段冷→热插值：深蓝 → 青 → 绿 → 琥珀 → 红 */
const STOPS = [
  [26, 35, 126],
  [0, 172, 193],
  [139, 195, 74],
  [255, 193, 7],
  [244, 67, 54]
]

/** 0..1 → rgb(...)；用来给方格图上色，与后端热力图配色一致 */
function heatColor(v) {
  const t = Math.max(0, Math.min(1, Number(v) || 0))
  const seg = Math.min(STOPS.length - 2, Math.floor(t * (STOPS.length - 1)))
  const local = t * (STOPS.length - 1) - seg
  const a = STOPS[seg]
  const b = STOPS[seg + 1]
  const mix = (i) => Math.round(a[i] + (b[i] - a[i]) * local)
  return `rgb(${mix(0)}, ${mix(1)}, ${mix(2)})`
}

/** cells 是行优先的一维数组，展开成带坐标与颜色的格子 */
const cells = computed(() => {
  const r = report.value
  if (!r) return []
  return r.cells.map((v, i) => ({
    key: i,
    gx: i % r.grid_w,
    gy: Math.floor(i / r.grid_w),
    v,
    color: heatColor(r.max ? v / r.max : 0)
  }))
})

/** 最密集的格子 */
const densest = computed(() => {
  const r = report.value
  if (!r || !r.cells.length) return null
  let best = 0
  for (let i = 1; i < r.cells.length; i++) if (r.cells[i] > r.cells[best]) best = i
  return {
    gx: best % r.grid_w,
    gy: Math.floor(best / r.grid_w),
    v: r.cells[best]
  }
})

async function run() {
  if (!im.image.value?.png) {
    toast('请先选择一张图片')
    return
  }
  busy.value = true
  try {
    report.value = await api.ops.heatmap(bareB64(im.image.value.png), gridW.value, gridH.value)
    hover.value = null
  } catch (e) {
    toast('生成热力图失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

async function exportPng() {
  if (!report.value?.image) {
    toast('还没有热力图可导出')
    return
  }
  const path = await pickSave('heatmap.png')
  if (!path) return
  try {
    await api.image.exportImage(bareB64(report.value.image), path)
    toast('已保存到 ' + path, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3500)
  }
}

function onLoaded(img) {
  report.value = null
  hover.value = null
  im.set(img)
}

/** 重新选图，顺手清掉旧热力图 */
function reset() {
  report.value = null
  hover.value = null
  im.clear()
}
</script>

<template>
  <Page title="密度热力图" sub="把画面切成网格，看哪些区域信息最密、哪些地方太空">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 源图</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :before-meta="`${im.image.value.width}×${im.image.value.height}`"
            :max-height="260"
          />
          <div class="row" style="margin-top: 10px">
            <button class="btn btn-ghost btn-sm" @click="reset()">重新选择</button>
            <div class="spacer"></div>
            <span class="badge">{{ im.image.value.colors }} 色</span>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">📐 网格</div>
        <div class="row">
          <span class="muted" style="width: 46px">列</span>
          <input v-model.number="gridW" class="slider grow" type="range" min="4" max="32" step="1" />
          <span class="value-chip mono">{{ gridW }}</span>
        </div>
        <div class="row" style="margin-top: 10px">
          <span class="muted" style="width: 46px">行</span>
          <input v-model.number="gridH" class="slider grow" type="range" min="4" max="32" step="1" />
          <span class="value-chip mono">{{ gridH }}</span>
        </div>
        <div class="row" style="margin-top: 14px">
          <button class="btn btn-primary" :disabled="!im.hasImage.value || busy" @click="run">
            {{ busy ? '计算中…' : '生成热力图' }}
          </button>
          <button class="btn" :disabled="!report" @click="exportPng">导出热力图</button>
        </div>
        <div v-if="densest" class="kv" style="margin-top: 12px">
          <span>最密集格子</span>
          <span class="mono">({{ densest.gx }}, {{ densest.gy }})</span>
        </div>
        <div v-if="densest" class="kv">
          <span>密度值</span>
          <span class="mono">{{ (densest.v * 100).toFixed(1) }}%</span>
        </div>
        <div v-if="hover" class="kv">
          <span>悬停格子</span>
          <span class="mono">({{ hover.gx }}, {{ hover.gy }}) · {{ (hover.v * 100).toFixed(1) }}%</span>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        🎨 格子密度图
        <span class="muted" style="margin-left: auto">冷蓝 = 空，热红 = 密</span>
      </div>
      <template v-if="report">
        <div
          class="heat-grid"
          :style="{ gridTemplateColumns: `repeat(${report.grid_w}, 1fr)` }"
        >
          <div
            v-for="c in cells"
            :key="c.key"
            class="heat-cell"
            :style="{ background: c.color }"
            :title="`(${c.gx}, ${c.gy}) 密度 ${(c.v * 100).toFixed(1)}%`"
            @mouseenter="hover = c"
            @mouseleave="hover = null"
          ></div>
        </div>
      </template>
      <div v-else class="empty">
        <div class="big">🔥</div>
        <div>选一张图，再调好行列数，点「生成热力图」。</div>
      </div>
    </div>

    <div v-if="report" class="card" style="margin-top: 14px">
      <div class="card-title">🖼 原图 / 热力图</div>
      <ImagePane
        :before="im.image.value.png"
        :after="report.image"
        before-label="原图"
        after-label="热力图"
        :before-meta="`${im.image.value.width}×${im.image.value.height}`"
        :after-meta="`${report.grid_w}×${report.grid_h} 格`"
      />
    </div>
  </Page>
</template>

<style scoped>
.heat-grid {
  display: grid;
  gap: 2px;
  max-width: 620px;
  margin: 0 auto;
}
.heat-cell {
  aspect-ratio: 1;
  border-radius: 2px;
  cursor: crosshair;
  transition: transform 0.08s, outline-color 0.08s;
  outline: 1px solid transparent;
}
.heat-cell:hover {
  transform: scale(1.12);
  outline-color: var(--text);
  z-index: 1;
}
</style>
