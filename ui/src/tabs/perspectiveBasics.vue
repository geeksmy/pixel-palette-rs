<script setup>
/**
 * 透视与形体 —— 纯前端交互教学。
 * 三个 canvas 场景（一点 / 两点 / 三点透视）由 .segmented 切换，
 * 外加一节等距投影：2:1 菱形网格（26.57°）。
 * 画布颜色全部从 CSS 变量里读，保证跟随主题。
 */
import { ref, onMounted, onBeforeUnmount, watch, nextTick } from 'vue'
import Page from '../components/Page.vue'

const mode = ref('one') // one | two | three
const MODES = [
  { id: 'one', name: '一点透视' },
  { id: 'two', name: '两点透视' },
  { id: 'three', name: '三点透视' }
]

const horizon = ref(48) // 地平线高度 0~100（占画布高度百分比）
const vpX = ref(50) // 一点透视的消失点水平位置 0~100
const showLines = ref(true) // 是否显示透视线

const scene = ref(null)
const iso = ref(null)

/** 逻辑画布尺寸（CSS 像素） */
const CW = 720
const CH = 420

/* ---------------------------------------------------------------- 工具 */
const lerp = (a, b, t) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t })

/** 两条直线（各由两点定义）求交点，平行返回 null */
function inter(p1, p2, p3, p4) {
  const d = (p2.x - p1.x) * (p4.y - p3.y) - (p2.y - p1.y) * (p4.x - p3.x)
  if (Math.abs(d) < 1e-6) return null
  const t = ((p3.x - p1.x) * (p4.y - p3.y) - (p3.y - p1.y) * (p4.x - p3.x)) / d
  return { x: p1.x + t * (p2.x - p1.x), y: p1.y + t * (p2.y - p1.y) }
}

function cssVar(name, fallback) {
  const v = getComputedStyle(document.documentElement).getPropertyValue(name).trim()
  return v || fallback
}

/** 把 canvas 设成 dpr 放大的逻辑尺寸，返回已缩放的 ctx（显示尺寸交给 CSS） */
function setupCanvas(el, w, h) {
  const dpr = window.devicePixelRatio || 1
  el.width = Math.round(w * dpr)
  el.height = Math.round(h * dpr)
  const ctx = el.getContext('2d')
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  return ctx
}

/* ---------------------------------------------------------------- 绘制盒体 */
/**
 * 由「最近底角 P0 + 左/右消失点 + 可选第三消失点」搭一个立方体。
 * v3 为空时，竖边严格垂直（两点透视）；否则竖边朝 v3 收敛（三点透视）。
 * 返回三张可见面：左侧面 / 右侧面 / 顶面。
 */
function buildBox(P0, LVP, RVP, V3, a = 0.4, b = 0.4, c = 0.4) {
  const U = lerp(P0, LVP, a) // 沿左消失点方向的最远底角
  const V = lerp(P0, RVP, b) // 沿右消失点方向的最远底角
  const UV = inter(U, RVP, V, LVP) // 最远底角
  if (!UV) return null

  let UW, VW, UVW, W
  if (V3) {
    // 三点透视：竖边全部朝第三消失点收敛
    W = lerp(P0, V3, c)
    UW = inter(U, V3, W, LVP)
    VW = inter(V, V3, W, RVP)
    UVW = UW ? inter(UV, V3, UW, RVP) : null
  } else {
    // 两点透视：竖边保持垂直，只是高度不同（近大远小由透视自然产生）
    const hNear = CH * 0.5
    const hFar = hNear * 0.62
    W = { x: P0.x, y: P0.y - hNear }
    UW = { x: U.x, y: U.y - hFar }
    VW = { x: V.x, y: V.y - hFar }
    UVW = { x: UV.x, y: UV.y - hFar * 0.86 }
  }
  if (!UW || !VW || !UVW) return null
  return [
    [P0, U, UW, W], // 左侧面
    [P0, V, VW, W], // 右侧面
    [W, UW, UVW, VW] // 顶面
  ]
}

