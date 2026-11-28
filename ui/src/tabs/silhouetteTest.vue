<script setup>
/**
 * 剪影测试 —— 对齐 Qt 版 SilhouetteTestTab。
 * 把图刷成纯黑剪影，再用 canvas 读像素做一次「可读性」体检：
 * 前景占比（剪影够不够大）+ 边界复杂度（轮廓碎不碎）。
 */
import { ref, watch, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { useImage } from '../lib/useImage'
import { dataUrl, pct } from '../lib/util'

const im = useImage()
/** 后端的剪影色是必填参数，这里固定纯黑 */
const SIL = '#000000'

const stats = ref(null) // { ratio, edgeRatio, total, fg, edge }
const analyzing = ref(false)

function loadImg(src) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = reject
    img.src = src
  })
}

/** 读剪影的 alpha 通道：算前景占比与边界复杂度 */
async function analyze() {
  const res = im.result.value
  if (!res?.png) {
    stats.value = null
    return
  }
  analyzing.value = true
  try {
    const img = await loadImg(dataUrl(res.png))
    const w = img.naturalWidth || res.width
    const h = img.naturalHeight || res.height
    const cv = document.createElement('canvas')
    cv.width = w
    cv.height = h
    const ctx = cv.getContext('2d', { willReadFrequently: true })
    ctx.drawImage(img, 0, 0)
    const px = ctx.getImageData(0, 0, w, h).data

    const total = w * h
    let fg = 0
    let edge = 0
    const on = (x, y) => px[(y * w + x) * 4 + 3] >= 128

    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        if (!on(x, y)) continue
        fg++
        // 4 邻域里只要有一个是背景（或越界）就算交界像素
        const bg =
          x === 0 ||
          y === 0 ||
          x === w - 1 ||
          y === h - 1 ||
          !on(x - 1, y) ||
          !on(x + 1, y) ||
          !on(x, y - 1) ||
          !on(x, y + 1)
        if (bg) edge++
      }
    }

    const ratio = total ? fg / total : 0
    const edgeRatio = fg ? edge / fg : 0
    stats.value = { ratio, edgeRatio, total, fg, edge, w, h }
  } catch (e) {
    console.warn('剪影分析失败', e)
    stats.value = null
  } finally {
    analyzing.value = false
  }
}

/** 一句中文评价 */
const verdict = computed(() => {
  const s = stats.value
  if (!s) return null
  if (s.ratio < 0.12) {
    return { level: 'warn', text: '剪影太小，主体不够明确' }
  }
  if (s.edgeRatio > 0.6) {
    return { level: 'warn', text: '边缘太碎，剪影轮廓需要简化' }
  }
  return { level: 'ok', text: '剪影清晰，形体可读性好' }
})

async function run() {
  const r = await im.run((png) => api.effects.makeSilhouette(png, SIL), '生成剪影')
  if (r) await analyze()
}

watch(() => im.result.value, () => analyze())
</script>

<template>
  <Page title="剪影测试" sub="去掉颜色与细节，只看形体能不能被认出来">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">👤 原图 / 剪影</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="im.set" />
        <ImagePane
          v-else
          :before="im.image.value.png"
          :after="im.result.value ? im.result.value.png : ''"
          :before-meta="`${im.image.value.width}×${im.image.value.height}`"
          :after-meta="im.result.value ? `${im.result.value.width}×${im.result.value.height}` : ''"
          before-label="原图"
          after-label="剪影"
        />
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">操作</div>
          <button class="btn btn-primary btn-block" :disabled="im.busy.value || !im.hasImage.value" @click="run">
            {{ im.busy.value ? '生成中…' : '生成纯黑剪影' }}
          </button>
          <div class="row" style="margin-top: 10px">
            <button class="btn" :disabled="!im.result.value" @click="im.saveAs('silhouette.png')">保存剪影</button>
            <button class="btn btn-ghost" @click="im.clear()">换一张</button>
          </div>
        </div>

        <div class="card">
          <div class="card-title">📊 剪影可读性评分</div>
          <div v-if="!stats" class="empty">
            <span class="big">👤</span>
            <span>{{ analyzing ? '正在读像素…' : '生成剪影后这里会给出体检结果' }}</span>
          </div>
          <template v-else>
            <div class="kv">
              <span>画面尺寸</span>
              <span class="mono">{{ stats.w }} × {{ stats.h }}</span>
            </div>
            <div class="kv">
              <span>前景像素</span>
              <span class="mono">{{ stats.fg }} / {{ stats.total }}</span>
            </div>
            <div class="kv">
              <span>前景占比</span>
              <span class="mono">{{ pct(stats.ratio) }}</span>
            </div>
            <div class="progress" style="margin: 6px 0 10px">
              <i :style="{ width: Math.min(100, stats.ratio * 100) + '%' }"></i>
            </div>
            <div class="kv">
              <span>边界复杂度</span>
              <span class="mono">{{ stats.edgeRatio.toFixed(2) }}</span>
            </div>
            <div class="kv">
              <span>交界像素</span>
              <span class="mono">{{ stats.edge }}</span>
            </div>
            <div class="progress" style="margin: 6px 0 10px">
              <i :style="{ width: Math.min(100, stats.edgeRatio * 100) + '%' }"></i>
            </div>
            <div class="row" style="margin-top: 4px">
              <span class="badge" :class="{ 'badge-accent': verdict.level === 'ok' }">
                {{ verdict.level === 'ok' ? '可读' : '待改进' }}
              </span>
              <span style="font-weight: 600">{{ verdict.text }}</span>
            </div>
            <p class="muted" style="margin: 8px 0 0">
              占比低于 12% 说明主体在画面里太小；边界复杂度大于 0.6 说明轮廓锯齿太多，先简化外形再上色。
            </p>
          </template>
        </div>
      </div>
    </div>

    <div v-if="!im.hasImage.value" class="card" style="margin-top: 14px">
      <div class="empty">
        <span class="big">🖼</span>
        <span>拖入一张主体明确的图，再点「生成纯黑剪影」</span>
      </div>
    </div>
  </Page>
</template>
