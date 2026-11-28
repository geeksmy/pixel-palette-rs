<script setup>
/**
 * 对称检查 —— 对齐 Qt 版 SymmetryCheckTab。
 * 后端逐像素比对镜像相似度（0~100），这里再用 canvas 把两条中线
 * 画到原图上，肉眼复核「哪里没对上」。
 */
import { ref, watch, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { dataUrl, bareB64 } from '../lib/util'

const im = useImage()
const report = ref(null)
const searching = ref(false)
const canvas = ref(null)

/** best 后端返回中文（「左右对称」/「上下对称」），这里统一成展示文案 */
const bestText = (b) => {
  const s = String(b || '')
  if (s === 'horizontal' || s.includes('左右')) return '左右对称'
  if (s === 'vertical' || s.includes('上下')) return '上下对称'
  if (s === 'both') return '双向对称'
  if (s === 'none') return '无明显对称'
  return s || '—'
}

function loadImg(src) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = reject
    img.src = src
  })
}

/** 把原图画上垂直中线（左右对称轴）与水平中线（上下对称轴） */
async function drawGuides() {
  const img0 = im.image.value
  if (!img0?.png) return
  await nextTick()
  const c = canvas.value
  if (!c) return
  try {
    const img = await loadImg(dataUrl(img0.png))
    const w = img.naturalWidth || img0.width
    const h = img.naturalHeight || img0.height
    // 大图降采样显示，避免 canvas 太占内存
    const maxW = 520
    const k = w > maxW ? maxW / w : 1
    const dw = Math.round(w * k)
    const dh = Math.round(h * k)
    c.width = dw
    c.height = dh
    const ctx = c.getContext('2d')
    ctx.clearRect(0, 0, dw, dh)
    ctx.imageSmoothingEnabled = false
    ctx.drawImage(img, 0, 0, dw, dh)

    // 用强调色画虚线中线（颜色取当前主题的 accent）
    const accent = getComputedStyle(document.documentElement).getPropertyValue('--accent').trim() || '#ff8c00'
    ctx.save()
    ctx.strokeStyle = accent
    ctx.lineWidth = Math.max(1, Math.round(dw / 260))
    ctx.setLineDash([5, 4])
    // 垂直中线 = 左右对称轴
    ctx.beginPath()
    ctx.moveTo(dw / 2, 0)
    ctx.lineTo(dw / 2, dh)
    ctx.stroke()
    // 水平中线 = 上下对称轴
    ctx.beginPath()
    ctx.moveTo(0, dh / 2)
    ctx.lineTo(dw, dh / 2)
    ctx.stroke()
    ctx.restore()

    // 轴线端点标注
    ctx.fillStyle = accent
    ctx.font = `${Math.max(10, Math.round(dw / 44))}px sans-serif`
    ctx.fillText('左右轴', dw / 2 + 4, 14)
    ctx.fillText('上下轴', 4, dh / 2 - 4)
  } catch (e) {
    console.warn('画参考线失败', e)
  }
}

async function run() {
  searching.value = true
  try {
    report.value = await api.ops.symmetryCheck(bareB64(im.image.value.png))
  } catch (e) {
    report.value = null
    toast('检查失败：' + e, 3500)
  } finally {
    searching.value = false
  }
}

async function onLoaded(img) {
  im.set(img)
  report.value = null
  await drawGuides()
}

watch(() => im.image.value, () => drawGuides())
onMounted(() => drawGuides())
</script>

<template>
  <Page title="对称检查" sub="数值看相似度，参考线看具体哪里没对上">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🪞 原图 + 对称轴</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <div class="checker guide-box">
            <canvas ref="canvas" class="pixelated guide-canvas"></canvas>
          </div>
          <div class="row" style="margin-top: 10px">
            <span class="muted">{{ im.image.value.width }} × {{ im.image.value.height }}</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="im.clear()">换一张</button>
          </div>
        </template>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">相似度</div>
          <div v-if="!report" class="empty">
            <span class="big">🪞</span>
            <span>{{ searching ? '检查中…' : '选一张图后点「开始检查」' }}</span>
          </div>
          <template v-else>
            <div class="row">
              <span class="muted" style="width: 58px">左右</span>
              <div class="progress grow"><i :style="{ width: report.horizontal + '%' }"></i></div>
              <span class="value-chip mono">{{ Number(report.horizontal).toFixed(1) }}%</span>
            </div>
            <div class="row" style="margin-top: 10px">
              <span class="muted" style="width: 58px">上下</span>
              <div class="progress grow"><i :style="{ width: report.vertical + '%' }"></i></div>
              <span class="value-chip mono">{{ Number(report.vertical).toFixed(1) }}%</span>
            </div>
            <div class="row" style="margin-top: 14px">
              <span class="badge badge-accent">{{ bestText(report.best) }}</span>
              <span class="muted">{{ report.note }}</span>
            </div>
          </template>
        </div>

        <div class="card">
          <div class="card-title">操作</div>
          <button
            class="btn btn-primary btn-block"
            :disabled="!im.hasImage.value || searching"
            @click="run"
          >
            {{ searching ? '检查中…' : '开始检查' }}
          </button>
          <p class="muted" style="margin: 10px 0 0">
            虚线是左右与上下对称轴；相似度 95% 以上基本可以直接镜像复用。
          </p>
        </div>
      </div>
    </div>

    <div v-if="!im.hasImage.value" class="card" style="margin-top: 14px">
      <div class="empty">
        <span class="big">🖼</span>
        <span>拖入一张图，先看参考线，再点「开始检查」</span>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.guide-box {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 240px;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  padding: 8px;
  overflow: hidden;
}
.guide-canvas {
  max-width: 100%;
  max-height: 420px;
  object-fit: contain;
  display: block;
}
</style>
