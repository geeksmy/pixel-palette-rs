<script setup>
/**
 * 🎬 动画工作台 —— 逐帧编辑、循环预览、导入/导出 GIF。
 * 画布逻辑尺寸固定 32×32（可改），显示时按整数倍放大。
 */
import { ref, computed, onBeforeUnmount } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { pickFile, pickSave, dataUrl, bareB64, uid } from '../lib/util'

const W = ref(32)
const H = ref(32)
const ZOOM = 12

/** 每帧：{ id, png, delay } —— png 为裸 base64 */
const frames = ref([])
const current = ref(0)
const color = ref('#FF8C00')
const tool = ref('pen')
const brush = ref(1)
const playing = ref(false)
const loopCount = ref(-1)

let playTimer = 0
let drawing = false
let lastCell = null

const canvasEl = ref(null)
const previewEl = ref(null)

/** 造一张全透明的空白帧 */
function blankPng() {
  const c = document.createElement('canvas')
  c.width = W.value
  c.height = H.value
  return bareB64(c.toDataURL('image/png'))
}

function addFrame(copyCurrent = false) {
  if (frames.value.length >= 60) {
    toast('最多 60 帧')
    return
  }
  const png = copyCurrent && frames.value[current.value]
    ? frames.value[current.value].png
    : blankPng()
  frames.value.push({ id: uid(), png, delay: 100 })
  current.value = frames.value.length - 1
  redraw()
}

function removeFrame(i) {
  if (frames.value.length <= 1) {
    toast('至少保留一帧')
    return
  }
  frames.value.splice(i, 1)
  if (current.value >= frames.value.length) current.value = frames.value.length - 1
  redraw()
}

function clearFrame() {
  if (!frames.value[current.value]) return
  frames.value[current.value].png = blankPng()
  redraw()
}

/** 把当前帧画到编辑画布 */
function redraw() {
  const c = canvasEl.value
  if (!c) return
  c.width = W.value
  c.height = H.value
  const ctx = c.getContext('2d')
  ctx.clearRect(0, 0, W.value, H.value)
  const f = frames.value[current.value]
  if (!f) return
  const img = new Image()
  img.onload = () => {
    ctx.imageSmoothingEnabled = false
    ctx.clearRect(0, 0, W.value, H.value)
    ctx.drawImage(img, 0, 0)
  }
  img.src = 'data:image/png;base64,' + f.png
}

function cellFromEvent(e) {
  const c = canvasEl.value
  const r = c.getBoundingClientRect()
  const x = Math.floor(((e.clientX - r.left) / r.width) * W.value)
  const y = Math.floor(((e.clientY - r.top) / r.height) * H.value)
  return { x, y }
}

function paintAt(x, y) {
  const f = frames.value[current.value]
  if (!f) return
  const c = canvasEl.value
  const ctx = c.getContext('2d')
  const half = Math.floor(brush.value / 2)
  if (tool.value === 'erase') {
    ctx.clearRect(x - half, y - half, brush.value, brush.value)
  } else {
    let col = color.value
    if (tool.value === 'pick') {
      const d = ctx.getImageData(x, y, 1, 1).data
      col = '#' + [d[0], d[1], d[2]].map((n) => n.toString(16).padStart(2, '0')).join('').toUpperCase()
      color.value = col
      tool.value = 'pen'
      toast('已取色 ' + col)
      return
    }
    ctx.fillStyle = col
    ctx.fillRect(x - half, y - half, brush.value, brush.value)
  }
  f.png = bareB64(c.toDataURL('image/png'))
}

function onDown(e) {
  e.preventDefault()
  drawing = true
  const { x, y } = cellFromEvent(e)
  lastCell = { x, y }
  paintAt(x, y)
}
function onMove(e) {
  if (!drawing) return
  const { x, y } = cellFromEvent(e)
  if (lastCell && lastCell.x === x && lastCell.y === y) return
  // 用直线插值补上快速拖动漏掉的格子
  if (lastCell) {
    const steps = Math.max(Math.abs(x - lastCell.x), Math.abs(y - lastCell.y))
    for (let i = 1; i <= steps; i++) {
      paintAt(
        Math.round(lastCell.x + ((x - lastCell.x) * i) / steps),
        Math.round(lastCell.y + ((y - lastCell.y) * i) / steps)
      )
    }
  }
  lastCell = { x, y }
}
function onUp() {
  drawing = false
  lastCell = null
}

/* ---------------- 播放 ---------------- */
function tick() {
  if (!playing.value || frames.value.length === 0) return
  const f = frames.value[current.value]
  current.value = (current.value + 1) % frames.value.length
  playTimer = window.setTimeout(tick, Math.max(20, f?.delay || 100))
}

function togglePlay() {
  playing.value = !playing.value
  if (playing.value) tick()
  else clearTimeout(playTimer)
}

/* ---------------- 导入导出 ---------------- */
async function importGif() {
  const p = await pickFile(['gif'], '选择 GIF')
  if (!p) return
  try {
    const g = await api.image.gifLoad(p)
    W.value = g.width
    H.value = g.height
    frames.value = g.frames.map((f) => ({ id: uid(), png: f.png, delay: f.delay_ms || 100 }))
    loopCount.value = g.loop_count ?? -1
    current.value = 0
    redraw()
    toast(`已载入 ${frames.value.length} 帧`)
  } catch (e) {
    toast('载入失败：' + e, 3000)
  }
}

async function importImage() {
  const p = await pickFile(['png', 'jpg', 'jpeg', 'bmp', 'webp'], '选择图片')
  if (!p) return
  try {
    const img = await api.image.loadImage(p)
    if (!frames.value.length) addFrame()
    frames.value[current.value].png = img.png
    W.value = img.width
    H.value = img.height
    redraw()
  } catch (e) {
    toast('载入失败：' + e, 3000)
  }
}