function poly(ctx, pts, fill, stroke, lw = 1.4) {
  if (!pts || !pts.length) return
  ctx.beginPath()
  ctx.moveTo(pts[0].x, pts[0].y)
  for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i].x, pts[i].y)
  ctx.closePath()
  if (fill) {
    ctx.fillStyle = fill
    ctx.fill()
  }
  if (stroke) {
    ctx.strokeStyle = stroke
    ctx.lineWidth = lw
    ctx.stroke()
  }
}

/** 从某点向四周散射的透视线（虚线，超出画布自动裁掉） */
function rays(ctx, from, n, color, len = 2000) {
  ctx.save()
  ctx.strokeStyle = color
  ctx.lineWidth = 1
  ctx.setLineDash([5, 5])
  for (let i = 0; i < n; i++) {
    const a = (Math.PI * 2 * i) / n + Math.PI / 12
    ctx.beginPath()
    ctx.moveTo(from.x, from.y)
    ctx.lineTo(from.x + Math.cos(a) * len, from.y + Math.sin(a) * len)
    ctx.stroke()
  }
  ctx.restore()
}

function dot(ctx, p, color, r = 4) {
  ctx.beginPath()
  ctx.arc(p.x, p.y, r, 0, Math.PI * 2)
  ctx.fillStyle = color
  ctx.fill()
}

function label(ctx, text, x, y, color, size = 12) {
  ctx.fillStyle = color
  ctx.font = `${size}px ui-sans-serif, -apple-system, "Segoe UI", sans-serif`
  ctx.fillText(text, x, y)
}

