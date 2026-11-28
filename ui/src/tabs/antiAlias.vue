<script setup>
/**
 * 抗锯齿（id 8）—— 像素画去锯齿。
 *
 * 后端没有专门的抗锯齿命令，这里用「限色 + 最近邻重映射」组合实现：
 *   1) api.ops.quantize(png, n)     → 取调色板
 *   2) api.ops.applyPalette(png, palette) → 把原图重映射到该调色板
 *   3) 前端再做一次「只平滑硬边」的 3×3 均值混合（容差决定什么算硬边，
 *      强度决定混合多少），把阶梯状边缘磨圆。
 * 左「量化前」/ 右「量化后」对比，并展示提取到的调色板。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { dataUrl, bareB64, copyText } from '../lib/util'

const im = useImage()

const colorCount = ref(12) // 量化色数 2..32
const tolerance = ref(30) // 容差 0..100：多大色差算「硬边」
const strength = ref(60) // 强度 0..100：边缘混合比例

const palette = ref([])
const usage = ref([])
const aaPng = ref('') // 抗锯齿后的预览图（前端 canvas 产出）
const stats = ref(null)

const hasPalette = computed(() => palette.value.length > 0)

function loadImg(b64) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = () => reject(new Error('图片解码失败'))
    img.src = dataUrl(b64)
  })
}

/**
 * 只对「硬边」像素做 3×3 均值混合：
 * 邻域色差超过容差阈值才认为是边缘，平坦区域保持像素原样（不会糊）。
 */
async function aaPass(b64, tol, str) {
  const img = await loadImg(b64)
  const w = img.naturalWidth
  const h = img.naturalHeight
  if (!w || !h) return b64

  const cv = document.createElement('canvas')
  cv.width = w
  cv.height = h
  const ctx = cv.getContext('2d', { willReadFrequently: true })
  ctx.imageSmoothingEnabled = false
  ctx.drawImage(img, 0, 0)

  const src = ctx.getImageData(0, 0, w, h)
  const d = src.data
  const out = new Uint8ClampedArray(d)

  const k = (str / 100) * 0.65 // 最大混合系数
  const thr = 1 + (tol / 100) * 90 // 硬边判定阈值（三通道差之和）
  const dirs = [[1, 0], [-1, 0], [0, 1], [0, -1]]

  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4
      if (d[i + 3] < 8) continue // 透明像素跳过

      let edge = false
      for (const [dx, dy] of dirs) {
        const nx = x + dx
        const ny = y + dy
        if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue
        const j = (ny * w + nx) * 4
        const diff =
          Math.abs(d[i] - d[j]) + Math.abs(d[i + 1] - d[j + 1]) + Math.abs(d[i + 2] - d[j + 2])
        if (diff > thr) {
          edge = true
          break
        }
      }
      if (!edge) continue

      let r = 0
      let g = 0
      let b = 0
      let n = 0
      for (let oy = -1; oy <= 1; oy++) {
        for (let ox = -1; ox <= 1; ox++) {
          const nx = x + ox
          const ny = y + oy
          if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue
          const j = (ny * w + nx) * 4
          r += d[j]
          g += d[j + 1]
          b += d[j + 2]
          n++
        }
      }
      out[i] = d[i] * (1 - k) + (r / n) * k
      out[i + 1] = d[i + 1] * (1 - k) + (g / n) * k
      out[i + 2] = d[i + 2] * (1 - k) + (b / n) * k
    }
  }

  ctx.putImageData(new ImageData(out, w, h), 0, 0)
  return bareB64(cv.toDataURL('image/png'))
}

async function run() {
  if (!im.image.value) {
    toast('请先选择一张图片')
    return
  }
  const n = Math.max(2, Math.min(32, Math.round(colorCount.value)))
  const q = await im.run((png) => api.ops.quantize(png, n), '量化')
  if (!q) return

  palette.value = q.palette || []
  usage.value = q.usage || []

  const applied = await im.run(
    (png) => api.ops.applyPalette(png, palette.value),
    '应用调色板'
  )
  if (!applied) return

  im.setResult(applied)
  stats.value = {
    colors: applied.colors ?? palette.value.length,
    width: applied.width,
    height: applied.height
  }

  try {
    aaPng.value = await aaPass(applied.png, tolerance.value, strength.value)
  } catch (e) {
    aaPng.value = applied.png
    toast('边缘平滑失败：' + e, 3000)
  }
  // 把最终结果换成平滑后的图，「导出 PNG」才有意义
  im.setResult({ ...applied, png: aaPng.value })
}

