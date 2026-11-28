<script setup>
/**
 * 🔲 像素查看器 —— 放大查看、网格线、悬停取色。
 */
import { ref, computed, watch, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import { dataUrl, bareB64 } from '../lib/util'
import { toast } from '../lib/state'

const img = ref(null)
const zoom = ref(8)
const showGrid = ref(true)
const cellSize = ref(16) // 网格线间距（显示像素）
const hover = ref(null) // { x, y, hex }
const canvasEl = ref(null)

const displayW = computed(() => (img.value ? img.value.width * zoom.value : 0))
const displayH = computed(() => (img.value ? img.value.height * zoom.value : 0))

/** 把图片放大画到 canvas，并叠加网格线 */
async function redraw() {
  await nextTick()
  const c = canvasEl.value
  if (!c || !img.value) return
  const w = displayW.value
  const h = displayH.value
  c.width = w
  c.height = h
  const ctx = c.getContext('2d')
  ctx.imageSmoothingEnabled = false
  ctx.clearRect(0, 0, w, h)

  const src = 'data:image/png;base64,' + bareB64(img.value.png)
  const im = await new Promise((res) => {
    const i = new Image()
    i.onload = () => res(i)
    i.onerror = () => res(null)
    i.src = src
  })
  if (im) ctx.drawImage(im, 0, 0, w, h)

  if (showGrid.value && zoom.value >= 4) {
    ctx.save()
    ctx.strokeStyle = 'rgba(255,255,255,0.28)'
    ctx.lineWidth = 1
    const step = cellSize.value
    for (let x = step; x < w; x += step) {
      ctx.beginPath()
      ctx.moveTo(x + 0.5, 0)
      ctx.lineTo(x + 0.5, h)
      ctx.stroke()
    }
    for (let y = step; y < h; y += step) {
      ctx.beginPath()
      ctx.moveTo(0, y + 0.5)
      ctx.lineTo(w, y + 0.5)
      ctx.stroke()
    }
    // 每个逻辑像素的细线
    if (zoom.value >= 8) {
      ctx.strokeStyle = 'rgba(0,0,0,0.18)'
      for (let x = zoom.value; x < w; x += zoom.value) {
        ctx.beginPath()
        ctx.moveTo(x + 0.5, 0)
        ctx.lineTo(x + 0.5, h)
        ctx.stroke()
      }
      for (let y = zoom.value; y < h; y += zoom.value) {
        ctx.beginPath()
        ctx.moveTo(0, y + 0.5)
        ctx.lineTo(w, y + 0.5)
        ctx.stroke()
      }
    }
    ctx.restore()
  }
}

watch([zoom, showGrid, cellSize], redraw)

function setImage(i) {
  img.value = i
  hover.value = null
  redraw()
}

function onMove(e) {
  if (!img.value) return
  const c = canvasEl.value
  const r = c.getBoundingClientRect()
  const sx = ((e.clientX - r.left) / r.width) * c.width
  const sy = ((e.clientY - r.top) / r.height) * c.height
  const px = Math.floor(sx / zoom.value)
  const py = Math.floor(sy / zoom.value)
  if (px < 0 || py < 0 || px >= img.value.width || py >= img.value.height) {
    hover.value = null
    return
  }
  // 从原图读该像素的颜色
  const ctx = c.getContext('2d', { willReadFrequently: true })
  const d = ctx.getImageData(px * zoom.value + 1, py * zoom.value + 1, 1, 1).data
  const hex = '#' + [d[0], d[1], d[2]].map((n) => n.toString(16).padStart(2, '0')).join('').toUpperCase()
  hover.value = { x: px, y: py, hex, alpha: d[3] }
}

async function copyHex() {
  if (!hover.value) return
  try {
    await navigator.clipboard.writeText(hover.value.hex)
    toast('已复制 ' + hover.value.hex)
  } catch {
    toast('复制失败')
  }
}
</script>

<template>
  <Page title="像素查看器" sub="放大查看像素、标出网格、悬停读取每个像素的颜色">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">图片</div>
        <ImageDrop v-if="!img" label="拖入或点击选择图片" @loaded="setImage" />
        <template v-else>
          <div class="row">
            <span class="muted">{{ img.width }}×{{ img.height }} · {{ img.colors }} 色</span>
            <span v-if="img.hasAlpha" class="badge">含透明</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="img = null">换图</button>
          </div>
          <div class="hsep"></div>
          <label class="field">
            <span>缩放</span>
            <input v-model.number="zoom" class="slider grow" type="range" min="1" max="16" />
            <b class="mono">{{ zoom }}×</b>
          </label>
          <label class="field">
            <span>网格</span>
            <select v-model.number="cellSize" class="input input-sm" :disabled="!showGrid">
              <option :value="8">8 px</option>
              <option :value="16">16 px</option>
              <option :value="32">32 px</option>
              <option :value="64">64 px</option>
            </select>
          </label>
          <label class="check">
            <input v-model="showGrid" type="checkbox" />
            <span>显示网格线</span>
          </label>

          <div class="hsep"></div>
          <div class="kv"><span>显示尺寸</span><b>{{ displayW }} × {{ displayH }}</b></div>
          <div class="kv">
            <span>悬停像素</span>
            <b v-if="hover">{{ hover.x }}, {{ hover.y }} · {{ hover.hex }}</b>
            <b v-else class="muted">—</b>
          </div>
          <button class="btn btn-sm btn-block" style="margin-top: 8px" :disabled="!hover" @click="copyHex">
            复制该像素颜色
          </button>
        </template>
      </div>

      <div class="card">
        <div class="card-title">预览</div>
        <div v-if="!img" class="empty">载入图片后在这里放大查看</div>
        <div v-else class="view-wrap">
          <canvas
            ref="canvasEl"
            class="canvas"
            :style="{ width: displayW + 'px', height: displayH + 'px' }"
            @mousemove="onMove"
            @mouseleave="hover = null"
            @click="copyHex"
          ></canvas>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
}
.field > span:first-child {
  width: 44px;
  flex: none;
  color: var(--text-2);
  font-size: 0.9em;
}
.view-wrap {
  overflow: auto;
  max-height: 62vh;
  background-color: var(--preview-bg);
  background-image: linear-gradient(45deg, rgba(0, 0, 0, 0.06) 25%, transparent 25%),
    linear-gradient(-45deg, rgba(0, 0, 0, 0.06) 25%, transparent 25%),
    linear-gradient(45deg, transparent 75%, rgba(0, 0, 0, 0.06) 75%),
    linear-gradient(-45deg, transparent 75%, rgba(0, 0, 0, 0.06) 75%);
  background-size: 12px 12px;
  background-position: 0 0, 0 6px, 6px -6px, -6px 0;
  border: 1px solid var(--preview-border);
  border-radius: 8px;
  padding: 8px;
}
.canvas {
  display: block;
  image-rendering: pixelated;
  cursor: crosshair;
}
</style>