/* ---------------------------------------------------------------- 主场景 */
function drawScene() {
  const el = scene.value
  if (!el) return
  const ctx = setupCanvas(el, CW, CH)

  const cText = cssVar('--text', '#222')
  const cDim = cssVar('--text-dim', '#888')
  const cCard = cssVar('--card', '#fff')
  const cBorder = cssVar('--border-soft', '#ddd')
  const cAccent = cssVar('--accent', '#e07a3f')
  const cBgAlt = cssVar('--bg-alt', '#f3f3f3')

  ctx.clearRect(0, 0, CW, CH)
  ctx.fillStyle = cBgAlt
  ctx.fillRect(0, 0, CW, CH)

  const hz = (CH * horizon.value) / 100

  // 地平线
  ctx.save()
  ctx.strokeStyle = cText
  ctx.lineWidth = 1.6
  ctx.beginPath()
  ctx.moveTo(0, hz)
  ctx.lineTo(CW, hz)
  ctx.stroke()
  ctx.restore()
  label(ctx, '地平线（视平线）', 8, hz - 7, cDim, 11)

  if (mode.value === 'one') {
    /* ---------------- 一点透视 ---------------- */
    const VP = { x: (CW * vpX.value) / 100, y: hz }
    if (showLines.value) rays(ctx, VP, 8, cBorder)

    // 立方体：正面正方形 + 朝消失点收拢的背面
    const fw = 148
    const fh = 148
    const fx = Math.min(Math.max(VP.x - fw / 2, 12), CW - fw - 12)
    // 正方形放在地平线下方；若会出界就往上收
    let fy = hz + 18
    if (fy + fh > CH - 12) fy = CH - 12 - fh
    fy = Math.max(12, fy)

    const front = [
      { x: fx, y: fy },
      { x: fx + fw, y: fy },
      { x: fx + fw, y: fy + fh },
      { x: fx, y: fy + fh }
    ]
    const k = 0.5
    const back = front.map((p) => lerp(p, VP, k))

    poly(ctx, [front[0], back[0], back[1], front[1]], cCard, cAccent, 1.2) // 顶面
    poly(ctx, [front[1], back[1], back[2], front[2]], cCard, cAccent, 1.2) // 右面
    poly(ctx, front, cCard, cAccent, 1.8) // 正面

    ctx.save()
    ctx.setLineDash([4, 4])
    poly(ctx, back, null, cDim, 1)
    ctx.restore()

    dot(ctx, VP, cAccent, 5)
    label(ctx, 'VP 消失点', VP.x + 9, VP.y - 8, cAccent, 12)
    label(ctx, '正面保持原样，所有深度方向的边都指向 VP', 10, CH - 12, cDim, 11)
  } else if (mode.value === 'two') {
    /* ---------------- 两点透视 ---------------- */
    const LVP = { x: CW * 0.08, y: hz }
    const RVP = { x: CW * 0.92, y: hz }

    if (showLines.value) {
      rays(ctx, LVP, 10, cBorder)
      rays(ctx, RVP, 10, cBorder)
    }

    // 最近底角放在地平线下方的中间偏左
    const P0 = { x: CW * 0.5, y: Math.min(hz + 128, CH - 26) }
    const faces = buildBox(P0, LVP, RVP, null, 0.38, 0.38, 0.4)
    if (faces) {
      poly(ctx, faces[0], cCard, cAccent, 1.6)
      poly(ctx, faces[1], cCard, cAccent, 1.6)
      poly(ctx, faces[2], cCard, cAccent, 1.6)
    }

    dot(ctx, LVP, cAccent, 5)
    dot(ctx, RVP, cAccent, 5)
    label(ctx, 'VP 左', LVP.x + 8, LVP.y - 8, cAccent, 12)
    label(ctx, 'VP 右', RVP.x - 42, RVP.y - 8, cAccent, 12)
    label(ctx, '竖边保持垂直，两组水平边各朝左右消失点收敛', 10, CH - 12, cDim, 11)
  } else {
    /* ---------------- 三点透视 ---------------- */
    const LVP = { x: CW * 0.04, y: hz }
    const RVP = { x: CW * 0.96, y: hz }
    const V3 = { x: CW * 0.5, y: -CH * 0.62 }

    if (showLines.value) {
      rays(ctx, LVP, 8, cBorder)
      rays(ctx, RVP, 8, cBorder)
      // 第三消失点上方的收敛示意（朝画面下方散开）
      ctx.save()
      ctx.strokeStyle = cBorder
      ctx.lineWidth = 1
      ctx.setLineDash([5, 5])
      for (let i = 0; i < 5; i++) {
        const a = Math.PI / 2 + (i - 2) * 0.19
        ctx.beginPath()
        ctx.moveTo(V3.x, V3.y)
        ctx.lineTo(V3.x + Math.cos(a) * 1500, V3.y + Math.sin(a) * 1500)
        ctx.stroke()
      }
      ctx.restore()
    }

    const P0 = { x: CW * 0.5, y: Math.min(hz + 120, CH - 26) }
    const faces = buildBox(P0, LVP, RVP, V3, 0.34, 0.34, 0.26)
    if (faces) {
      poly(ctx, faces[0], cCard, cAccent, 1.6)
      poly(ctx, faces[1], cCard, cAccent, 1.6)
      poly(ctx, faces[2], cCard, cAccent, 1.6)
    }

    dot(ctx, LVP, cAccent, 5)
    dot(ctx, RVP, cAccent, 5)
    label(ctx, 'VP 左', LVP.x + 8, LVP.y - 8, cAccent, 12)
    label(ctx, 'VP 右', RVP.x - 42, RVP.y - 8, cAccent, 12)
    label(ctx, '↑ 第三消失点在画面上方：所有竖边朝它收敛（仰视）', 10, 18, cAccent, 11)
    label(ctx, '适合高楼仰视、井道、强烈俯视/仰视的构图', 10, CH - 12, cDim, 11)
  }
}

