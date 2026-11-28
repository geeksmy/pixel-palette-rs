<script setup>
/**
 * 明暗重构（id 10）—— 把图片按明度压成 N 阶灰阶 / 彩色分阶。
 *
 * 主处理走 api.effects.posterize(png, levels)（后端把明度量化到 N 阶）；
 * 勾选「保留色相」时，在前端把结果图的明度台阶套回原图的色相/饱和度，
 * 得到「彩色分阶」——只用后端的阶数，不改后端命令。
 * 另外调 api.effects.imageHistogram(png) 画明度分布。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { dataUrl, bareB64, pickSave } from '../lib/util'

const im = useImage()

const levels = ref(4) // 阶数 2..8
const keepHue = ref(false)
const hist = ref(null) // { buckets, total, labels }
const previewPng = ref('') // 最终展示的图（可能是彩色分阶）
const grayPng = ref('') // 纯灰阶结果，切回灰阶时用

const hasResult = computed(() => !!im.result.value)

function loadImg(b64) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = () => reject(new Error('图片解码失败'))
    img.src = dataUrl(b64)
  })
}

/** 把结果图的明度台阶套回原图的色相：按「灰阶值 / 原灰度」缩放 RGB */
async function colorize(grayB64, originalB64) {
  const [g, o] = await Promise.all([loadImg(grayB64), loadImg(originalB64)])
  const w = g.naturalWidth
  const h = g.naturalHeight
  if (!w || !h) return grayB64

  const cg = document.createElement('canvas')
  cg.width = w
  cg.height = h
  const ctxG = cg.getContext('2d', { willReadFrequently: true })
  ctxG.drawImage(g, 0, 0)
  const gd = ctxG.getImageData(0, 0, w, h).data

  const co = document.createElement('canvas')
  co.width = w
  co.height = h
  const ctxO = co.getContext('2d', { willReadFrequently: true })
  ctxO.drawImage(o, 0, 0)
  const od = ctxO.getImageData(0, 0, w, h).data

  const out = new Uint8ClampedArray(od.length)
  for (let i = 0; i < od.length; i += 4) {
    const grayVal = gd[i] // posterize 后 R=G=B
    const origGray = 0.299 * od[i] + 0.587 * od[i + 1] + 0.114 * od[i + 2]
    const k = origGray > 1 ? Math.min(2, grayVal / origGray) : 1
    out[i] = od[i] * k
    out[i + 1] = od[i + 1] * k
    out[i + 2] = od[i + 2] * k
    out[i + 3] = od[i + 3]
  }

  ctxO.putImageData(new ImageData(out, w, h), 0, 0)
  return bareB64(co.toDataURL('image/png'))
}

async function run() {
  const n = Math.max(2, Math.min(8, Math.round(levels.value)))
  const r = await im.run((png) => api.effects.posterize(png, n), '明暗分阶')
  if (!r) return
  grayPng.value = r.png

  if (keepHue.value) {
    try {
      previewPng.value = await colorize(r.png, im.image.value.png)
    } catch (e) {
      previewPng.value = r.png
      toast('保留色相失败：' + e, 3000)
    }
  } else {
    previewPng.value = r.png
  }

  im.setResult({ ...r, png: previewPng.value })

  // 明度分布始终基于原图
  try {
    hist.value = await api.effects.imageHistogram(bareB64(im.image.value.png))
  } catch (e) {
    hist.value = null
    toast('明度分布读取失败：' + e, 3000)
  }
}

/** 勾选/取消「保留色相」时即时切换，无需重新调用后端 */
async function reapply() {
  if (!grayPng.value) return
  if (keepHue.value) {
    try {
      previewPng.value = await colorize(grayPng.value, im.image.value.png)
    } catch (e) {
      toast(String(e), 3000)
      previewPng.value = grayPng.value
    }
  } else {
    previewPng.value = grayPng.value
  }
  if (im.result.value) im.setResult({ ...im.result.value, png: previewPng.value })
}

/** 保存：优先存当前预览（彩色分阶） */
async function saveOut() {
  if (!previewPng.value) {
    toast('还没有可保存的图片')
    return
  }
  const path = await pickSave('posterize.png', 'png', 'PNG')
  if (!path) return
  try {
    await api.image.exportImage(bareB64(previewPng.value), path)
    toast('已保存到 ' + path, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3500)
  }
}

