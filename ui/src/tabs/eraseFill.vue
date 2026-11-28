<script setup>
/**
 * 擦除修复 —— 抹掉不需要的像素再让后端补回来。
 * 遮罩来源两种：① 按亮度阈值自动生成；② 在原图上用鼠标涂抹。
 * 后端约定：遮罩有 alpha 时 alpha>32 视为待填补，否则亮度>127 视为待填补，
 * 所以这里的手绘遮罩用「不透明白色笔刷 + 透明底」。
 */
import { ref, computed, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64, dataUrl } from '../lib/util'

const im = useImage()

/* 模式列表由后端给（平滑/邻近/纯色） */
const modes = ref([])
const mode = ref(0)
const solidColor = ref('#FFFFFF')
const threshold = ref(128)

/* 画布 */
const viewEl = ref(null) // 可见画布：原图 + 半透明遮罩
const viewCtx = ref(null)
let maskCanvas = null // 隐藏画布：真正的遮罩（白笔刷 / 透明底）
let tintCanvas = null // 遮罩染色用，仅为了显示
let srcImage = null // 原图的 Image 对象

const brush = ref(12)
const painting = ref(false)
let lastPt = null

/* 遮罩状态 */
const maskPng = ref('')
const maskEmpty = ref(null)
const checking = ref(false)

const hasMask = computed(() => !!maskPng.value && maskEmpty.value === false)
const isSolid = computed(() => Number(mode.value) === 2)

/* ------------------------------------------------------ 模式 */
async function loadModes() {
  try {
    modes.value = await api.ops.eraseModes()
    if (modes.value.length) mode.value = modes.value[0].id
  } catch (e) {
    toast(String(e), 3000)
  }
}
onMounted(loadModes)

/* ------------------------------------------------------ 画布准备 */
function ensureCanvases(w, h) {
  const size = { w: Math.max(1, w), h: Math.max(1, h) }
  maskCanvas = document.createElement('canvas')
  maskCanvas.width = size.w
  maskCanvas.height = size.h
  tintCanvas = document.createElement('canvas')
  tintCanvas.width = size.w
  tintCanvas.height = size.h
}

/** 把遮罩画成红色半透明层，叠在原图上给用户看 */
function render() {
  const cv = viewEl.value
  if (!cv || !srcImage) return
  if (!viewCtx.value) viewCtx.value = cv.getContext('2d')
  const ctx = viewCtx.value
  ctx.clearRect(0, 0, cv.width, cv.height)
  ctx.drawImage(srcImage, 0, 0, cv.width, cv.height)

  // 遮罩 → 染成主题强调色 → 半透明叠加（颜色取自 CSS 变量，跟随主题）
  const accent =
    getComputedStyle(document.documentElement).getPropertyValue('--accent').trim() || '#E53935'
  const tc = tintCanvas.getContext('2d')
  tc.clearRect(0, 0, tintCanvas.width, tintCanvas.height)
  tc.drawImage(maskCanvas, 0, 0)
  tc.globalCompositeOperation = 'source-in'
  tc.fillStyle = accent
  tc.fillRect(0, 0, tintCanvas.width, tintCanvas.height)
  tc.globalCompositeOperation = 'source-over'

  ctx.globalAlpha = 0.55
  ctx.drawImage(tintCanvas, 0, 0, cv.width, cv.height)
  ctx.globalAlpha = 1
}

/** 遮罩内容变化后：转 base64 并问后端空不空 */
async function syncMask() {
  if (!maskCanvas) return
  maskPng.value = bareB64(maskCanvas.toDataURL('image/png'))
  const w = im.image.value?.width || 0
  const h = im.image.value?.height || 0
  if (!w || !h) return
  checking.value = true
  try {
    maskEmpty.value = await api.ops.eraseMaskEmpty(maskPng.value, w, h)
  } catch (e) {
    maskEmpty.value = null
  } finally {
    checking.value = false
  }
}