async function exportGif() {
  if (!frames.value.length) return
  const p = await pickSave('anim.gif', 'gif', 'GIF 动画')
  if (!p) return
  try {
    await api.image.gifSave(
      frames.value.map((f) => f.png),
      frames.value.map((f) => f.delay),
      p,
      loopCount.value
    )
    toast('已导出 ' + p, 2600)
  } catch (e) {
    toast('导出失败：' + e, 3000)
  }
}

async function exportSheet() {
  const p = await pickSave('sheet.png', 'png', '精灵图集')
  if (!p) return
  try {
    const merged = await api.image.concatHorizontal(frames.value.map((f) => f.png), 0)
    await api.image.exportImage(merged.png, p)
    toast('已导出 ' + p, 2600)
  } catch (e) {
    toast('导出失败：' + e, 3000)
  }
}

const totalMs = computed(() => frames.value.reduce((s, f) => s + (f.delay || 100), 0))

addFrame()
onBeforeUnmount(() => clearTimeout(playTimer))
</script>

<template>
  <Page title="动画工作台" sub="逐帧编辑像素动画，实时循环预览，导出 GIF 或精灵图集">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">画布</div>
        <div class="canvas-wrap">
          <canvas
            ref="canvasEl"
            class="pixelated canvas"
            :style="{ width: W * ZOOM + 'px', height: H * ZOOM + 'px' }"
            @mousedown="onDown"
            @mousemove="onMove"
            @mouseup="onUp"
            @mouseleave="onUp"
          ></canvas>
        </div>
        <div class="row-wrap" style="margin-top: 10px">
          <select v-model="tool" class="input input-sm">
            <option value="pen">画笔</option>
            <option value="erase">橡皮</option>
            <option value="pick">取色</option>
          </select>
          <input v-model="color" type="color" class="color-input" />
          <span class="muted">笔刷</span>
          <input v-model.number="brush" class="slider" style="width: 100px" type="range" min="1" max="4" />
          <span class="mono">{{ brush }}</span>
          <button class="btn btn-sm" @click="clearFrame">清空帧</button>
        </div>
      </div>

      <div class="card">
        <div class="card-title">预览</div>
        <div class="preview-wrap">
          <img
            v-if="frames[current]"
            :src="dataUrl(frames[current].png)"
            class="pixelated preview"
            :style="{ width: W * 6 + 'px', height: H * 6 + 'px' }"
          />
        </div>
        <div class="row" style="margin-top: 10px">
          <button class="btn btn-primary" @click="togglePlay">{{ playing ? '⏸ 暂停' : '▶ 播放' }}</button>
          <span class="muted">
            共 {{ frames.length }} 帧 · {{ totalMs }}ms
            {{ loopCount === -1 ? '· 无限循环' : '· 播放 ' + loopCount + ' 次' }}
          </span>
        </div>
        <div class="row-wrap" style="margin-top: 10px">
          <button class="btn btn-sm" @click="importGif">载入 GIF</button>
          <button class="btn btn-sm" @click="importImage">导入图片</button>
          <button class="btn btn-sm btn-primary" @click="exportGif">导出 GIF</button>
          <button class="btn btn-sm" @click="exportSheet">导出图集</button>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="row">
        <div class="card-title" style="margin: 0">帧列表</div>
        <span class="spacer"></span>
        <button class="btn btn-sm" @click="addFrame(false)">＋ 新建帧</button>
        <button class="btn btn-sm" @click="addFrame(true)">复制当前帧</button>
      </div>
      <div class="frames">
        <div
          v-for="(f, i) in frames"
          :key="f.id"
          class="frame"
          :class="{ active: i === current }"
          @click="current = i; redraw()"
        >
          <img :src="dataUrl(f.png)" class="pixelated" />
          <div class="frame-no">{{ i + 1 }}</div>
          <button class="frame-del" @click.stop="removeFrame(i)">×</button>
          <input
            v-model.number="f.delay"
            class="input input-sm delay"
            type="number"
            min="20"
            max="2000"
            step="10"
            @click.stop
          />
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.canvas-wrap,
.preview-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 8px;
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: 8px;
  overflow: auto;
}
.canvas {
  cursor: crosshair;
  background-image: linear-gradient(45deg, #ccc 25%, transparent 25%),
    linear-gradient(-45deg, #ccc 25%, transparent 25%),
    linear-gradient(45deg, transparent 75%, #ccc 75%),
    linear-gradient(-45deg, transparent 75%, #ccc 75%);
  background-size: 16px 16px;
  background-position: 0 0, 0 8px, 8px -8px, -8px 0;
  touch-action: none;
}
.color-input {
  width: 34px;
  height: 26px;
  padding: 0;
  border: 1px solid var(--input-border);
  border-radius: 6px;
  background: var(--input-bg);
}
.frames {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 10px;
}
.frame {
  position: relative;
  padding: 6px;
  border: 2px solid var(--border);
  border-radius: 8px;
  background: var(--card-2);
  cursor: pointer;
  width: 92px;
}
.frame.active {
  border-color: var(--accent);
}
.frame img {
  width: 100%;
  height: 60px;
  object-fit: contain;
}
.frame-no {
  position: absolute;
  left: 4px;
  top: 4px;
  font-size: 10px;
  color: var(--text-dim);
}
.frame-del {
  position: absolute;
  right: 2px;
  top: 2px;
  border: none;
  background: transparent;
  color: var(--text-dim);
  cursor: pointer;
  font-size: 14px;
  line-height: 1;
}
.frame-del:hover {
  color: #e05252;
}
.delay {
  margin-top: 4px;
  width: 100%;
  text-align: center;
}
</style>