/* ---------------------------------------------------------------- 等距网格 */
function drawIso() {
  const el = iso.value
  if (!el) return
  const W = 640
  const H = 300
  const ctx = setupCanvas(el, W, H)

  const cDim = cssVar('--text-dim', '#888')
  const cBorder = cssVar('--border-soft', '#ddd')
  const cAccent = cssVar('--accent', '#e07a3f')
  const cBgAlt = cssVar('--bg-alt', '#f3f3f3')

  ctx.clearRect(0, 0, W, H)
  ctx.fillStyle = cBgAlt
  ctx.fillRect(0, 0, W, H)

  // 2:1 菱形：宽 32、高 16，即每水平 2 像素下降 1 像素（26.57°）
  const tw = 32
  const th = 16
  const cols = Math.ceil(W / tw) + 3
  const rows = Math.ceil(H / th) + 4

  ctx.save()
  ctx.strokeStyle = cBorder
  ctx.lineWidth = 1

  // 一组斜线：从左下往右上（斜率 -0.5）
  for (let r = -rows; r < rows; r++) {
    ctx.beginPath()
    for (let c = -1; c <= cols; c++) {
      const x = c * tw
      const y = H * 0.5 + r * th - (c * th) / 2
      if (c === -1) ctx.moveTo(x, y)
      else ctx.lineTo(x, y)
    }
    ctx.stroke()
  }
  // 另一组：从左上往右下（斜率 +0.5）
  for (let r = -rows; r < rows; r++) {
    ctx.beginPath()
    for (let c = -1; c <= cols; c++) {
      const x = c * tw
      const y = H * 0.5 + r * th + (c * th) / 2
      if (c === -1) ctx.moveTo(x, y)
      else ctx.lineTo(x, y)
    }
    ctx.stroke()
  }
  ctx.restore()

  // 高亮一块菱形并标出 2:1
  const cx = W * 0.3
  const cy = H * 0.5
  poly(
    ctx,
    [
      { x: cx, y: cy - th / 2 },
      { x: cx + tw, y: cy },
      { x: cx, y: cy + th / 2 },
      { x: cx - tw, y: cy }
    ],
    null,
    cAccent,
    2
  )
  ctx.save()
  ctx.strokeStyle = cAccent
  ctx.lineWidth = 1.4
  ctx.beginPath()
  ctx.moveTo(cx - tw, cy)
  ctx.lineTo(cx, cy)
  ctx.lineTo(cx, cy + th / 2)
  ctx.stroke()
  ctx.restore()
  label(ctx, '2', cx - tw / 2 - 5, cy + 12, cAccent, 11)
  label(ctx, '1', cx + 4, cy + th / 2 + 12, cAccent, 11)
  label(ctx, '26.57°', cx + tw + 8, cy + 4, cAccent, 12)
  label(ctx, '水平走 2 像素、垂直走 1 像素 → 斜率 1:2', 10, H - 12, cDim, 11)
}

/* ---------------------------------------------------------------- 生命周期 */
function redraw() {
  drawScene()
  drawIso()
}

let onResize = null

onMounted(async () => {
  await nextTick()
  redraw()
  onResize = () => redraw()
  window.addEventListener('resize', onResize)
})

onBeforeUnmount(() => {
  if (onResize) window.removeEventListener('resize', onResize)
})

watch([mode, horizon, vpX, showLines], () => nextTick(redraw))

/* ---------------------------------------------------------------- 文案 */
const SCENE_NOTES = {
  one: {
    title: '一点透视（平行透视）',
    body: '正对着观察者的那个面保持原样，所有深度方向的平行线都收拢到地平线上的一个消失点。像素画里最常用于走廊、房间、正面朝向的街道——因为只需要处理一个消失点，几何关系最简单。',
    use: '适用：正面视角的房间 / 走廊 / 单点街道 / 对称构图'
  },
  two: {
    title: '两点透视（成角透视）',
    body: '物体转了一个角度，两组水平平行线分别朝左、右两个消失点收拢，竖直边仍然保持垂直。像素画里最常用的透视，建筑、箱子、街角几乎都用它——画面比一点透视更立体，又不像三点透视那样难控制。',
    use: '适用：建筑外观 / 街角 / 箱子 / 斜放的物体'
  },
  three: {
    title: '三点透视',
    body: '在两点透视的基础上再加一个垂直方向的消失点，竖线也开始收拢。消失点在画面上方是仰视，在下方是俯视。它能表现强烈的高耸感或下坠感，但像素画分辨率太低，细节很容易糊，一般只在鸟瞰、仰视全景时用。',
    use: '适用：高楼仰视 / 大俯视地图 / 强透视场景'
  }
}
</script>

