<script setup>
/**
 * 光源方向（id 19）—— 在图片上模拟一个方向光。
 *
 * 纯前端实现：把图放大画到 canvas（imageSmoothingEnabled = false 保持像素感），
 * 读取 ImageData 后按每个像素在「光源方向」上的投影算明暗系数（0.5~1.5），
 * 逐像素相乘并夹紧；光源颜色作为染色叠加（默认白色 = 不染色）。
 * 「保存」时把 canvas.toDataURL 的 base64 剥掉 data: 前缀交给 exportImage。
 */
import { ref, computed, watch, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { dataUrl, bareB64, pickSave } from '../lib/util'

const im = useImage()

const angle = ref(135) // 0..360，0° = 光从右侧来
const strength = ref(50) // 0..100
const lightColor = ref('#FFFFFF')

const canvas = ref(null)
const busy = ref(false)

const DIAL = 132

let sourceImg = null // 原始 HTMLImageElement
const sourceReady = ref(false)

const rad = computed(() => (angle.value * Math.PI) / 180)

function loadImg(b64) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = () => reject(new Error('图片解码失败'))
    img.src = dataUrl(b64)
  })
}

/**
 * 渲染一版加光后的图。
 * @param {number} scale 放大倍数（预览用整数倍，导出用 1）
 * @returns {HTMLCanvasElement|null}
 */
function renderLight(scale = 1) {
  if (!sourceImg) return null
  const w = sourceImg.naturalWidth
  const h = sourceImg.naturalHeight
  if (!w || !h) return null

  const cv = document.createElement('canvas')
  cv.width = Math.max(1, Math.round(w * scale))
  cv.height = Math.max(1, Math.round(h * scale))
  const ctx = cv.getContext('2d', { willReadFrequently: true })
  ctx.imageSmoothingEnabled = false
  ctx.drawImage(sourceImg, 0, 0, cv.width, cv.height)

  const imgData = ctx.getImageData(0, 0, cv.width, cv.height)
  const d = imgData.data

  // 光源方向单位向量（屏幕坐标 y 向下，所以 sin 取负）
  const a = rad.value
  const lx = Math.cos(a)
  const ly = -Math.sin(a)

  const cx = cv.width / 2
  const cy = cv.height / 2
  const rmax = Math.max(1, Math.hypot(cx, cy))
  const amp = (strength.value / 100) * 0.5 // 系数偏移幅度 0..0.5

  // 光源颜色（0..1），白色时等于不染色
  const hx = lightColor.value.replace('#', '')
  const lr = parseInt(hx.slice(0, 2), 16) / 255
  const lg = parseInt(hx.slice(2, 4), 16) / 255
  const lb = parseInt(hx.slice(4, 6), 16) / 255
  const tint = 0.34 // 染色混合比例

  for (let y = 0; y < cv.height; y++) {
    for (let x = 0; x < cv.width; x++) {
      const i = (y * cv.width + x) * 4
      if (d[i + 3] < 8) continue

      // 像素到中心的向量在光源方向上的投影，归一化到 -1..1
      const proj = ((x - cx) * lx + (y - cy) * ly) / rmax
      const f = 1 + amp * proj * 2 // 0.5..1.5（strength=100 时）

      const tr = 1 + (lr - 1) * tint
      const tg = 1 + (lg - 1) * tint
      const tb = 1 + (lb - 1) * tint

      d[i] = Math.min(255, Math.max(0, d[i] * f * tr))
      d[i + 1] = Math.min(255, Math.max(0, d[i + 1] * f * tg))
      d[i + 2] = Math.min(255, Math.max(0, d[i + 2] * f * tb))
    }
  }
  ctx.putImageData(imgData, 0, 0)
  return cv
}

/** 预览：按容器宽度算一个整数放大倍数，保证像素不被插值糊掉 */
function paintPreview() {
  if (!sourceReady.value) return
  const w = sourceImg.naturalWidth
  const h = sourceImg.naturalHeight
  const maxW = 520
  const maxH = 340
  let scale = Math.min(maxW / w, maxH / h)
  scale = scale >= 1 ? Math.min(8, Math.floor(scale)) : scale
  if (!isFinite(scale) || scale <= 0) scale = 1

  const cv = renderLight(scale)
  if (!cv) return
  const target = canvas.value
  if (target) {
    target.width = cv.width
    target.height = cv.height
    const ctx = target.getContext('2d')
    ctx.imageSmoothingEnabled = false
    ctx.clearRect(0, 0, cv.width, cv.height)
    ctx.drawImage(cv, 0, 0)
  }
}

async function onLoaded(img) {
  im.set(img)
  try {
    sourceImg = await loadImg(img.png)
    sourceReady.value = true
    // canvas 在 v-else 分支里，等 DOM 更新完再画
    await nextTick()
    paintPreview()
  } catch (e) {
    toast('图片解码失败：' + e, 3000)
  }
}

/** 清空当前图片 */
function clearImage() {
  im.clear()
  sourceImg = null
  sourceReady.value = false
}

/** 重置参数（不动图片） */
function resetAll() {
  angle.value = 135
  strength.value = 50
  lightColor.value = '#FFFFFF'
  paintPreview()
}

