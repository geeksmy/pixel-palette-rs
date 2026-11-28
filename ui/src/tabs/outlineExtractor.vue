<script setup>
/**
 * 轮廓提取 —— 对齐 Qt 版 OutlineExtractorTab。
 * 后端用 8 邻域算法抠出描边（黑线 + 透明底），这里再把描边
 * 按选定颜色重新上色后叠回原图，方便直接看上线效果。
 */
import { ref, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { dataUrl, bareB64, pickSave } from '../lib/util'

const im = useImage()
/** 叠加时描边像素的 alpha 门限：后端 extract_outline 不接受阈值参数，这里只用于合成 */
const threshold = ref(50)
const outlineColor = ref('#E53935')
const overlay = ref('')
const building = ref(false)

let buildSeq = 0

function loadImg(src) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = reject
    img.src = src
  })
}

function hexRgb(hex) {
  const h = String(hex || '').replace('#', '')
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16) || 0)
}

/** 用 canvas 把描边重上色并压到原图上 */
async function buildOverlay() {
  const res = im.result.value
  const src = im.image.value
  if (!res?.png || !src?.png) return
  const token = ++buildSeq
  building.value = true
  try {
    const [orig, line] = await Promise.all([loadImg(dataUrl(src.png)), loadImg(dataUrl(res.png))])
    const W = orig.naturalWidth || src.width
    const H = orig.naturalHeight || src.height

    // 先把描边图重上色（非透明像素 → 选定颜色）
    const tmp = document.createElement('canvas')
    tmp.width = line.naturalWidth || W
    tmp.height = line.naturalHeight || H
    const tctx = tmp.getContext('2d')
    tctx.drawImage(line, 0, 0)
    const data = tctx.getImageData(0, 0, tmp.width, tmp.height)
    const [r, g, b] = hexRgb(outlineColor.value)
    const cut = (threshold.value / 100) * 255
    const px = data.data
    for (let i = 0; i < px.length; i += 4) {
      if (px[i + 3] > 0 && px[i + 3] >= cut) {
        px[i] = r
        px[i + 1] = g
        px[i + 2] = b
        px[i + 3] = 255
      } else {
        px[i + 3] = 0
      }
    }
    tctx.putImageData(data, 0, 0)

    // 再叠到原图上
    const out = document.createElement('canvas')
    out.width = W
    out.height = H
    const octx = out.getContext('2d')
    octx.drawImage(orig, 0, 0, W, H)
    octx.drawImage(tmp, 0, 0, W, H)
    if (token === buildSeq) overlay.value = out.toDataURL('image/png')
  } catch (e) {
    console.warn('轮廓叠加失败', e)
  } finally {
    if (token === buildSeq) building.value = false
  }
}

async function run() {
  const r = await im.run((png) => api.effects.extractOutline(png), '轮廓提取')
  if (r) await buildOverlay()
}

watch([() => im.result.value, threshold, outlineColor], () => {
  if (im.result.value) buildOverlay()
})

// 换图 / 清空时把上一张的叠加结果一起丢掉
watch(
  () => im.image.value,
  (v) => {
    if (!v) {
      overlay.value = ''
      buildSeq++
    }
  }
)

async function saveOverlay() {
  if (!overlay.value) {
    toast('还没有叠加图')
    return
  }
  const p = await pickSave('outline-overlay.png')
  if (!p) return
  try {
    await api.app.savePngB64(bareB64(overlay.value), p)
    toast('已保存到 ' + p, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3500)
  }
}

onMounted(() => {
  if (im.result.value) buildOverlay()
})
</script>

<template>
  <Page title="轮廓提取" sub="抠出描边、换个颜色压回原图，检查上线后的轮廓是否清楚">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖊 原图与轮廓</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="im.set" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :after="im.result.value ? im.result.value.png : ''"
            :before-meta="`${im.image.value.width}×${im.image.value.height}`"
            :after-meta="im.result.value ? `${im.result.value.width}×${im.result.value.height} · ${im.result.value.colors} 色` : ''"
            before-label="原图"
            after-label="轮廓"
          />
          <div class="row" style="margin-top: 10px">
            <button class="btn btn-sm btn-ghost" @click="im.clear()">换一张</button>
          </div>
        </template>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">参数</div>
          <div class="row">
            <span class="muted" style="width: 42px">阈值</span>
            <input v-model.number="threshold" class="slider grow" type="range" min="0" max="100" step="1" />
            <span class="value-chip mono">{{ threshold }}</span>
          </div>
          <p class="muted" style="margin: 6px 0 12px">
            后端轮廓提取阈值固定（不透明 <i>&lt;</i> 128 视为背景）；此滑块只控制叠加时描边像素的取舍。
          </p>
          <div class="row">
            <ColorField v-model="outlineColor" label="轮廓颜色" />
          </div>
          <div class="row" style="margin-top: 14px">
            <button class="btn btn-primary" :disabled="im.busy.value || !im.hasImage.value" @click="run">
              {{ im.busy.value ? '提取中…' : '提取轮廓' }}
            </button>
            <button class="btn" :disabled="!im.result.value" @click="im.saveAs('outline.png')">保存轮廓图</button>
          </div>
        </div>

        <div class="card">
          <div class="card-title">🎨 上色叠加</div>
          <div v-if="!overlay" class="empty">
            <span class="big">🖊</span>
            <span>提取轮廓后，这里会显示带颜色的叠加效果</span>
          </div>
          <template v-else>
            <div class="checker overlay-box" :style="{ maxHeight: '300px' }">
              <img :src="overlay" class="pixelated" alt="" />
            </div>
            <div class="row" style="margin-top: 10px">
              <button class="btn btn-sm" @click="saveOverlay">保存叠加图</button>
              <span v-if="building" class="muted">合成中…</span>
            </div>
          </template>
        </div>
      </div>
    </div>

    <div v-if="!im.hasImage.value" class="card" style="margin-top: 14px">
      <div class="empty">
        <span class="big">🖼</span>
        <span>先拖入一张带透明背景的 PNG，再点「提取轮廓」</span>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.overlay-box {
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background-color: var(--preview-bg);
  padding: 8px;
  overflow: hidden;
}
.overlay-box img {
  max-width: 100%;
  max-height: 284px;
  object-fit: contain;
  display: block;
}
</style>
