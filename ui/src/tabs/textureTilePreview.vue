<script setup>
/**
 * 纹理平铺 —— 载入一张小图，用 CSS background-repeat 平铺预览，
 * 并用 canvas 做一次「无缝检查」：比较左右边缘列、上下边缘行的像素差。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import { toast } from '../lib/state'
import { dataUrl, bareB64 } from '../lib/util'

/* 当前图（裸 base64）与尺寸 */
const imgB64 = ref('')
const w = ref(0)
const h = ref(0)
const name = ref('示例图案')

/* 平铺倍数 1~8：1 倍 = 一个图像像素占 1 个屏幕像素 */
const mult = ref(2)

const previewStyle = computed(() => {
  if (!imgB64.value) return {}
  // background-size 取「原尺寸 × 倍数」，倍数越大单块越大、重复次数越少
  return {
    backgroundImage: `url("${dataUrl(imgB64.value)}")`,
    backgroundRepeat: 'repeat',
    backgroundSize: `${w.value * mult.value}px ${h.value * mult.value}px`
  }
})

/* ------------------------------------------------------ 无缝检查 */
const seam = ref(null) // { col, row, avg }
const checking = ref(false)

function analyzeSeam() {
  if (!imgB64.value) return
  checking.value = true
  const img = new Image()
  img.onload = () => {
    try {
      const cv = document.createElement('canvas')
      cv.width = img.naturalWidth
      cv.height = img.naturalHeight
      const ctx = cv.getContext('2d', { willReadFrequently: true })
      ctx.drawImage(img, 0, 0)
      const W = cv.width
      const H = cv.height
      const d = ctx.getImageData(0, 0, W, H).data
      const at = (x, y) => (y * W + x) * 4

      // 左右两列逐像素比，上下两行同理
      let colSum = 0
      for (let y = 0; y < H; y++) {
        const a = at(0, y)
        const b = at(W - 1, y)
        colSum +=
          (Math.abs(d[a] - d[b]) +
            Math.abs(d[a + 1] - d[b + 1]) +
            Math.abs(d[a + 2] - d[b + 2]) +
            Math.abs(d[a + 3] - d[b + 3])) /
          4
      }
      let rowSum = 0
      for (let x = 0; x < W; x++) {
        const a = at(x, 0)
        const b = at(x, H - 1)
        rowSum +=
          (Math.abs(d[a] - d[b]) +
            Math.abs(d[a + 1] - d[b + 1]) +
            Math.abs(d[a + 2] - d[b + 2]) +
            Math.abs(d[a + 3] - d[b + 3])) /
          4
      }
      const col = H ? colSum / H : 0
      const row = W ? rowSum / W : 0
      seam.value = { col, row, avg: (col + row) / 2 }
    } catch (e) {
      toast(String(e), 3000)
    } finally {
      checking.value = false
    }
  }
  img.onerror = () => {
    checking.value = false
    toast('读取图片失败', 3000)
  }
  img.src = dataUrl(imgB64.value)
}

const seamless = computed(() => seam.value && seam.value.avg < 12)

/* ------------------------------------------------------ 默认示例图 */
/** 用一张 16×16 的示例砖块图案，避免一进来空白 */
function makeSample() {
  const S = 16
  const cv = document.createElement('canvas')
  cv.width = S
  cv.height = S
  const ctx = cv.getContext('2d')
  const palette = ['#2B2B3A', '#3F3F55', '#5A5A75', '#8A8AA8']
  for (let y = 0; y < S; y++) {
    for (let x = 0; x < S; x++) {
      const brick = (Math.floor((x + (y >> 3) * 8) / 8) + (y >> 2)) % 2
      let idx = brick ? 2 : 1
      if (x % 8 === 0 || y % 4 === 0) idx = 0
      else if (y % 4 === 1) idx = 3
      ctx.fillStyle = palette[idx]
      ctx.fillRect(x, y, 1, 1)
    }
  }
  imgB64.value = bareB64(cv.toDataURL('image/png'))
  w.value = S
  h.value = S
  name.value = '示例图案'
  analyzeSeam()
}

function onLoaded(img) {
  if (!img || !img.png) return
  imgB64.value = bareB64(img.png)
  w.value = img.width || 0
  h.value = img.height || 0
  name.value = '已载入图片'
  seam.value = null
  analyzeSeam()
}

onMounted(makeSample)
</script>

<template>
  <Page title="纹理平铺" sub="小图 → 平铺预览，检查边缘是否无缝">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">📥 源图</div>
        <ImageDrop label="拖入小尺寸贴图（建议 8~32px）" :height="170" @loaded="onLoaded" />
        <div class="kv" style="margin-top: 10px">
          <span>当前</span><span class="mono">{{ name }}</span>
        </div>
        <div class="kv"><span>尺寸</span><span class="mono">{{ w }} × {{ h }}</span></div>
        <div class="kv">
          <span>单块显示</span><span class="mono">{{ w * mult }} × {{ h * mult }} px</span>
        </div>
      </div>

      <div class="card">
        <div class="card-title">🧩 平铺设置</div>
        <div class="row">
          <span class="muted" style="min-width: 5em">平铺倍数</span>
          <input v-model.number="mult" class="slider" type="range" min="1" max="8" step="1" />
          <span class="mono" style="width: 3em; text-align: right">{{ mult }}×</span>
        </div>
        <p class="muted" style="margin: 6px 0 0">
          1 倍 = 原始像素大小；倍数越大，单块越大、重复次数越少。
        </p>
        <div class="hsep"></div>
        <div class="row-wrap">
          <button class="btn" :disabled="checking" @click="analyzeSeam">
            {{ checking ? '检查中…' : '无缝检查' }}
          </button>
          <button class="btn btn-ghost" @click="mult = 1">原始大小</button>
        </div>
        <div v-if="seam" style="margin-top: 10px">
          <div class="kv">
            <span>接缝差异 平均</span>
            <span class="mono">{{ seam.avg.toFixed(1) }}（0-255）</span>
          </div>
          <div class="kv">
            <span>左右列 / 上下行</span>
            <span class="mono">{{ seam.col.toFixed(1) }} / {{ seam.row.toFixed(1) }}</span>
          </div>
          <div style="margin-top: 8px">
            <span v-if="seamless" class="badge seam-ok">接近无缝</span>
            <span v-else class="badge badge-accent">有明显接缝</span>
          </div>
        </div>
        <div v-else class="muted" style="margin-top: 10px">尚未检查</div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        👀 平铺预览
        <span class="muted" style="margin-left: auto">重复平铺效果，1 倍 = 原图像素大小</span>
      </div>
      <div v-if="imgB64" class="tile-area" :style="previewStyle"></div>
      <div v-else class="empty">
        <div class="big">🧩</div>
        <div>还没有图案，先拖一张小图或使用默认示例</div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.tile-area {
  height: 320px;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background-color: var(--card);
  /* 关掉缩放平滑，平铺后像素边缘保持锐利 */
  image-rendering: pixelated;
}
</style>

<style>
/* 无缝判定徽标：绿 = 接近无缝，橙 = 有明显接缝（深浅主题各一套） */
.badge.seam-ok {
  background: #e8f5e9;
  border-color: #66bb6a;
  color: #2e7d32;
}
html[data-theme='dark'] .badge.seam-ok {
  background: #1f3a24;
  border-color: #66bb6a;
  color: #a5d6a7;
}
html[data-theme='dark'] .badge.seam-bad {
  background: #3a3020;
  border-color: #ffa726;
  color: #ffb74d;
}
</style>
