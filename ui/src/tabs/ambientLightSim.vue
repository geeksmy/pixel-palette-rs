<script setup>
/**
 * 环境光（id 21）—— 给整张图叠一层环境光色调。
 *
 * 纯前端 canvas 合成：先把图画到 canvas，再把 globalCompositeOperation 设为
 * multiply / screen / soft-light，用带 alpha 的纯色铺满一层，得到整体染色的预览。
 * 「保存」时按原分辨率重新合成后导出。
 */
import { ref, computed, watch, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { dataUrl, bareB64, pickSave } from '../lib/util'

const im = useImage()

const ambient = ref('#FFB74D') // 默认暖光
const opacity = ref(35) // 0..100
const mode = ref('multiply') // multiply | screen | soft-light

const MODES = [
  { id: 'multiply', name: '正片叠底', hint: '压暗、加浓色调' },
  { id: 'screen', name: '滤色', hint: '提亮、发雾' },
  { id: 'soft-light', name: '柔光', hint: '柔和过渡' }
]

const canvas = ref(null)
const busy = ref(false)
const ready = ref(false)

let sourceImg = null

function loadImg(b64) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = () => reject(new Error('图片解码失败'))
    img.src = dataUrl(b64)
  })
}

/**
 * 合成一版：底图 + 一层 (mode, ambient, alpha) 纯色。
 * @param {number} scale 预览放大倍数
 */
function render(scale = 1) {
  if (!sourceImg) return null
  const w = sourceImg.naturalWidth
  const h = sourceImg.naturalHeight
  if (!w || !h) return null

  const cv = document.createElement('canvas')
  cv.width = Math.max(1, Math.round(w * scale))
  cv.height = Math.max(1, Math.round(h * scale))
  const ctx = cv.getContext('2d')
  ctx.imageSmoothingEnabled = false
  ctx.drawImage(sourceImg, 0, 0, cv.width, cv.height)

  ctx.globalCompositeOperation = mode.value
  ctx.globalAlpha = Math.max(0, Math.min(1, opacity.value / 100))
  ctx.fillStyle = ambient.value
  ctx.fillRect(0, 0, cv.width, cv.height)

  // 复位，避免影响后续调用
  ctx.globalAlpha = 1
  ctx.globalCompositeOperation = 'source-over'
  return cv
}

function paint() {
  if (!ready.value || !sourceImg) return
  const w = sourceImg.naturalWidth
  const h = sourceImg.naturalHeight
  let scale = Math.min(520 / w, 340 / h)
  scale = scale >= 1 ? Math.min(6, Math.floor(scale)) : scale
  if (!isFinite(scale) || scale <= 0) scale = 1

  const cv = render(scale)
  const target = canvas.value
  if (!cv || !target) return
  target.width = cv.width
  target.height = cv.height
  const ctx = target.getContext('2d')
  ctx.imageSmoothingEnabled = false
  ctx.clearRect(0, 0, cv.width, cv.height)
  ctx.drawImage(cv, 0, 0)
}

async function onLoaded(img) {
  im.set(img)
  try {
    sourceImg = await loadImg(img.png)
    ready.value = true
    // canvas 在 v-else 分支里，等 DOM 更新完再画
    await nextTick()
    paint()
  } catch (e) {
    toast('图片解码失败：' + e, 3000)
  }
}

/** 换一张：清空预览与源图 */
function clearImage() {
  im.clear()
  ready.value = false
  sourceImg = null
}

function reset() {
  ambient.value = '#FFB74D'
  opacity.value = 35
  mode.value = 'multiply'
  paint()
}