/** 只重跑前端平滑，不重新量化 */
async function resoften() {
  const base = im.result.value?.png
  if (!base) {
    toast('请先运行一次')
    return
  }
  try {
    aaPng.value = await aaPass(base, tolerance.value, strength.value)
    im.setResult({ ...im.result.value, png: aaPng.value })
  } catch (e) {
    toast(String(e), 3000)
  }
}

/** 换图：连同调色板与预览一起清空，避免旧结果残留 */
function clearImage() {
  im.clear()
  palette.value = []
  usage.value = []
  aaPng.value = ''
  stats.value = null
}

const usagePairs = computed(() =>
  palette.value.map((hex, i) => ({ hex, count: usage.value[i] || 0 }))
)

async function copy(hex) {
  if (await copyText(hex)) toast('已复制 ' + hex)
}
</script>

<template>
  <Page title="抗锯齿" sub="限制色数 + 最近邻重映射，把像素画的阶梯边缘磨平滑">
    <template #head>
      <div class="row-wrap" style="margin: 6px 0 12px">
        <button class="btn" :disabled="!im.result.value" @click="im.saveAs('antialias.png')">
          ⬇ 导出 PNG
        </button>
        <span class="muted">导出的就是右侧平滑后的结果</span>
      </div>
    </template>

    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 图片</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="im.set" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :before-meta="`${im.image.value.width}×${im.image.value.height}`"
            :before-label="'原图'"
          />
          <div class="row" style="margin-top: 10px">
            <span class="muted mono">{{ im.image.value.name || '' }}</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="clearImage">换一张</button>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">🎛 参数</div>
        <div class="row" style="margin-top: 4px">
          <span class="muted" style="width: 56px">颜色数</span>
          <input v-model.number="colorCount" class="slider grow" type="range" min="2" max="32" step="1" />
          <span class="value-chip mono">{{ colorCount }}</span>
        </div>
        <div class="row" style="margin-top: 10px">
          <span class="muted" style="width: 56px">容差</span>
          <input v-model.number="tolerance" class="slider grow" type="range" min="0" max="100" step="1" />
          <span class="value-chip mono">{{ tolerance }}</span>
        </div>
        <div class="row" style="margin-top: 10px">
          <span class="muted" style="width: 56px">强度</span>
          <input v-model.number="strength" class="slider grow" type="range" min="0" max="100" step="1" />
          <span class="value-chip mono">{{ strength }}</span>
        </div>

        <div class="row-wrap" style="margin-top: 14px">
          <button class="btn btn-primary" :disabled="im.busy.value || !im.hasImage.value" @click="run">
            {{ im.busy.value ? '处理中…' : '运行' }}
          </button>
          <button class="btn" :disabled="!im.result.value" @click="resoften">仅重新平滑</button>
        </div>

        <p class="muted" style="margin: 12px 0 0; line-height: 1.6">
          抗锯齿通过限制色数 + 最近邻重映射来平滑边缘：先把整张图压到 N 色，
          再只对色差超过「容差」的硬边像素做邻域均值混合，「强度」控制混合比例。
          平坦色块不受影响，所以不会把像素画糊掉。
        </p>
      </div>
    </div>

    <div v-if="!im.result.value" class="empty" style="margin-top: 14px">
      <div class="big">✨</div>
      <div>载入一张像素画，点「运行」看量化前后对比</div>
    </div>

    <div v-else class="card" style="margin-top: 14px">
      <div class="card-title">
        🔍 量化前 / 量化后
        <span v-if="stats" class="muted" style="font-weight: 400">
          {{ stats.width }}×{{ stats.height }} · {{ palette.length }} 色
        </span>
      </div>
      <ImagePane
        :before="im.image.value.png"
        :after="aaPng || im.result.value?.png"
        before-label="量化前"
        after-label="量化后（抗锯齿）"
      />
    </div>

    <div v-if="hasPalette" class="card" style="margin-top: 14px">
      <div class="card-title">🎨 提取到的调色板</div>
      <div class="row-wrap">
        <div v-for="p in usagePairs" :key="p.hex" class="pal-item" @click="copy(p.hex)">
          <div class="pal-color" :style="{ background: p.hex }"></div>
          <div class="pal-hex mono">{{ p.hex }}</div>
          <div class="pal-count muted">{{ p.count }} px</div>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.pal-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  cursor: pointer;
  width: 72px;
}
.pal-color {
  width: 100%;
  height: 46px;
  border-radius: 6px;
  border: 1px solid var(--border);
}
.pal-hex {
  font-size: 0.8em;
  color: var(--text-2);
}
.pal-count {
  font-size: 0.77em;
}
</style>