/** 导出：按原图分辨率重新渲染一次，避免保存放大后的图 */
async function save() {
  if (!sourceReady.value) {
    toast('请先选择一张图片')
    return
  }
  busy.value = true
  try {
    const cv = renderLight(1)
    if (!cv) return
    const b64 = bareB64(cv.toDataURL('image/png'))
    const path = await pickSave('light-source.png', 'png', 'PNG')
    if (!path) return
    await api.image.exportImage(b64, path)
    toast('已保存到 ' + path, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

/** 方位盘：点哪儿，光就从哪儿来 */
function pickAngle(e) {
  const el = e.currentTarget
  const rect = el.getBoundingClientRect()
  const dx = e.clientX - rect.left - rect.width / 2
  const dy = e.clientY - rect.top - rect.height / 2
  let a = (Math.atan2(-dy, dx) * 180) / Math.PI
  if (a < 0) a += 360
  angle.value = Math.round(a)
}

/** 方位盘上的小圆点位置 */
const dialDot = computed(() => {
  const r = DIAL / 2 - 12
  return {
    left: DIAL / 2 + Math.cos(rad.value) * r + 'px',
    top: DIAL / 2 - Math.sin(rad.value) * r + 'px'
  }
})

watch([angle, strength, lightColor], paintPreview)

onMounted(() => {
  if (im.image.value) {
    onLoaded(im.image.value)
  }
})
</script>

<template>
  <Page title="光源方向" sub="给像素画加一盏方向光，检查体积感与受光面">
    <template #head>
      <div class="row-wrap" style="margin: 6px 0 12px">
        <button class="btn btn-sm" :disabled="!sourceReady" @click="resetAll">↺ 重置参数</button>
        <button class="btn btn-primary" :disabled="!sourceReady || busy" @click="save">
          {{ busy ? '保存中…' : '⬇ 保存' }}
        </button>
      </div>
    </template>

    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 图片</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <div class="canvas-wrap checker">
            <canvas ref="canvas" class="pixelated canvas"></canvas>
          </div>
          <div class="row" style="margin-top: 10px">
            <span class="muted mono">
              {{ im.image.value.width }}×{{ im.image.value.height }}
            </span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="clearImage">换一张</button>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">💡 光源</div>

        <div class="dial-row">
          <div class="dial" :style="{ width: DIAL + 'px', height: DIAL + 'px' }" @click="pickAngle">
            <div class="dial-cross-h"></div>
            <div class="dial-cross-v"></div>
            <div class="dial-dot" :style="dialDot"></div>
          </div>
          <div class="col" style="gap: 4px">
            <div class="muted">点圆盘决定来光方向</div>
            <div class="value-chip mono">{{ angle }}°</div>
            <div class="muted" style="font-size: 0.85em">0° = 右侧，逆时针增大</div>
          </div>
        </div>

        <div class="row" style="margin-top: 12px">
          <span class="muted" style="width: 42px">角度</span>
          <input v-model.number="angle" class="slider grow" type="range" min="0" max="360" step="1" />
          <span class="value-chip mono">{{ angle }}°</span>
        </div>

        <div class="row" style="margin-top: 10px">
          <span class="muted" style="width: 42px">强度</span>
          <input v-model.number="strength" class="slider grow" type="range" min="0" max="100" step="1" />
          <span class="value-chip mono">{{ strength }}</span>
        </div>

        <div class="row" style="margin-top: 12px">
          <ColorField v-model="lightColor" label="光源颜色" />
        </div>

        <p class="muted" style="margin: 12px 0 0; line-height: 1.6">
          明暗系数 = 1 + 强度 × 像素在光源方向上的投影（夹在 0.5~1.5），
          因此受光面变亮、背光面变暗；光源颜色会按比例染到亮部上。
        </p>
      </div>
    </div>

    <div v-if="!sourceReady" class="empty" style="margin-top: 14px">
      <div class="big">💡</div>
      <div>拖入一张图，调角度与强度看方向光效果</div>
    </div>
  </Page>
</template>

<style scoped>
.canvas-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background: var(--preview-bg);
  padding: 10px;
  overflow: auto;
  min-height: 180px;
}
.canvas {
  display: block;
  max-width: 100%;
}
.dial-row {
  display: flex;
  align-items: center;
  gap: 16px;
}
.dial {
  position: relative;
  border-radius: 50%;
  border: 1px solid var(--border);
  background: var(--bg-alt);
  cursor: crosshair;
  flex: 0 0 auto;
}
.dial-cross-h,
.dial-cross-v {
  position: absolute;
  background: var(--border-soft);
}
.dial-cross-h {
  left: 8%;
  right: 8%;
  top: 50%;
  height: 1px;
}
.dial-cross-v {
  top: 8%;
  bottom: 8%;
  left: 50%;
  width: 1px;
}
.dial-dot {
  position: absolute;
  width: 14px;
  height: 14px;
  margin: -7px 0 0 -7px;
  border-radius: 50%;
  background: var(--accent);
  border: 2px solid var(--card);
  box-shadow: 0 0 0 1px var(--accent);
  pointer-events: none;
}
</style>
