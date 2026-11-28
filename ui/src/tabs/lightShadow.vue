<script setup>
/**
 * 光影推演 —— 用球体的法线朝向演示「光从哪来、明暗怎么分阶」。
 *
 * 每个像素先拿到球面法线 n，再和光源方向 L 点乘得到明暗系数，
 * 量化到 N 阶后用基准色的 HSV 明度生成色阶——这正是像素画打光的做法。
 */
import { ref, computed, watch, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast, switchTab } from '../lib/state'
import { hexToHsv, hsvToHex, pickSave } from '../lib/util'

/* ── 参数 ─────────────────────────────────── */
const base = ref('#FF8C00')
const angle = ref(135) // 光源方位角：0 = 正右，顺时针
const elevation = ref(45) // 仰角
const steps = ref(4) // 明暗阶数 2..6
const ambient = ref(18) // 环境光 0..100

const SIZE = 300 // 画布逻辑尺寸
const R = 108 // 球半径
const CX = SIZE / 2
const CY = SIZE / 2

const canvas = ref(null)
const canvasErr = ref('') // 拿不到 2D 上下文时的兜底

/** 极坐标 → 单位向量（z 向上，用于点乘） */
function lightVec(azDeg, elDeg) {
  const az = (azDeg * Math.PI) / 180
  const el = (elDeg * Math.PI) / 180
  return {
    x: Math.cos(el) * Math.cos(az),
    y: Math.cos(el) * Math.sin(az),
    z: Math.sin(el)
  }
}

/** 把明暗系数（0..1）量化到 n 阶，返回阶位下标 0..n-1 */
function quantize(t, n) {
  const k = Math.max(0, Math.min(1, t))
  return n > 1 ? Math.round(k * (n - 1)) : n - 1
}

/** 阶位对应颜色：只在 HSV 的 V 上做文章，S 略微随亮部下降，避免高光过饱和 */
function tierColor(idx, total) {
  const [h, s, v] = hexToHsv(base.value)
  const f = total > 1 ? idx / (total - 1) : 1 // 0 = 最暗，1 = 最亮
  // 暗部压明度、略提饱和；亮部提明度、略降饱和
  const V = v * (0.26 + 0.9 * f)
  const S = Math.max(0, Math.min(100, s * (1.12 - 0.3 * f)))
  return hsvToHex(h, S, Math.min(100, Math.max(0, V)))
}

/** 四区域代表色（供说明卡使用） */
const regions = computed(() => {
  const n = Math.max(2, steps.value)
  return [
    { key: 'hi', name: '高光', hex: tierColor(n - 1, n), note: '光源直射的点，最亮的 1-2 个像素，面积越小越像光源。' },
    { key: 'main', name: '主光', hex: tierColor(Math.max(0, n - 2), n), note: '承受主要光照的面积，是物体的固有色，决定第一眼印象。' },
    { key: 'mid', name: '暗部', hex: tierColor(Math.max(0, Math.floor((n - 1) / 3)), n), note: '背光面，与主光至少差 2 阶才不会糊在一起。' },
    { key: 'rim', name: '反光', hex: tierColor(0, n), note: '地面或环境反弹回来的光，加在暗部边缘，能立刻"托住"物体。' }
  ]
})