/** 载入一张被后端生成的遮罩（自动遮罩） */
function loadMaskInto(maskPngB64) {
  const img = new Image()
  img.onload = () => {
    const mctx = maskCanvas.getContext('2d')
    mctx.clearRect(0, 0, maskCanvas.width, maskCanvas.height)
    mctx.drawImage(img, 0, 0, maskCanvas.width, maskCanvas.height)
    render()
    syncMask()
  }
  img.src = dataUrl(maskPngB64)
}

/* ------------------------------------------------------ 载入原图 */
function onLoaded(img) {
  im.set(img)
  srcImage = null
  maskPng.value = ''
  maskEmpty.value = null
  viewCtx.value = null
  ensureCanvases(img.width, img.height)

  const im2 = new Image()
  im2.onload = async () => {
    srcImage = im2
    await nextTick()
    const cv = viewEl.value
    if (!cv) return
    cv.width = maskCanvas.width
    cv.height = maskCanvas.height
    render()
  }
  im2.src = dataUrl(bareB64(img.png))
}

/** 放弃当前图与遮罩，回到空态 */
function reset() {
  im.clear()
  srcImage = null
  maskPng.value = ''
  maskEmpty.value = null
  viewCtx.value = null
  lastPt = null
  painting.value = false
}

/* ------------------------------------------------------ 涂抹 */
function pos(e) {
  const cv = viewEl.value
  const r = cv.getBoundingClientRect()
  return {
    x: ((e.clientX - r.left) / r.width) * cv.width,
    y: ((e.clientY - r.top) / r.height) * cv.height
  }
}

function strokeTo(from, to) {
  const ctx = maskCanvas.getContext('2d')
  ctx.strokeStyle = '#FFFFFF'
  ctx.fillStyle = '#FFFFFF'
  ctx.lineWidth = Number(brush.value) || 12
  ctx.lineCap = 'round'
  ctx.lineJoin = 'round'
  if (from) {
    ctx.beginPath()
    ctx.moveTo(from.x, from.y)
    ctx.lineTo(to.x, to.y)
    ctx.stroke()
  } else {
    // 单击也要留下一个圆点
    ctx.beginPath()
    ctx.arc(to.x, to.y, (Number(brush.value) || 12) / 2, 0, Math.PI * 2)
    ctx.fill()
  }
}

function onDown(e) {
  if (!srcImage) return
  painting.value = true
  lastPt = pos(e)
  strokeTo(null, lastPt)
  render()
  e.target.setPointerCapture?.(e.pointerId)
}

function onMove(e) {
  if (!painting.value) return
  const p = pos(e)
  strokeTo(lastPt, p)
  lastPt = p
  render()
}

async function onUp() {
  if (!painting.value) return
  painting.value = false
  lastPt = null
  await syncMask()
}

async function clearMask() {
  if (!maskCanvas) return
  maskCanvas.getContext('2d').clearRect(0, 0, maskCanvas.width, maskCanvas.height)
  render()
  await syncMask()
}

/* ------------------------------------------------------ 自动遮罩 */
async function autoMask() {
  if (!im.image.value?.png) {
    toast('请先选择一张图片')
    return
  }
  try {
    const payload = await api.ops.eraseAutoMask(im.image.value.png, Number(threshold.value))
    loadMaskInto(payload.png)
    toast('已生成自动遮罩')
  } catch (e) {
    toast(String(e), 3000)
  }
}

/* ------------------------------------------------------ 执行修复 */
async function run() {
  if (!hasMask.value) {
    toast('遮罩为空，先在图上涂几笔或生成自动遮罩')
    return
  }
  await im.run(
    (png) => api.ops.eraseFill(png, maskPng.value, Number(mode.value), solidColor.value),
    '擦除修复'
  )
}
</script>

