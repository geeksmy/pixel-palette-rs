<script setup>
/**
 * 人体比例 —— 对齐 Qt 版 BodyProportionTab。
 * 纯计算 + canvas 示意：按头身比把总高拆成「头 / 躯干 / 腿」三段，
 * 画成彩色分段块，并算出每段折合多少像素格。
 */
import { ref, computed, watch, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'
import { toast } from '../lib/state'

const ratio = ref(6) // 头身比 3~9
const total = ref(64) // 总高度 px 32~256
const canvas = ref(null)

/** 分段比例：1 头 + 躯干 + 腿。躯干与腿按常见美术比例分配剩余身高 */
const segs = computed(() => {
  const n = ratio.value
  const head = 1 / n
  // 头身比小（Q 版）腿短、躯干占比大；写实比例腿更长
  const legShare = Math.min(0.72, Math.max(0.42, 0.40 + (n - 3) * 0.055))
  const body = 1 - head
  const leg = body * legShare
  const torso = body - leg
  return [
    { key: 'head', name: '头', frac: head, note: `1/${n}` },
    { key: 'torso', name: '躯干', frac: torso, note: '肩到胯' },
    { key: 'leg', name: '腿', frac: leg, note: '胯到脚' }
  ]
})

/** 一个网格块的边长（px） */
const CELL = 8

/** 各段像素高度（整数；头、躯干先取整，剩下的全给腿，保证总和严格等于总高） */
const rows = computed(() => {
  const T = total.value
  const [head, torso] = segs.value
  const hp = Math.max(1, Math.round(head.frac * T))
  const tp = Math.max(1, Math.round(torso.frac * T))
  const lp = Math.max(1, T - hp - tp)
  const px = { head: hp, torso: tp, leg: lp }
  return segs.value.map((s) => ({
    ...s,
    px: px[s.key],
    // 每段折合多少「8px 格」，方便换算成一格一格地画
    cells: Math.round((px[s.key] / CELL) * 10) / 10
  }))
})

const SEG_COLORS = {
  head: 'var(--accent)',
  torso: 'var(--text-2)',
  leg: 'var(--border)'
}

function readVar(name, fallback) {
  const v = getComputedStyle(document.documentElement).getPropertyValue(name).trim()
  return v || fallback
}

/** 画示意图：底部对齐，从下往上依次是腿、躯干、头 */
async function draw() {
  await nextTick()
  const c = canvas.value
  if (!c) return
  const H = 300
  const W = 170
  c.width = W
  c.height = H
  const ctx = c.getContext('2d')
  ctx.clearRect(0, 0, W, H)

  const T = total.value
  const pad = 18
  const drawH = H - pad * 2
  const scale = drawH / T // 1 px 身高 → 多少画布像素
  const cx = W / 2
  // 躯干宽度按头身比收窄：Q 版更敦实
  const headW = Math.max(18, Math.min(56, drawH / ratio.value * 1.5))
  const bodyW = headW * (ratio.value <= 4 ? 1.15 : 0.95)

  const accent = readVar('--accent', '#ff8c00')
  const text2 = readVar('--text-2', '#555')
  const border = readVar('--border', '#d0d0d0')
  const dim = readVar('--text-dim', '#999')
  const colors = { head: accent, torso: text2, leg: border }

  let y = H - pad // 从脚底往上画
  const order = ['leg', 'torso', 'head']
  for (const key of order) {
    const s = rows.value.find((r) => r.key === key)
    const h = Math.max(2, s.px * scale)
    const w = key === 'head' ? headW : bodyW
    y -= h
    ctx.fillStyle = colors[key]
    ctx.globalAlpha = key === 'head' ? 1 : key === 'torso' ? 0.75 : 0.9
    // 圆角方块，看着更像像素小人
    const r = Math.min(4, w / 6, h / 6)
    roundRect(ctx, cx - w / 2, y, w, h, r)
    ctx.fill()
    ctx.globalAlpha = 1

    // 段落标注
    ctx.fillStyle = dim
    ctx.font = '11px sans-serif'
    ctx.textAlign = 'left'
    const label = key === 'head' ? `头 1/${ratio.value}` : key === 'torso' ? '躯干' : '腿'
    ctx.fillText(label, cx + bodyW / 2 + 8, y + h / 2 + 4)
    // 高度数值
    ctx.textAlign = 'right'
    ctx.fillText(s.px + 'px', cx - bodyW / 2 - 8, y + h / 2 + 4)
  }
  ctx.textAlign = 'left'

  // 左侧总高标注
  ctx.strokeStyle = dim
  ctx.setLineDash([3, 3])
  ctx.beginPath()
  ctx.moveTo(pad - 4, pad)
  ctx.lineTo(pad - 4, H - pad)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.fillStyle = dim
  ctx.font = '10px sans-serif'
  ctx.save()
  ctx.translate(10, H / 2)
  ctx.rotate(-Math.PI / 2)
  ctx.textAlign = 'center'
  ctx.fillText(`${T}px`, 0, 0)
  ctx.restore()
}

function roundRect(ctx, x, y, w, h, r) {
  ctx.beginPath()
  ctx.moveTo(x + r, y)
  ctx.arcTo(x + w, y, x + w, y + h, r)
  ctx.arcTo(x + w, y + h, x, y + h, r)
  ctx.arcTo(x, y + h, x, y, r)
  ctx.arcTo(x, y, x + w, y, r)
  ctx.closePath()
}

watch([ratio, total], draw)
onMounted(draw)

/** 发送到尺寸计算器 */
function sendToDim() {
  try {
    sessionStorage.setItem(
      'pp.dim.proportion',
      JSON.stringify({ headBodyRatio: ratio.value, totalHeight: total.value })
    )
    toast(`已发送：${ratio.value} 头身 / 总高 ${total.value}px`)
  } catch (e) {
    toast('写入失败：' + e, 3000)
  }
}
</script>

<template>
  <Page title="人体比例" sub="先定头身比，再按格数分配头、躯干、腿，起稿不再凭感觉">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🧍 比例示意</div>
        <div class="canvas-wrap">
          <canvas ref="canvas" class="figure"></canvas>
        </div>
        <div class="row" style="margin-top: 12px">
          <span class="muted" style="width: 58px">头身比</span>
          <input v-model.number="ratio" class="slider grow" type="range" min="3" max="9" step="1" />
          <span class="value-chip mono">{{ ratio }} 头身</span>
        </div>
        <div class="row" style="margin-top: 10px">
          <span class="muted" style="width: 58px">总高度</span>
          <input v-model.number="total" class="slider grow" type="range" min="32" max="256" step="8" />
          <span class="value-chip mono">{{ total }}px</span>
        </div>
        <p class="muted" style="margin: 10px 0 0">
          像素画里 3~4 头身是 Q 版，6~8 头身偏写实；总高度建议取 8 的倍数，缩放时不会出现半格。
        </p>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">分段像素高度</div>
          <p class="muted" style="margin: 0 0 8px">按 8px 一格折算，起稿时可以直接数格子</p>
          <div v-for="r in rows" :key="r.key" class="kv">
            <span>
              <span class="seg-dot" :style="{ background: SEG_COLORS[r.key] }"></span>
              {{ r.name }}
              <span class="muted" style="margin-left: 4px">{{ r.note }}</span>
            </span>
            <span class="mono">{{ r.px }} px · ≈ {{ r.cells }} 格</span>
          </div>
          <div class="hsep"></div>
          <div class="kv">
            <span>合计</span>
            <span class="mono">{{ rows.reduce((a, b) => a + b.px, 0) }} px</span>
          </div>
          <div class="kv">
            <span>比例</span>
            <span class="mono">{{ ratio }} 头身 · {{ total }}px</span>
          </div>
        </div>

        <div class="card">
          <div class="card-title">下一步</div>
          <button class="btn btn-primary btn-block" @click="sendToDim">发送到尺寸计算器</button>
          <p class="muted" style="margin: 10px 0 0">
            会把 <span class="mono">{ headBodyRatio, totalHeight }</span> 写进
            <span class="mono">pp.dim.proportion</span>，供尺寸计算页读取。
          </p>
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
  background: var(--bg-alt);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
  padding: 8px;
}
.figure {
  display: block;
  max-width: 100%;
}
.seg-dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: 2px;
  margin-right: 5px;
  vertical-align: 1px;
  border: 1px solid var(--border-soft);
}
</style>
