<script setup>
/**
 * 调色轮 —— 对齐 Qt 版 ColorWheelTab。
 * 色轮用 Canvas 按 HSV 极坐标逐像素绘制（角度→色相，半径→饱和度），
 * 明度由右侧滑块控制；点击/拖动取色，右侧显示 HEX / RGB / HSV 与冷暖。
 */
import { ref, onMounted, watch, computed, onUnmounted } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { hexToHsv, hsvToHex } from '../lib/util'

const WHEEL = 300
const canvas = ref(null)
const hex = ref('#FF8C00')
const v = ref(100) // 明度 0..100
const info = ref(null)
const temp = ref(null)
const dragging = ref(false)

let ctx = null

/**
 * 逐像素画色轮：半径内按 (angle, radius) 求 HSV。
 *
 * 注意：不能先按 CSS 尺寸建 ImageData 再靠 setTransform 放大 —— putImageData
 * 完全无视 transform，在 dpr>1 的屏上只会画出左上角 1/4 的破碎圆弧。
 * 这里直接按设备像素（px = WHEEL * dpr）逐点计算，一次到位。
 */
function paint() {
  if (!canvas.value) return
  const c = canvas.value
  const size = WHEEL
  const dpr = window.devicePixelRatio || 1
  const px = Math.round(size * dpr) // 设备像素边长

  if (c.width !== px || c.height !== px) {
    c.width = px
    c.height = px
  }
  c.style.width = size + 'px'
  c.style.height = size + 'px'

  ctx = c.getContext('2d')
  if (!ctx) return
  ctx.clearRect(0, 0, px, px)

  const cx = px / 2
  const cy = px / 2
  const r = px / 2 - 5 * dpr // 5 个 CSS 像素的留白，换算成设备像素
  const rSq = r * r
  const edge = Math.max(1, Math.round(dpr)) // 抗锯齿过渡宽度

  const img = ctx.createImageData(px, px)
  const data = img.data
  const V = v.value

  for (let y = 0; y < px; y++) {
    const dy = y - cy + 0.5
    for (let x = 0; x < px; x++) {
      const dx = x - cx + 0.5
      const distSq = dx * dx + dy * dy
      const i = (y * px + x) * 4
      if (distSq > rSq) {
        data[i + 3] = 0
        continue
      }
      const dist = Math.sqrt(distSq)
      // 角度：0 在正右，逆时针增大；屏幕 y 向下所以取 -dy
      let ang = (Math.atan2(-dy, dx) * 180) / Math.PI
      if (ang < 0) ang += 360
      const sat = Math.min(1, dist / r)
      const [rr, gg, bb] = hsvToRgb01(ang, sat, V / 100)
      data[i] = rr
      data[i + 1] = gg
      data[i + 2] = bb
      // 边缘抗锯齿
      data[i + 3] = dist > r - edge ? 140 : 255
    }
  }
  ctx.putImageData(img, 0, 0)
}

/** HSV(0..360, 0..1, 0..1) → [r, g, b] 0..255，避免每像素拼字符串 */
function hsvToRgb01(h, s, v) {
  const C = v * s
  const X = C * (1 - Math.abs(((h / 60) % 2) - 1))
  const m = v - C
  let r = 0
  let g = 0
  let b = 0
  if (h < 60) {
    r = C
    g = X
  } else if (h < 120) {
    r = X
    g = C
  } else if (h < 180) {
    g = C
    b = X
  } else if (h < 240) {
    g = X
    b = C
  } else if (h < 300) {
    r = X
    b = C
  } else {
    r = C
    b = X
  }
  return [Math.round((r + m) * 255), Math.round((g + m) * 255), Math.round((b + m) * 255)]
}

/** 高亮点位置 */
const marker = computed(() => {
  const [h, s] = hexToHsv(hex.value)
  const r = WHEEL / 2 - 5
  const rad = (h * Math.PI) / 180
  const dist = (s / 100) * r
  return {
    left: WHEEL / 2 + Math.cos(rad) * dist + 'px',
    top: WHEEL / 2 - Math.sin(rad) * dist + 'px',
    background: hex.value
  }
})

function pickFromEvent(e) {
  const rect = canvas.value.getBoundingClientRect()
  const x = e.clientX - rect.left
  const y = e.clientY - rect.top
  const cx = WHEEL / 2
  const cy = WHEEL / 2
  const r = WHEEL / 2 - 5
  const dx = x - cx
  const dy = y - cy
  let dist = Math.sqrt(dx * dx + dy * dy)
  if (dist > r) dist = r
  let ang = (Math.atan2(-dy, dx) * 180) / Math.PI
  if (ang < 0) ang += 360
  const sat = Math.round((dist / r) * 100)
  hex.value = hsvToHex(Math.round(ang), sat, v.value)
}

function onDown(e) {
  dragging.value = true
  pickFromEvent(e)
  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseup', onUp)
}
function onMove(e) {
  if (dragging.value) pickFromEvent(e)
}
function onUp() {
  dragging.value = false
  window.removeEventListener('mousemove', onMove)
  window.removeEventListener('mouseup', onUp)
}

async function refresh() {
  try {
    const [i, t] = await Promise.all([api.color.colorInfo(hex.value), api.color.colorTemperature(hex.value)])
    info.value = i
    temp.value = t
  } catch (e) {
    console.warn(e)
  }
}

