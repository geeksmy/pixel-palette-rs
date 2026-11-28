<script setup>
/**
 * 调色板挑战 —— 限定只能用一套目标色板的颜色，照着参考图重绘。
 *
 * 流程：选一套色板（或从配色灵感页发来）→ 画布上只用这些颜色涂抹 →
 * 提交时把画布逐像素吸附到最近的色板色（JS 最近邻，避免手抖画出色板外的颜色），
 * 再调 compare_draw 与「参考图吸附到同一色板后的样子」对比评分。
 */
import { ref, computed, onMounted, watch } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { bareB64, dataUrl, stars as starStr } from '../lib/util'

const SIZE = 64 // 画布逻辑尺寸（像素点）
const VIEW = 384 // 显示尺寸

/* ------------------------------------------------------------ 目标色板 */
const palettes = ref([])
const palette = ref([])
const target = ref(null) // 目标色板的元信息
const shuffled = ref([])
const cur = ref('') // 当前画笔色
const loadingPalette = ref(true)

async function pickPalette() {
  loadingPalette.value = true
  try {
    const raw = sessionStorage.getItem('pp.challenge.palette')
    if (raw) {
      // 只消费一次：用掉就清掉，否则「换一套」会一直拿到同一组
      sessionStorage.removeItem('pp.challenge.palette')
      const colors = JSON.parse(raw)
      if (Array.isArray(colors) && colors.length) {
        palette.value = colors
        target.value = { name: '来自配色灵感', name_en: '', colors }
        finishPalette()
        return
      }
    }
    if (!palettes.value.length) palettes.value = await api.palette.paletteAll()
    const p = palettes.value[Math.floor(Math.random() * palettes.value.length)]
    if (p) {
      palette.value = p.colors
      target.value = p
      finishPalette()
    }
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    loadingPalette.value = false
  }
}

/** 打乱展示顺序：避免按色板原有明暗顺序顺推 */
function finishPalette() {
  shuffled.value = [...palette.value].sort(() => Math.random() - 0.5)
  cur.value = shuffled.value[0] || ''
  clearCanvas()
}

function reshuffle() {
  shuffled.value = [...shuffled.value].sort(() => Math.random() - 0.5)
}

/* ------------------------------------------------------------ 画布 */
const canvas = ref(null)
const hasDrawn = ref(false)
let ctx = null

function initCanvas() {
  const c = canvas.value
  if (!c) return
  c.width = SIZE
  c.height = SIZE
  ctx = c.getContext('2d', { willReadFrequently: true })
  ctx.imageSmoothingEnabled = false
  ctx.clearRect(0, 0, SIZE, SIZE)
}

function clearCanvas() {
  if (!ctx) return
  ctx.clearRect(0, 0, SIZE, SIZE)
  hasDrawn.value = false
}

function cellAt(e) {
  const r = canvas.value.getBoundingClientRect()
  const x = Math.floor(((e.clientX - r.left) / r.width) * SIZE)
  const y = Math.floor(((e.clientY - r.top) / r.height) * SIZE)
  return [Math.max(0, Math.min(SIZE - 1, x)), Math.max(0, Math.min(SIZE - 1, y))]
}

let painting = false
function onDown(e) {
  if (!ctx) return
  painting = true
  canvas.value.setPointerCapture?.(e.pointerId)
  paintAt(e)
}
function onMove(e) {
  if (painting) paintAt(e)
}
function onUp() {
  painting = false
}

function paintAt(e) {
  const [x, y] = cellAt(e)
  ctx.fillStyle = cur.value
  ctx.fillRect(x, y, 1, 1)
  hasDrawn.value = true
}

/* ------------------------------------------------------------ 参考图 */
const refImg = ref(null) // 原始参考图 payload
const refTarget = ref(null) // 吸附到色板后的目标图 payload
const refJob = ref(false)
const refList = ref([])