/** 换图：清掉结果与直方图 */
function clearImage() {
  im.clear()
  grayPng.value = ''
  previewPng.value = ''
  hist.value = null
}

const maxBucket = computed(() => {
  if (!hist.value?.buckets?.length) return 1
  return Math.max(1, ...hist.value.buckets)
})

function barPct(v) {
  return Math.max(0.5, (v / maxBucket.value) * 100) + '%'
}

const steps = computed(() => (hist.value?.buckets || []).length)
</script>

<template>
  <Page title="明暗重构" sub="把画面压成 N 阶明度，检查结构是否还立得住">
    <template #head>
      <div class="row" style="margin: 6px 0 12px">
        <span class="spacer"></span>
        <button class="btn" :disabled="!hasResult" @click="saveOut">⬇ 导出 PNG</button>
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
          <span class="muted" style="width: 42px">阶数</span>
          <input v-model.number="levels" class="slider grow" type="range" min="2" max="8" step="1" />
          <span class="value-chip mono">{{ levels }}</span>
        </div>
        <label class="check" style="margin-top: 12px">
          <input v-model="keepHue" type="checkbox" @change="reapply" />
          保留色相（彩色分阶：明度分档，色相不变）
        </label>
        <div class="row-wrap" style="margin-top: 14px">
          <button class="btn btn-primary" :disabled="im.busy.value || !im.hasImage.value" @click="run">
            {{ im.busy.value ? '处理中…' : '运行' }}
          </button>
          <span class="muted">阶数越少，明暗关系越清晰</span>
        </div>
      </div>
    </div>

    <div v-if="!hasResult" class="empty" style="margin-top: 14px">
      <div class="big">⚫</div>
      <div>载入图片后点「运行」，看明暗被压成 N 阶后的效果</div>
    </div>

    <div v-else class="card" style="margin-top: 14px">
      <div class="card-title">
        🔍 前后对比
        <span class="muted" style="font-weight: 400">{{ levels }} 阶 · {{ keepHue ? '彩色分阶' : '灰阶' }}</span>
      </div>
      <ImagePane
        :before="im.image.value.png"
        :after="previewPng || im.result.value?.png"
        before-label="原图"
        :after-label="keepHue ? '彩色分阶' : '灰阶分阶'"
      />
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">📊 明度分布</div>
      <div v-if="hist && hist.buckets?.length" class="hist">
        <div v-for="(v, i) in hist.buckets" :key="i" class="hist-row">
          <span class="hist-label mono">{{ hist.labels[i] }}</span>
          <div class="hist-bar">
            <i :style="{ width: barPct(v) }"></i>
          </div>
          <span class="hist-num mono">{{ v }}</span>
        </div>
        <div class="muted" style="margin-top: 8px">合计 {{ hist.total }} 个不透明像素，共 {{ steps }} 档。</div>
      </div>
      <div v-else class="muted">运行后显示明度直方图。</div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">💡 明暗分阶的意义</div>
      <p class="muted" style="margin: 0; line-height: 1.7">
        把画面压成少数几个明度台阶，是检查「结构是否清楚」最快的方法：
        眯眼看小图时，观众真正辨认的是明暗块面，而不是细节。若压到 3~4 阶后主体仍然突出、
        前景与背景仍能分开，说明明暗关系是成立的；反之就说明画面靠颜色和细节在硬撑，
        缩小或远看会糊成一片。像素画尤其如此——低分辨率下，明度分阶就是画面的骨架。
      </p>
    </div>
  </Page>
</template>

<style scoped>
.hist {
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.hist-row {
  display: flex;
  align-items: center;
  gap: 8px;
}
.hist-label {
  width: 28px;
  font-size: 0.85em;
  color: var(--text-dim);
  text-align: right;
}
.hist-bar {
  flex: 1;
  height: 8px;
  border-radius: 4px;
  background: var(--border-soft);
  overflow: hidden;
}
.hist-bar > i {
  display: block;
  height: 100%;
  background: var(--accent);
  border-radius: 4px;
  transition: width 0.25s;
}
.hist-num {
  width: 58px;
  font-size: 0.85em;
  color: var(--text-2);
  text-align: right;
}
</style>