/* ── 绘制 ─────────────────────────────────── */
function draw() {
  const el = canvas.value
  if (!el) return
  const dpr = Math.min(2, window.devicePixelRatio || 1)
  el.width = SIZE * dpr
  el.height = SIZE * dpr
  const ctx = el.getContext('2d')
  if (!ctx) {
    canvasErr.value = '这个环境拿不到 Canvas 2D 上下文，光影预览无法绘制。'
    return
  }
  canvasErr.value = ''
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, SIZE, SIZE)

  const L = lightVec(angle.value, elevation.value)
  const ne = Math.max(0.02, Math.min(1, ambient.value / 100))
  const n = Math.max(2, steps.value)

  // 每次重绘只算一遍色阶，避免逐像素重复做 HSV 换算
  const ramp = []
  for (let i = 0; i < n; i++) {
    const c = tierColor(i, n)
    ramp.push([parseInt(c.slice(1, 3), 16), parseInt(c.slice(3, 5), 16), parseInt(c.slice(5, 7), 16)])
  }

  const img = ctx.createImageData(SIZE, SIZE)
  const data = img.data

  // 先把球体逐像素点亮
  for (let py = 0; py < SIZE; py++) {
    for (let px = 0; px < SIZE; px++) {
      const dx = (px + 0.5 - CX) / R
      const dy = (py + 0.5 - CY) / R
      const d2 = dx * dx + dy * dy
      if (d2 > 1) continue // 圆外留空
      const nz = Math.sqrt(1 - d2)
      // 屏幕 y 向下，取反让光照方向符合直觉
      const nd = dx * L.x + -dy * L.y + nz * L.z
      // 环境光抬底，避免暗部纯黑
      const t = ne + (1 - ne) * Math.max(0, nd)
      const [r, g, b] = ramp[quantize(t, n)]
      const o = (py * SIZE + px) * 4
      data[o] = r
      data[o + 1] = g
      data[o + 2] = b
      data[o + 3] = 255
    }
  }

  // 用离屏 canvas 承接逐像素结果，方便叠加投影
  const tmp = document.createElement('canvas')
  tmp.width = SIZE
  tmp.height = SIZE
  tmp.getContext('2d').putImageData(img, 0, 0)

  // 地面投影：椭圆，方向与光源相反
  const shadowX = CX - Math.cos((angle.value * Math.PI) / 180) * 26
  const shadowY = CY + R * 0.92
  ctx.save()
  ctx.globalAlpha = 0.16
  ctx.fillStyle = '#000'
  ctx.beginPath()
  ctx.ellipse(shadowX, shadowY, R * 0.86, R * 0.2, 0, 0, Math.PI * 2)
  ctx.fill()
  ctx.restore()

  // 关掉平滑，让边缘保持像素硬边
  ctx.imageSmoothingEnabled = false
  ctx.drawImage(tmp, 0, 0)
}

watch([base, angle, elevation, steps, ambient], () => draw())

/* ── 方位盘：点哪亮哪 ─────────────────────── */
const pad = ref(null)

function padPick(e) {
  const el = pad.value
  if (!el) return
  const r = el.getBoundingClientRect()
  const dx = e.clientX - (r.left + r.width / 2)
  const dy = e.clientY - (r.top + r.height / 2)
  if (!dx && !dy) return
  // 屏幕 y 向下，转成"向上为正"的世界坐标再求方位角，才能和光照方向对上
  let deg = (Math.atan2(-dy, dx) * 180) / Math.PI
  if (deg < 0) deg += 360
  angle.value = Math.round(deg)
}

/* 方位盘上的光点位置（百分比） */
const knob = computed(() => {
  const a = (angle.value * Math.PI) / 180
  const rad = 38 // 半径百分比
  return {
    left: 50 + Math.cos(a) * rad + '%',
    top: 50 - Math.sin(a) * rad + '%'
  }
})

/* ── 导出 / 跳转 ─────────────────────────── */
async function savePng() {
  const el = canvas.value
  if (!el) return
  try {
    const path = await pickSave('light-shadow', 'png', 'PNG 图片')
    if (!path) return
    const b64 = el.toDataURL('image/png').split(',')[1]
    await api.app.savePngB64(b64, path)
    toast('已保存')
  } catch (e) {
    toast(String(e), 3000)
  }
}

/** 主光色送到冷暖学习页 */
function sendToTemp() {
  const main = regions.value.find((r) => r.key === 'main')
  sessionStorage.setItem('pp.temp.hex', main ? main.hex : base.value)
  switchTab(64)
}

onMounted(async () => {
  await nextTick()
  draw()
})
</script>