/* 明度滑块变了要重画轮子，但不改 hex 的色相/饱和 */
watch(v, () => {
  paint()
  const [h, s] = hexToHsv(hex.value)
  hex.value = hsvToHex(h, s, v.value)
})
watch(hex, (nv) => {
  const [, , hv] = hexToHsv(nv)
  if (Math.abs(hv - v.value) > 0.5) v.value = hv
  refresh()
})

onMounted(() => {
  // 跨页联动：调色板库 / 我的调色板 把首个颜色存进 pp.colorWheel.base
  try {
    const carried = sessionStorage.getItem('pp.colorWheel.base')
    if (carried && /^#[0-9A-Fa-f]{6}$/.test(carried)) {
      sessionStorage.removeItem('pp.colorWheel.base')
      hex.value = carried.toUpperCase()
      toast('已载入调色板主色 ' + hex.value)
    }
  } catch {
    /* 忽略：拿不到就用默认色 */
  }
  paint()
  refresh()
})
onUnmounted(() => {
  window.removeEventListener('mousemove', onMove)
  window.removeEventListener('mouseup', onUp)
})

const shades = computed(() => {
  const [h, s] = hexToHsv(hex.value)
  return [95, 80, 65, 50, 35, 20].map((vv) => hsvToHex(h, s, vv))
})

async function copy() {
  try {
    await navigator.clipboard.writeText(hex.value)
    toast('已复制 ' + hex.value)
  } catch {
    toast('复制失败')
  }
}

const rampSteps = ref(7)
const ramp = ref([])
async function makeRamp() {
  try {
    ramp.value = await api.color.shadingRamp(hex.value, rampSteps.value, null, 1)
  } catch (e) {
    toast(String(e))
  }
}
</script>

<template>
  <Page title="调色轮" sub="拖动取色，看色相、饱和度与冷暖关系">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🎨 色轮</div>
        <div class="wheel-wrap">
          <canvas ref="canvas" class="wheel" @mousedown.prevent="onDown"></canvas>
          <div class="wheel-marker" :style="marker"></div>
        </div>
        <div class="row" style="margin-top: 14px">
          <span class="muted" style="width: 42px">明度</span>
          <input v-model.number="v" class="slider grow" type="range" min="5" max="100" step="1" />
          <span class="value-chip mono">{{ v }}</span>
        </div>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">当前颜色</div>
          <div class="row">
            <ColorField v-model="hex" />
            <button class="btn btn-sm" @click="copy">复制</button>
          </div>
          <div v-if="info" class="kv-list" style="margin-top: 10px">
            <div class="kv"><span>HEX</span><span class="mono">{{ info.hex }}</span></div>
            <div class="kv"><span>RGB</span><span class="mono">{{ info.rgb.join(', ') }}</span></div>
            <div class="kv"><span>HSV</span><span class="mono">{{ info.hsv.join(' / ') }}</span></div>
            <div class="kv"><span>灰度</span><span class="mono">{{ info.gray }}</span></div>
          </div>
        </div>

        <div v-if="temp" class="card">
          <div class="card-title">🌡 冷暖</div>
          <div class="row">
            <span class="badge badge-accent" :style="{ background: temp.badge_color, color: '#fff', borderColor: temp.badge_color }">
              {{ temp.badge_text }}
            </span>
            <span style="font-weight: 600">{{ temp.name }}</span>
          </div>
          <p class="muted" style="margin: 8px 0 0">{{ temp.hint }}</p>
        </div>

        <div class="card">
          <div class="card-title">同色相明度阶梯</div>
          <div class="row-wrap">
            <Swatch v-for="c in shades" :key="c" :color="c" :size="30" :title="c" @pick="hex = $event" />
          </div>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">📊 冷暖色阶
        <button class="btn btn-sm" style="margin-left: auto" @click="makeRamp">生成</button>
      </div>
      <div class="row">
        <span class="muted">阶数</span>
        <input v-model.number="rampSteps" class="slider" style="width: 160px" type="range" min="3" max="15" step="2" />
        <span class="value-chip mono">{{ rampSteps }}</span>
      </div>
      <div v-if="ramp.length" class="row-wrap" style="margin-top: 10px">
        <div v-for="s in ramp" :key="s.label" class="stop">
          <div class="stop-color" :style="{ background: s.hex }" @click="hex = s.hex"></div>
          <div class="stop-label">{{ s.label }}</div>
          <div class="stop-hex mono">{{ s.hex }}</div>
        </div>
      </div>
      <div v-else class="muted">点「生成」生成一条 3~15 阶的冷暖阶。</div>
    </div>
  </Page>
</template>

<style scoped>
.wheel-wrap {
  position: relative;
  width: 300px;
  height: 300px;
  margin: 4px auto 0;
}
.wheel {
  display: block;
  cursor: crosshair;
  border-radius: 50%;
}
.wheel-marker {
  position: absolute;
  width: 14px;
  height: 14px;
  margin: -7px 0 0 -7px;
  border-radius: 50%;
  border: 2px solid #fff;
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.5), 0 1px 4px rgba(0, 0, 0, 0.4);
  pointer-events: none;
}
.stop {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
}
.stop-color {
  width: 44px;
  height: 44px;
  border-radius: 6px;
  border: 1px solid var(--border);
  cursor: pointer;
}
.stop-label {
  font-size: 11px;
  color: var(--text-2);
}
.stop-hex {
  font-size: 10px;
  color: var(--text-dim);
}
</style>