<template>
  <Page title="透视与形体" sub="一点 / 两点 / 三点透视，加上像素画最经典的等距投影 2:1 网格">
    <!-- ---------------- 场景 ---------------- -->
    <div class="card">
      <div class="row-wrap">
        <div class="segmented">
          <button v-for="m in MODES" :key="m.id" :class="{ active: mode === m.id }" @click="mode = m.id">
            {{ m.name }}
          </button>
        </div>
        <span class="spacer"></span>
        <label class="check tiny">
          <input v-model="showLines" type="checkbox" />显示辅助线
        </label>
      </div>

      <div class="row-wrap" style="margin-top: 10px; gap: 16px">
        <div class="ctl">
          <span class="muted tiny">地平线高度</span>
          <input v-model.number="horizon" class="slider" style="width: 160px" type="range" min="0" max="100" step="1" />
          <span class="value-chip mono">{{ horizon }}%</span>
        </div>
        <div v-if="mode === 'one'" class="ctl">
          <span class="muted tiny">消失点位置</span>
          <input v-model.number="vpX" class="slider" style="width: 160px" type="range" min="0" max="100" step="1" />
          <span class="value-chip mono">{{ vpX }}%</span>
        </div>
      </div>

      <div class="canvas-box">
        <canvas ref="scene"></canvas>
      </div>
    </div>

    <!-- ---------------- 说明 ---------------- -->
    <div class="card" style="margin-top: 12px">
      <div class="card-title">{{ SCENE_NOTES[mode].title }}</div>
      <p class="body">{{ SCENE_NOTES[mode].body }}</p>
      <div class="use">{{ SCENE_NOTES[mode].use }}</div>
      <div class="tip">
        💡 像素画建议：优先用一点 / 两点透视。分辨率越小，透视越要「浅」——
        消失点别放太近，收拢速度太快会让 32×32 的图糊成一团。
      </div>
    </div>

    <!-- ---------------- 等距投影 ---------------- -->
    <div class="card" style="margin-top: 12px">
      <div class="card-title">🧊 等距投影（Isometric）</div>
      <p class="body">
        像素游戏里最常用的「伪 3D」：不用消失点，所有深度线都保持同一斜率，走 2 像素水平、1 像素垂直。
        这就是经典的<b> 2:1 菱形</b>，斜边与水平线的夹角为 <span class="mono">arctan(1/2) ≈ 26.57°</span>。
      </p>

      <div class="canvas-box">
        <canvas ref="iso"></canvas>
      </div>

      <div class="grid-2" style="margin-top: 12px">
        <div class="iso-note">
          <div class="iso-h">为什么是 2:1</div>
          <p>
            像素必须落在整数格点上，斜率 1:1（45°）看起来太陡，1:3 又太扁。
            2:1 是整数步进里唯一既好看又能无缝平铺的比例，于是成了像素等距的行业标准。
          </p>
        </div>
        <div class="iso-note">
          <div class="iso-h">怎么画</div>
          <p>
            先画一个宽 32、高 16 的菱形作为地砖，相邻菱形在水平和垂直方向各错开半个砖宽、半个砖高，
            整片地面就能无缝拼起来。立体物块在此基础上沿 26.57° 方向「长高」。
          </p>
        </div>
      </div>

      <div class="tip">
        💡 常见尺寸：地砖 32×16、16×8、64×32，都是严格的 2:1。用 32×15 或 32×17 拼缝会错位，放大后一眼就能看出来。
      </div>
    </div>
  </Page>
</template>

<style scoped>
.tiny {
  font-size: 0.85em;
}
.ctl {
  display: flex;
  align-items: center;
  gap: 7px;
}
.canvas-box {
  margin-top: 12px;
  border: 1px solid var(--border);
  border-radius: 8px;
  overflow: hidden;
  background: var(--bg-alt);
  line-height: 0;
}
.canvas-box canvas {
  display: block;
  width: 100%;
  height: auto;
}
.body {
  margin: 0 0 8px;
  color: var(--text-2);
  line-height: 1.75;
}
.body b {
  color: var(--text);
}
.use {
  display: inline-block;
  padding: 3px 9px;
  border-radius: 12px;
  background: var(--accent-soft);
  color: var(--text-2);
  font-size: 0.86em;
}
.tip {
  margin-top: 12px;
  padding: 8px 11px;
  border-left: 3px solid var(--accent);
  background: var(--accent-soft);
  border-radius: 0 6px 6px 0;
  color: var(--text-2);
  font-size: 0.92em;
  line-height: 1.65;
}
.iso-note {
  padding: 9px 11px;
  border: 1px solid var(--border-soft);
  border-radius: 8px;
  background: var(--card-2);
}
.iso-h {
  font-weight: 600;
  margin-bottom: 4px;
}
.iso-note p {
  margin: 0;
  color: var(--text-2);
  font-size: 0.9em;
  line-height: 1.65;
}
</style>