async function save() {
  if (!ready.value) {
    toast('请先选择一张图片')
    return
  }
  busy.value = true
  try {
    const cv = render(1)
    if (!cv) return
    const b64 = bareB64(cv.toDataURL('image/png'))
    const path = await pickSave('ambient-light.png', 'png', 'PNG')
    if (!path) return
    await api.image.exportImage(b64, path)
    toast('已保存到 ' + path, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

watch([ambient, opacity, mode], paint)

const modeHint = computed(() => MODES.find((m) => m.id === mode.value)?.hint || '')
</script>

<template>
  <Page title="环境光" sub="给整张图叠一层环境色调，统一画面的时间与气氛">
    <template #head>
      <div class="row-wrap" style="margin: 6px 0 12px">
        <button class="btn btn-sm" :disabled="!ready" @click="reset">↺ 重置</button>
        <button class="btn btn-primary" :disabled="!ready || busy" @click="save">
          {{ busy ? '保存中…' : '⬇ 导出 PNG' }}
        </button>
      </div>
    </template>

    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 预览</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <div class="canvas-wrap checker">
            <canvas ref="canvas" class="pixelated"></canvas>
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
        <div class="card-title">🌅 环境光</div>

        <div class="row">
          <ColorField v-model="ambient" label="环境色" />
        </div>

        <div class="row" style="margin-top: 14px">
          <span class="muted" style="width: 56px">不透明度</span>
          <input v-model.number="opacity" class="slider grow" type="range" min="0" max="100" step="1" />
          <span class="value-chip mono">{{ opacity }}%</span>
        </div>

        <div style="margin-top: 14px">
          <div class="muted" style="margin-bottom: 6px">叠加方式</div>
          <div class="segmented">
            <button
              v-for="m in MODES"
              :key="m.id"
              :class="{ active: m.id === mode }"
              @click="mode = m.id"
            >
              {{ m.name }}
            </button>
          </div>
          <div class="muted" style="margin-top: 6px; font-size: 0.88em">{{ modeHint }}</div>
        </div>

        <p class="muted" style="margin: 14px 0 0; line-height: 1.65">
          环境光是画面里「所有物体共同接受的那层光」。它不改变形体的明暗结构，
          只统一色温：黄昏偏橙、夜晚偏蓝、室内钨丝灯偏黄。先铺环境光，再画方向光，
          是像素画里比较省力的顺序。
        </p>
      </div>
    </div>

    <div v-if="!ready" class="empty" style="margin-top: 14px">
      <div class="big">🌅</div>
      <div>拖入一张图，选环境色与叠加方式看效果</div>
    </div>

    <div v-else class="card" style="margin-top: 14px">
      <div class="card-title">💡 光色适用场景</div>
      <div class="scene-grid">
        <div class="scene">
          <span class="scene-dot" style="background: #FFB74D"></span>
          <div>
            <b>暖橙（黄昏 / 室内）</b>
            <div class="muted">日落、烛光、钨丝灯。适合怀旧与温暖题材，浓度别太高。</div>
          </div>
        </div>
        <div class="scene">
          <span class="scene-dot" style="background: #64B5F6"></span>
          <div>
            <b>冷蓝（夜晚 / 月光）</b>
            <div class="muted">夜景、雨夜、月光。用滤色更通透，正片叠底会更沉。</div>
          </div>
        </div>
        <div class="scene">
          <span class="scene-dot" style="background: #A5D6A7"></span>
          <div>
            <b>青绿（森林 / 水下）</b>
            <div class="muted">密林、雾气、水下场景，注意别把肤色也染绿。</div>
          </div>
        </div>
        <div class="scene">
          <span class="scene-dot" style="background: #EF9A9A"></span>
          <div>
            <b>粉红（舞台 / 霓虹）</b>
            <div class="muted">霓虹灯、舞台、赛博题材，适合局部或高光区域。</div>
          </div>
        </div>
      </div>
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
  min-height: 180px;
  overflow: auto;
}
.canvas-wrap canvas {
  display: block;
  max-width: 100%;
}
.scene-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.scene {
  display: flex;
  gap: 8px;
  align-items: flex-start;
  font-size: 0.96em;
  line-height: 1.55;
}
.scene-dot {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 1px solid var(--border);
  margin-top: 3px;
  flex: 0 0 auto;
}
</style>
