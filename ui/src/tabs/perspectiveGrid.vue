<script setup>
/**
 * 📐 透视网格 —— 一点/两点/三点透视辅助线与等距网格，可叠加到参考图上。
 */
import { ref, computed, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import { dataUrl, bareB64, pickSave } from '../lib/util'
import { toast } from '../lib/state'
import api from '../lib/api'

const mode = ref('one') // one / two / three / iso
const horizon = ref(50) // 0-100 (%) 地平线位置
const vpSpread = ref(30) // 两点/三点透视消失点间距 (%) 
const gridStep = ref(48)
const showCube = ref(true)
const lineColor = ref('#FF4081')
const lineAlpha = ref(55)
const bg = ref(null) // 参考图
const canvasEl = ref(null)

const W = 720
const H = 480

function draw() {
  const c = canvasEl.value
  if (!c) return
  c.width = W
  c.height = H
  const ctx = c.getContext('2d')

  // 底图
  ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue('--preview-bg').trim() || '#f0f0f0'
  ctx.fillRect(0, 0, W, H)
  if (bg.value?.png) {
    const im = new Image()
    im.onload = () => {
      ctx.imageSmoothingEnabled = false
      const s = Math.min(W / im.width, H / im.height)
      const w = im.width * s
      const h = im.height * s
      ctx.drawImage(im, (W - w) / 2, (H - h) / 2, w, h)
      stroke(ctx)
    }
    im.src = 'data:image/png;base64,' + bareB64(bg.value.png)
  } else {
    stroke(ctx)
  }
}

function stroke(ctx) {
  const hy = (horizon.value / 100) * H
  ctx.save()
  ctx.strokeStyle = lineColor.value
  ctx.globalAlpha = lineAlpha.value / 100
  ctx.lineWidth = 1

  // 地平线
  ctx.beginPath()
  ctx.moveTo(0, hy)
  ctx.lineTo(W, hy)
  ctx.stroke()

  const spread = (vpSpread.value / 100) * W

  if (mode.value === 'one') {
    const vx = W / 2
    // 从消失点发散的线
    for (let i = 0; i <= 12; i++) {
      const x = (i / 12) * W
      ctx.beginPath()
      ctx.moveTo(vx, hy)
      ctx.lineTo(x, H)
      ctx.stroke()
      ctx.beginPath()
      ctx.moveTo(vx, hy)
      ctx.lineTo(x, 0)
      ctx.stroke()
    }
    dot(ctx, vx, hy)
    if (showCube.value) cube1(ctx, vx, hy)
  } else if (mode.value === 'two') {
    const lx = W / 2 - spread
    const rx = W / 2 + spread
    for (let i = 0; i <= 10; i++) {
      const y = (i / 10) * H
      ctx.beginPath()
      ctx.moveTo(lx, hy)
      ctx.lineTo(W, y)
      ctx.stroke()
      ctx.beginPath()
      ctx.moveTo(rx, hy)
      ctx.lineTo(0, y)
      ctx.stroke()
    }
    // 垂直棱
    for (let i = 1; i < 8; i++) {
      const x = (i / 8) * W
      ctx.beginPath()
      ctx.moveTo(x, 0)
      ctx.lineTo(x, H)
      ctx.stroke()
    }
    dot(ctx, lx, hy)
    dot(ctx, rx, hy)
    if (showCube.value) cube2(ctx, lx, rx, hy)
  } else if (mode.value === 'three') {
    const lx = W / 2 - spread
    const rx = W / 2 + spread
    const vy = hy + H * 0.45
    for (let i = 0; i <= 10; i++) {
      const y = (i / 10) * H
      ctx.beginPath()
      ctx.moveTo(lx, hy)
      ctx.lineTo(W, y)
      ctx.stroke()
      ctx.beginPath()
      ctx.moveTo(rx, hy)
      ctx.lineTo(0, y)
      ctx.stroke()
    }
    for (let i = 0; i <= 10; i++) {
      const x = (i / 10) * W
      ctx.beginPath()
      ctx.moveTo(W / 2, vy)
      ctx.lineTo(x, 0)
      ctx.stroke()
    }
    dot(ctx, lx, hy)
    dot(ctx, rx, hy)
    dot(ctx, W / 2, vy)
  } else {
    // 等距 2:1 网格
    const step = gridStep.value
    ctx.beginPath()
    for (let x = -H * 2; x < W + H * 2; x += step * 2) {
      ctx.moveTo(x, 0)
      ctx.lineTo(x + H * 2, H * 2)
      ctx.stroke()
      ctx.beginPath()
      ctx.moveTo(x, 0)
      ctx.lineTo(x - H * 2, H * 2)
      ctx.stroke()
    }
  }
  ctx.restore()
}

function dot(ctx, x, y) {
  ctx.save()
  ctx.globalAlpha = 1
  ctx.fillStyle = lineColor.value
  ctx.beginPath()
  ctx.arc(x, y, 4, 0, Math.PI * 2)
  ctx.fill()
  ctx.restore()
}

/** 一点透视立方体（示意） */
function cube1(ctx, vx, hy) {
  ctx.save()
  ctx.globalAlpha = 0.9
  ctx.strokeStyle = lineColor.value
  ctx.lineWidth = 2
  const cx = W * 0.5
  const cy = hy + 90
  const s = 90
  // 前面
  ctx.strokeRect(cx - s / 2, cy - s / 2, s, s)
  // 后面（按到消失点的比例缩小）
  const k = 0.55
  const bx = cx + (vx - cx) * (1 - k)
  const by = cy + (hy - cy) * (1 - k)
  ctx.strokeRect(bx - (s * k) / 2, by - (s * k) / 2, s * k, s * k)
  // 连接线
  const a = [
    [cx - s / 2, cy - s / 2],
    [cx + s / 2, cy - s / 2],
    [cx + s / 2, cy + s / 2],
    [cx - s / 2, cy + s / 2]
  ]
  const b = [
    [bx - (s * k) / 2, by - (s * k) / 2],
    [bx + (s * k) / 2, by - (s * k) / 2],
    [bx + (s * k) / 2, by + (s * k) / 2],
    [bx - (s * k) / 2, by + (s * k) / 2]
  ]
  for (let i = 0; i < 4; i++) {
    ctx.beginPath()
    ctx.moveTo(a[i][0], a[i][1])
    ctx.lineTo(b[i][0], b[i][1])
    ctx.stroke()
  }
  ctx.restore()
}

function cube2(ctx, lx, rx, hy) {
  ctx.save()
  ctx.globalAlpha = 0.9
  ctx.strokeStyle = lineColor.value
  ctx.lineWidth = 2
  const s = 70
  const cx = W / 2
  const cy = hy + 100
  // 左面、右面、上面
  ctx.beginPath()
  ctx.moveTo(cx, cy - s)
  ctx.lineTo(cx + s * 0.9, cy - s * 0.4)
  ctx.lineTo(cx, cy + s * 0.2)
  ctx.lineTo(cx - s * 0.9, cy - s * 0.4)
  ctx.closePath()
  ctx.stroke()
  ctx.beginPath()
  ctx.moveTo(cx - s * 0.9, cy - s * 0.4)
  ctx.lineTo(cx, cy + s * 0.2)
  ctx.lineTo(cx, cy + s * 1.2)
  ctx.lineTo(cx - s * 0.9, cy + s * 0.6)
  ctx.closePath()
  ctx.stroke()
  ctx.beginPath()
  ctx.moveTo(cx + s * 0.9, cy - s * 0.4)
  ctx.lineTo(cx, cy + s * 0.2)
  ctx.lineTo(cx, cy + s * 1.2)
  ctx.lineTo(cx + s * 0.9, cy + s * 0.6)
  ctx.closePath()
  ctx.stroke()
  ctx.restore()
}

watch([mode, horizon, vpSpread, gridStep, showCube, lineColor, lineAlpha, bg], draw, { deep: true })
onMounted(draw)

const tips = computed(() => {
  switch (mode.value) {
    case 'one':
      return '一点透视：正对观看者的面不变形，纵深方向的线都汇到一个消失点。像素画里的走廊、街道常用。'
    case 'two':
      return '两点透视：物体的两个竖直面都有纵深，两条消失点分在左右。最常见的"街角建筑"视角。'
    case 'three':
      return '三点透视：多一个垂直方向的消失点，用于俯视或仰视。像素画里少用，一是形变小，二是像素太少表现不出。'
    default:
      return '等距投影（isometric）：没有消失点，用 2:1 的斜线表示纵深，也就是每向右 2px 向上 1px（约 26.57°）。像素材质的地砖、箱子最常用这种。'
  }
})

async function save() {
  const c = canvasEl.value
  if (!c) return
  const p = await pickSave('perspective.png', 'png', '透视网格')
  if (!p) return
  try {
    await api.image.exportImage(bareB64(c.toDataURL('image/png')), p)
    toast('已保存 ' + p, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3000)
  }
}
</script>

<template>
  <Page title="透视网格" sub="一点 / 两点 / 三点透视与等距网格，可直接叠加到参考图上">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">参数</div>
        <div class="segmented" style="margin-bottom: 12px">
          <button :class="{ active: mode === 'one' }" @click="mode = 'one'">一点</button>
          <button :class="{ active: mode === 'two' }" @click="mode = 'two'">两点</button>
          <button :class="{ active: mode === 'three' }" @click="mode = 'three'">三点</button>
          <button :class="{ active: mode === 'iso' }" @click="mode = 'iso'">等距</button>
        </div>

        <label class="field">
          <span>地平线</span>
          <input v-model.number="horizon" class="slider grow" type="range" min="10" max="90" />
          <b class="mono">{{ horizon }}%</b>
        </label>
        <label v-if="mode !== 'iso'" class="field">
          <span>消失点间距</span>
          <input v-model.number="vpSpread" class="slider grow" type="range" min="5" max="48" />
          <b class="mono">{{ vpSpread }}%</b>
        </label>
        <label v-if="mode === 'iso'" class="field">
          <span>网格间距</span>
          <input v-model.number="gridStep" class="slider grow" type="range" min="16" max="96" step="4" />
          <b class="mono">{{ gridStep }}px</b>
        </label>
        <label class="field">
          <span>线条颜色</span>
          <input v-model="lineColor" type="color" class="color-input" />
          <span class="muted">透明度</span>
          <input v-model.number="lineAlpha" class="slider grow" type="range" min="10" max="100" />
        </label>
        <label class="check">
          <input v-model="showCube" type="checkbox" />
          <span>显示参考立方体</span>
        </label>

        <div class="hsep"></div>
        <ImageDrop v-if="!bg" label="可选：叠一张参考图" :height="120" @loaded="(i) => (bg = i)" />
        <div v-else class="row">
          <img :src="dataUrl(bg.png)" class="thumb pixelated" />
          <span class="muted">{{ bg.width }}×{{ bg.height }}</span>
          <span class="spacer"></span>
          <button class="btn btn-sm" @click="bg = null">移除</button>
        </div>
        <button class="btn btn-primary btn-block" style="margin-top: 12px" @click="save">保存网格 PNG</button>
      </div>

      <div class="card">
        <div class="card-title">预览</div>
        <div class="canvas-wrap">
          <canvas ref="canvasEl" class="canvas"></canvas>
        </div>
        <p class="muted tip">{{ tips }}</p>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 9px;
}
.field > span:first-child {
  width: 76px;
  flex: none;
  color: var(--text-2);
  font-size: 0.9em;
}
.color-input {
  width: 34px;
  height: 26px;
  padding: 0;
  border: 1px solid var(--input-border);
  border-radius: 6px;
  background: var(--input-bg);
}
.canvas-wrap {
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: 8px;
  overflow: auto;
}
.canvas {
  display: block;
  max-width: 100%;
  height: auto;
}
.tip {
  margin: 10px 0 0;
  line-height: 1.7;
}
.thumb {
  height: 44px;
  object-fit: contain;
  border: 1px solid var(--preview-border);
  border-radius: 6px;
}
</style>