/** url → 裸 base64：优先 fetch（用户图是绝对路径 / asset 协议），失败再走 loadImage */
async function toB64(url) {
  if (!url) throw new Error('空地址')
  if (String(url).startsWith('data:')) return bareB64(url)
  const res = await fetch(url)
  if (!res.ok) throw new Error('读取图片失败')
  const buf = await res.arrayBuffer()
  let bin = ''
  const bytes = new Uint8Array(buf)
  for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i])
  return btoa(bin)
}

/** 把参考图缩放成 SIZE×SIZE 的裸 base64，供后端处理 */
function toSmall(view) {
  const off = document.createElement('canvas')
  off.width = SIZE
  off.height = SIZE
  const c = off.getContext('2d')
  c.imageSmoothingEnabled = true
  // 等比铺满后居中裁切，避免变形
  const scale = Math.max(SIZE / view.width, SIZE / view.height)
  const w = view.width * scale
  const h = view.height * scale
  c.drawImage(view, (SIZE - w) / 2, (SIZE - h) / 2, w, h)
  return bareB64(off.toDataURL('image/png'))
}

/** 任意来源（payload 或 url）都收敛成 { png } */
async function useReference(payload) {
  refJob.value = true
  try {
    refImg.value = payload
    const view = await loadView(dataUrl(payload.png))
    const small = toSmall(view)
    // 目标图 = 参考图吸附到目标色板，评分才有意义
    const snapped = await api.ops.applyPalette(small, palette.value)
    refTarget.value = snapped
  } catch (e) {
    refTarget.value = null
    toast('参考图处理失败：' + e, 3500)
  } finally {
    refJob.value = false
  }
}

function loadView(src) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = () => reject(new Error('图片解码失败'))
    img.src = src
  })
}

async function onDrop(img) {
  if (!palette.value.length) {
    toast('先选一套目标色板')
    return
  }
  await useReference(img)
}

/** 从学习中心参考图里随机取一张 */
async function randomRef() {
  try {
    if (!refList.value.length) refList.value = (await api.learn.refsAll()) || []
    if (!refList.value.length) {
      toast('参考图库是空的，直接拖一张图片进来吧')
      return
    }
    const r = refList.value[Math.floor(Math.random() * refList.value.length)]
    let png = ''
    try {
      png = await toB64(r.url)
    } catch {
      /* asset 协议不可用时退回后端读文件 */
    }
    if (!png) {
      const img = await api.image.loadImage(r.url)
      png = img.png
    }
    await useReference({ png, width: r.width, height: r.height, name: r.name })
  } catch (e) {
    toast('读取参考图失败：' + e, 3500)
  }
}

/* ------------------------------------------------------------ 提交评分 */
const busy = ref(false)
const report = ref(null)

/** 逐像素吸附到最近的色板色（RGB 欧氏距离） */
function snapToPalette(source) {
  const c = document.createElement('canvas')
  c.width = source.width
  c.height = source.height
  const g = c.getContext('2d', { willReadFrequently: true })
  g.drawImage(source, 0, 0)
  const img = g.getImageData(0, 0, c.width, c.height)
  const data = img.data
  const rgb = palette.value.map((h) => {
    const s = String(h).replace('#', '')
    return [parseInt(s.slice(0, 2), 16), parseInt(s.slice(2, 4), 16), parseInt(s.slice(4, 6), 16)]
  })
  for (let i = 0; i < data.length; i += 4) {
    if (data[i + 3] < 128) continue
    let best = 0
    let bestD = Infinity
    for (let k = 0; k < rgb.length; k++) {
      const dr = data[i] - rgb[k][0]
      const dg = data[i + 1] - rgb[k][1]
      const db = data[i + 2] - rgb[k][2]
      const d = dr * dr + dg * dg + db * db
      if (d < bestD) {
        bestD = d
        best = k
      }
    }
    data[i] = rgb[best][0]
    data[i + 1] = rgb[best][1]
    data[i + 2] = rgb[best][2]
    data[i + 3] = 255
  }
  g.putImageData(img, 0, 0)
  return c
}