<template>
  <Page title="擦除修复" sub="抹掉多余像素，用平滑 / 邻近 / 纯色三种方式补回来">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 源图</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :before-meta="`${im.image.value.width}×${im.image.value.height}`"
            :max-height="240"
          />
          <div class="row" style="margin-top: 10px">
            <button class="btn btn-ghost btn-sm" @click="reset()">重新选择</button>
            <div class="spacer"></div>
            <span class="badge">{{ im.image.value.colors }} 色</span>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">🧽 修复方式</div>
        <div class="segmented">
          <button
            v-for="m in modes"
            :key="m.id"
            :class="{ active: Number(mode) === m.id }"
            @click="mode = m.id"
          >
            {{ m.name }}
          </button>
        </div>
        <p class="muted" style="margin: 8px 0 0">
          {{ modes.find((m) => m.id === Number(mode))?.desc || '选择一种填充方式' }}
        </p>

        <div v-if="isSolid" class="row" style="margin-top: 12px">
          <ColorField v-model="solidColor" label="填充色" />
        </div>

        <div class="hsep"></div>

        <div class="card-title">✨ 自动遮罩</div>
        <div class="row">
          <span class="muted" style="min-width: 4em">亮度阈值</span>
          <input v-model.number="threshold" class="slider" type="range" min="0" max="255" step="1" />
          <span class="mono" style="width: 3em; text-align: right">{{ threshold }}</span>
        </div>
        <div class="row" style="margin-top: 10px">
          <button class="btn" :disabled="!im.hasImage.value" @click="autoMask">自动生成遮罩</button>
          <span class="muted">比阈值亮的像素会被标记为待修复</span>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        🖌 手动涂抹遮罩
        <span class="muted" style="margin-left: auto">在图上按住拖动即可标记</span>
      </div>
      <div v-if="im.hasImage.value" class="paint-wrap">
        <canvas
          ref="viewEl"
          class="paint-canvas"
          @pointerdown.prevent="onDown"
          @pointermove.prevent="onMove"
          @pointerup="onUp"
          @pointerleave="onUp"
        ></canvas>
      </div>
      <div v-else class="empty">
        <div class="big">🧽</div>
        <div>先载入一张图片，再在这里涂抹要擦掉的区域。</div>
      </div>

      <div class="row-wrap" style="margin-top: 12px">
        <span class="muted" style="min-width: 4em">笔刷</span>
        <input v-model.number="brush" class="slider" type="range" min="4" max="32" step="1" />
        <span class="mono" style="width: 3em; text-align: right">{{ brush }}</span>
        <button class="btn btn-ghost" :disabled="!im.hasImage.value" @click="clearMask">清空遮罩</button>
      </div>

      <div class="kv" style="margin-top: 10px">
        <span>遮罩状态</span>
        <span class="mono">
          {{ checking ? '检查中…' : maskEmpty === null ? '—' : maskEmpty ? '空' : '已标记区域' }}
        </span>
      </div>
      <div style="margin-top: 6px">
        <span v-if="hasMask" class="badge badge-accent">可执行修复</span>
        <span v-else class="badge">遮罩为空</span>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="row">
        <button class="btn btn-primary" :disabled="!im.hasImage.value || !hasMask || im.busy.value" @click="run">
          {{ im.busy.value ? '修复中…' : '执行擦除修复' }}
        </button>
        <div class="spacer"></div>
        <button class="btn" :disabled="!im.result.value" @click="im.saveAs('erased.png')">保存结果</button>
      </div>
    </div>

    <div v-if="im.result.value" class="card" style="margin-top: 14px">
      <div class="card-title">🖼 前后对比</div>
      <ImagePane
        :before="im.image.value.png"
        :after="im.result.value.png"
        before-label="原图"
        after-label="修复后"
        :before-meta="`${im.image.value.width}×${im.image.value.height}`"
        :after-meta="`${im.result.value.width}×${im.result.value.height}`"
        :max-height="360"
      />
    </div>
  </Page>
</template>

<style scoped>
.paint-wrap {
  display: flex;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background: var(--preview-bg);
  padding: 8px;
}
.paint-canvas {
  max-width: 100%;
  max-height: 400px;
  object-fit: contain;
  cursor: crosshair;
  touch-action: none;
  image-rendering: pixelated;
}
</style>