<template>
  <Page title="光影推演" sub="光从哪来，明暗就怎么分阶——像素画打光的底层逻辑">
    <div class="grid-2">
      <!-- 画布 -->
      <div class="card">
        <div class="card-title">🔮 光影预览</div>
        <div class="stage">
          <canvas ref="canvas" class="pixelated" :style="{ width: SIZE + 'px', height: SIZE + 'px' }"></canvas>
          <div v-if="canvasErr" class="empty">
            <span class="big">💡</span>
            <span>{{ canvasErr }}</span>
          </div>
        </div>
        <div class="row-wrap" style="margin-top: 10px">
          <button class="btn btn-sm btn-primary" @click="savePng">保存 PNG</button>
          <button class="btn btn-sm" @click="sendToTemp">发送到冷暖学习</button>
        </div>
      </div>

      <!-- 参数 -->
      <div class="card">
        <div class="card-title">🎛 光源与材质</div>

        <div class="ctl">
          <label class="lab">基准色</label>
          <ColorField v-model="base" />
        </div>

        <div class="ctl">
          <label class="lab">光源方位 <b class="mono">{{ angle }}°</b></label>
          <input v-model.number="angle" class="slider" type="range" min="0" max="360" step="1" />
        </div>

        <div class="ctl">
          <label class="lab">光源高度（仰角） <b class="mono">{{ elevation }}°</b></label>
          <input v-model.number="elevation" class="slider" type="range" min="0" max="90" step="1" />
        </div>

        <div class="ctl">
          <label class="lab">明暗阶数 <b class="mono">{{ steps }}</b></label>
          <input v-model.number="steps" class="slider" type="range" min="2" max="6" step="1" />
        </div>

        <div class="ctl">
          <label class="lab">环境光 <b class="mono">{{ ambient }}%</b></label>
          <input v-model.number="ambient" class="slider" type="range" min="0" max="100" step="1" />
        </div>

        <hr class="hsep" />
        <label class="lab">方位盘（点哪亮哪）</label>
        <div ref="pad" class="pad" @pointerdown="padPick">
          <div class="pad-ring"></div>
          <div class="pad-knob" :style="knob"></div>
          <span class="pad-c">球</span>
        </div>
        <p class="muted" style="margin: 8px 0 0; line-height: 1.6">
          光源越高，亮部越集中在顶部、投影越短；光源越低，暗部面积越大、阴影拉得越长。
        </p>
      </div>
    </div>

    <!-- 四区域 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">🧩 四个区域</div>
      <div class="regions">
        <div v-for="r in regions" :key="r.key" class="region">
          <div class="region-top">
            <span class="region-chip" :style="{ background: r.hex }"></span>
            <div class="col" style="gap: 0">
              <span class="region-name">{{ r.name }}</span>
              <span class="mono region-hex">{{ r.hex }}</span>
            </div>
          </div>
          <p class="region-note">{{ r.note }}</p>
        </div>
      </div>
      <p class="muted" style="margin: 10px 0 0; line-height: 1.65">
        当前是 {{ steps }} 阶：亮部与暗部之间只有 {{ steps - 1 }} 次跳变。
        阶数越少越"像素"，但明暗交界越硬；阶数多了会趋向写实，反而失去点阵感。
      </p>
    </div>

    <div class="row-wrap" style="margin-top: 14px">
      <button class="btn" @click="switchTab(64)">看冷暖分档</button>
      <button class="btn" @click="switchTab(1)">回色轮</button>
    </div>
  </Page>
</template>

<style scoped>
.stage {
  display: flex;
  justify-content: center;
  align-items: center;
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-card);
  padding: 6px;
}
canvas {
  display: block;
  border-radius: 8px;
}
.ctl {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-top: 10px;
}
.lab {
  font-size: 11.5px;
  color: var(--text-dim);
}
.lab b {
  color: var(--text);
  font-weight: 600;
}
/* 方位盘 */
.pad {
  position: relative;
  width: 150px;
  height: 150px;
  border-radius: 50%;
  margin: 8px auto 0;
  background: radial-gradient(circle at 50% 50%, var(--bg-alt) 0%, var(--card-2) 100%);
  border: 1px solid var(--border-soft);
  cursor: crosshair;
  touch-action: none;
  user-select: none;
}
.pad-ring {
  position: absolute;
  inset: 12px;
  border-radius: 50%;
  border: 1px dashed var(--border);
}
.pad-knob {
  position: absolute;
  width: 14px;
  height: 14px;
  margin: -7px 0 0 -7px;
  border-radius: 50%;
  background: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-soft);
  pointer-events: none;
  transition: left 0.06s linear, top 0.06s linear;
}
.pad-c {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  font-size: 10.5px;
  color: var(--text-dim);
  pointer-events: none;
}
/* 四区域 */
.regions {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
  gap: 10px;
}
.region {
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  padding: 10px 12px;
  background: var(--bg-alt);
}
.region-top {
  display: flex;
  align-items: center;
  gap: 10px;
}
.region-chip {
  width: 34px;
  height: 34px;
  border-radius: 7px;
  border: 1px solid var(--border);
  flex: none;
}
.region-name {
  font-size: 12.5px;
  font-weight: 600;
}
.region-hex {
  font-size: 10.5px;
  color: var(--text-dim);
}
.region-note {
  margin: 8px 0 0;
  font-size: 11.5px;
  line-height: 1.6;
  color: var(--text-2);
}
</style>