async function submit() {
  if (!hasDrawn.value) {
    toast('先在画布上画点什么')
    return
  }
  if (!refTarget.value) {
    toast('先选一张参考图作为目标')
    return
  }
  busy.value = true
  try {
    const snapped = snapToPalette(canvas.value)
    // 画布上回填吸附结果，让用户看到真实提交的样子
    ctx.clearRect(0, 0, SIZE, SIZE)
    ctx.drawImage(snapped, 0, 0)
    const userPng = bareB64(snapped.toDataURL('image/png'))
    const r = await api.ops.compareDraw(userPng, bareB64(refTarget.value.png), 30, 10)
    report.value = r
  } catch (e) {
    toast(String(e), 3500)
  } finally {
    busy.value = false
  }
}

function resetGame() {
  report.value = null
  clearCanvas()
  pickPalette()
}

const accuracyPct = computed(() => Math.round((report.value?.accuracy || 0) * 100))

/* 初始化 */
onMounted(async () => {
  initCanvas()
  await pickPalette()
})

watch(palette, () => {
  /* 色板变了但参考图还在时，重新算目标图 */
  if (refImg.value && palette.value.length) useReference(refImg.value)
})
</script>

<template>
  <Page title="调色板挑战" sub="只给你这套颜色，把参考图重新画一遍">
    <!-- 目标色板 -->
    <div class="card">
      <div class="card-title">
        🎯 目标色板
        <span v-if="target" class="muted" style="font-weight: 400">
          {{ target.name }}<template v-if="target.name_en"> · {{ target.name_en }}</template>
          · {{ palette.length }} 色
        </span>
        <span class="spacer"></span>
        <button class="btn btn-sm" @click="reshuffle">打乱顺序</button>
        <button class="btn btn-sm" @click="pickPalette">换一套</button>
      </div>

      <div v-if="shuffled.length" class="row-wrap">
        <button
          v-for="(c, i) in shuffled"
          :key="c + i"
          class="pal"
          :class="{ active: c === cur }"
          :style="{ background: c }"
          :title="c"
          @click="cur = c"
        ></button>
        <span class="value-chip mono" style="margin-left: 6px">{{ cur }}</span>
      </div>
      <div v-else class="empty">
        <span class="big">🎨</span>
        <span>{{ loadingPalette ? '读取色板…' : '还没有色板，点「换一套」。' }}</span>
      </div>
    </div>

    <div class="grid-2" style="margin-top: 14px">
      <!-- 画布 -->
      <div class="card">
        <div class="card-title">
          🖌 画布
          <span class="muted" style="font-weight: 400">{{ SIZE }}×{{ SIZE }}</span>
          <span class="spacer"></span>
          <button class="btn btn-sm" @click="clearCanvas">清空</button>
        </div>
        <div class="canvas-wrap checker">
          <canvas
            ref="canvas"
            class="board pixelated"
            :style="{ width: VIEW + 'px', height: VIEW + 'px' }"
            @pointerdown.prevent="onDown"
            @pointermove.prevent="onMove"
            @pointerup="onUp"
            @pointerleave="onUp"
          ></canvas>
        </div>
        <div class="row" style="margin-top: 10px">
          <span class="muted">当前画笔</span>
          <i class="dot-big" :style="{ background: cur || 'transparent' }"></i>
          <span class="mono">{{ cur || '—' }}</span>
          <span class="spacer"></span>
          <button class="btn btn-primary" :disabled="busy" @click="submit">
            {{ busy ? '评分中…' : '提交评分' }}
          </button>
          <button class="btn" @click="resetGame">重来</button>
        </div>
      </div>

      <!-- 参考图 -->
      <div class="card">
        <div class="card-title">
          🖼 参考图
          <span class="spacer"></span>
          <button class="btn btn-sm" :disabled="refJob" @click="randomRef">随机一张</button>
        </div>

        <template v-if="refTarget">
          <div class="checker ref-stage">
            <img :src="dataUrl(refTarget.png)" class="pixelated ref-img" alt="参考图" />
          </div>
          <div class="kv"><span>参考图</span><span class="mono">{{ refImg?.name || '已载入' }}</span></div>
          <div class="kv"><span>目标图</span><span class="mono">{{ refTarget.width }}×{{ refTarget.height }} · 吸附到色板</span></div>
          <div class="row" style="margin-top: 8px">
            <button class="btn btn-sm" @click="refTarget = null; refImg = null">换一张</button>
          </div>
        </template>
        <ImageDrop v-else :height="220" label="拖入参考图，或点这里选择" @loaded="onDrop" />
        <p class="muted" style="margin: 10px 0 0; line-height: 1.6">
          对比基准是「参考图吸附到你手上这套色板后的样子」——所以只要形状和明暗关系对上，
          就算全用色板内的颜色也能拿高分。
        </p>
      </div>
    </div>

    <!-- 评分结果 -->
    <div v-if="report" class="card" style="margin-top: 14px">
      <div class="card-title">📊 评分</div>
      <div class="row" style="align-items: flex-end; gap: 18px">
        <div class="big-num">{{ accuracyPct }}<span class="pct-sign">%</span></div>
        <div class="col" style="gap: 4px">
          <span class="stars">{{ starStr(report.stars) }}</span>
          <span class="badge badge-accent">{{ report.stars }} / 5 星</span>
        </div>
        <span class="spacer"></span>
        <span class="value-chip mono">
          相同 {{ report.same }} · 色差 {{ report.color_off }} · 多余 {{ report.extra }} · 缺失 {{ report.missing }}
        </span>
      </div>
      <div class="progress" style="margin: 12px 0 14px">
        <i :style="{ width: accuracyPct + '%' }"></i>
      </div>

      <div class="grid-2">
        <div>
          <div class="muted" style="margin-bottom: 6px">建议</div>
          <ul v-if="report.suggestions?.length" class="tips">
            <li v-for="(s, i) in report.suggestions" :key="i">{{ s }}</li>
          </ul>
          <p v-else class="muted">这次没有额外建议，保持住。</p>
        </div>
        <div v-if="report.diff_image" class="checker diff-stage">
          <img :src="dataUrl(report.diff_image)" class="pixelated diff-img" alt="差异图" />
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.pal {
  width: 34px;
  height: 34px;
  border-radius: 6px;
  border: 1px solid var(--border);
  cursor: pointer;
  padding: 0;
  transition: transform 0.12s;
}
.pal:hover {
  transform: translateY(-2px);
}
.pal.active {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}
.canvas-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-card);
  padding: 8px;
  overflow: auto;
}
.board {
  display: block;
  cursor: crosshair;
  touch-action: none;
  background: transparent;
}
.ref-stage {
  height: 220px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  overflow: hidden;
}
.ref-img {
  width: 220px;
  height: 220px;
  object-fit: contain;
}
.dot-big {
  display: inline-block;
  width: 20px;
  height: 20px;
  border-radius: 5px;
  border: 1px solid var(--border);
}
.big-num {
  font-size: 2.6em;
  font-weight: 700;
  line-height: 1;
  font-variant-numeric: tabular-nums;
  color: var(--text);
}
.pct-sign {
  font-size: 0.4em;
  color: var(--text-dim);
  margin-left: 2px;
}
.stars {
  color: var(--accent);
  letter-spacing: 2px;
  font-size: 1.15em;
}
.tips {
  margin: 0;
  padding-left: 18px;
  color: var(--text-2);
  font-size: 12.5px;
  line-height: 1.7;
}
.diff-stage {
  height: 180px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  overflow: hidden;
}
.diff-img {
  width: 180px;
  height: 180px;
  object-fit: contain;
}
</style>
