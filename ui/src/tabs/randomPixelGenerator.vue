<script setup>
/**
 * 随机生成 —— 纯前端像素画生成器。
 *
 * 用 mulberry32 种子随机数保证「同一个种子 = 同一张图」，
 * 在 canvas 上按格子填色，支持水平镜像与四象限镜像。
 */
import { ref, computed, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { hsvToHex, pickSave } from '../lib/util'

/* ------------------------------------------------------------ 参数 */
const size = ref(16) // 8 / 16 / 32
const paletteSize = ref(4) // 2~8
const symmetry = ref('none') // none / horizontal / quad
const density = ref(55) // 10~90，填充概率
const seed = ref(String(Math.floor(Math.random() * 1e9)))

const canvasEl = ref(null)
const colors = ref([]) // 本张用到的调色板
const isEmpty = ref(true) // 一帧都没画出来（密度过低时可能整张空）
const saving = ref(false)

/* ------------------------------------------------------------ 随机数 */
/** mulberry32：32 位种子 PRNG，返回 [0,1) */
function mulberry32(a) {
  let t = a >>> 0
  return function () {
    t = (t + 0x6d2b79f5) >>> 0
    let r = Math.imul(t ^ (t >>> 15), 1 | t)
    r = (r + Math.imul(r ^ (r >>> 7), 61 | r)) ^ r
    return ((r ^ (r >>> 14)) >>> 0) / 4294967296
  }
}

/** 把任意字符串折成一个 32 位整数种子 */
function hashSeed(s) {
  const str = String(s ?? '')
  if (/^\d+$/.test(str.trim())) return Number(str.trim()) >>> 0
  let h = 2166136261
  for (let i = 0; i < str.length; i++) {
    h ^= str.charCodeAt(i)
    h = Math.imul(h, 16777619)
  }
  return h >>> 0
}

/* ------------------------------------------------------------ 生成 */
/**
 * 生成一帧：返回 { grid: Int8Array（-1 为透明，否则是调色板下标）, colors }
 * 对称方式在写入时同步镜像。
 */
function build() {
  const n = size.value
  const rnd = mulberry32(hashSeed(seed.value))

  // 调色板：色相均匀铺开，饱和度/明度轻微扰动，保证够像素风
  // 注意 hsvToHex 的 s/v 取 0~100
  const pal = []
  const baseHue = rnd() * 360
  for (let i = 0; i < paletteSize.value; i++) {
    const h = (baseHue + (360 / paletteSize.value) * i + rnd() * 18) % 360
    const s = 55 + rnd() * 35
    const v = 55 + rnd() * 42
    pal.push(hsvToHex(h, s, v))
  }

  const grid = new Int8Array(n * n).fill(-1)
  const p = density.value / 100

  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      // 四象限只看左上角，水平镜像只看左半边
      if (symmetry.value === 'quad' && (x >= n / 2 || y >= n / 2)) continue
      if (symmetry.value === 'horizontal' && x >= n / 2) continue
      if (rnd() >= p) continue

      const c = Math.floor(rnd() * pal.length)
      grid[y * n + x] = c
      if (symmetry.value === 'horizontal') grid[y * n + (n - 1 - x)] = c
      if (symmetry.value === 'quad') {
        grid[y * n + (n - 1 - x)] = c
        grid[(n - 1 - y) * n + x] = c
        grid[(n - 1 - y) * n + (n - 1 - x)] = c
      }
    }
  }
  return { grid, pal }
}

/** 把 grid 画到 canvas 上；每格 1 像素，再用 CSS 放大 */
function paint() {
  const cv = canvasEl.value
  if (!cv) return
  const n = size.value
  const { grid, pal } = build()
  colors.value = pal

  cv.width = n
  cv.height = n
  const ctx = cv.getContext('2d')
  ctx.clearRect(0, 0, n, n)
  let filled = 0
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const c = grid[y * n + x]
      if (c < 0) continue
      filled++
      ctx.fillStyle = pal[c]
      ctx.fillRect(x, y, 1, 1)
    }
  }
  // 密度太低时可能一格都没填上，给个空态提示
  isEmpty.value = filled === 0
}

/* ------------------------------------------------------------ 交互 */
const viewPx = computed(() => 320) // 画布显示边长（CSS 像素）

function reroll() {
  seed.value = String(Math.floor(Math.random() * 1e9))
}

/** 换色板但不换图案：重置种子后仍保持可复现 */
watch([size, paletteSize, symmetry, density, seed], paint)

async function savePng() {
  const cv = canvasEl.value
  if (!cv || saving.value) return
  saving.value = true
  try {
    const path = await pickSave('random-pixels.png', 'png', '保存 PNG')
    if (!path) return
    // 放大到 16 倍再导出，避免 1px 太小
    const scale = 16
    const out = document.createElement('canvas')
    out.width = size.value * scale
    out.height = size.value * scale
    const ctx = out.getContext('2d')
    ctx.imageSmoothingEnabled = false
    ctx.drawImage(cv, 0, 0, out.width, out.height)
    const b64 = out.toDataURL('image/png').split(',')[1]
    await api.image.saveImage(b64, path)
    toast('已保存 PNG', 2000)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    saving.value = false
  }
}

onMounted(paint)
</script>

<template>
  <Page title="随机生成" sub="掷个种子，出一张像素画">
    <div class="grid-2" style="align-items: start; gap: 14px">
      <!-- 参数面板 -->
      <div class="col" style="gap: 14px">
        <div class="card">
          <div class="card-title">⚙️ 参数</div>

          <div class="field">
            <span class="muted">尺寸</span>
            <div class="segmented">
              <button v-for="n in [8, 16, 32]" :key="n" :class="{ active: n === size }" @click="size = n">
                {{ n }}×{{ n }}
              </button>
            </div>
          </div>

          <div class="field">
            <span class="muted">色板大小</span>
            <input v-model.number="paletteSize" class="slider" type="range" min="2" max="8" step="1" />
            <span class="mono val">{{ paletteSize }}</span>
          </div>

          <div class="field">
            <span class="muted">对称</span>
            <div class="segmented">
              <button :class="{ active: symmetry === 'none' }" @click="symmetry = 'none'">无</button>
              <button :class="{ active: symmetry === 'horizontal' }" @click="symmetry = 'horizontal'">水平</button>
              <button :class="{ active: symmetry === 'quad' }" @click="symmetry = 'quad'">四象限</button>
            </div>
          </div>

          <div class="field">
            <span class="muted">密度</span>
            <input v-model.number="density" class="slider" type="range" min="10" max="90" step="1" />
            <span class="mono val">{{ density }}%</span>
          </div>

          <div class="hsep"></div>

          <div class="field">
            <span class="muted">种子</span>
            <input v-model="seed" class="input mono" placeholder="任意文字或数字" />
          </div>

          <div class="row-wrap" style="margin-top: 12px">
            <button class="btn btn-primary" @click="reroll">🎲 再来一张</button>
            <button class="btn" :disabled="saving" @click="savePng">💾 保存 PNG</button>
          </div>
        </div>
      </div>

      <!-- 画布 -->
      <div class="card">
        <div class="card-title">🖼 预览</div>
        <!-- canvas 必须常驻（paint 依赖它），空态叠在上面 -->
        <div class="canvas-wrap">
          <canvas
            ref="canvasEl"
            class="pixelated canvas"
            :class="{ ghost: isEmpty }"
            :style="{ width: viewPx + 'px', height: viewPx + 'px' }"
          ></canvas>
        </div>
        <div v-if="isEmpty" class="empty">
          <div class="big">🎰</div>
          <div>这一张几乎是空的，把密度调高一点或点「再来一张」</div>
        </div>
        <div class="row-wrap" style="margin-top: 10px">
          <span class="badge">{{ size }} × {{ size }}</span>
          <span class="badge">{{ colors.length }} 色</span>
          <span class="spacer"></span>
          <span class="muted mono">seed: {{ seed }}</span>
        </div>
        <div class="card-title" style="margin-top: 14px">🎨 本张调色板</div>
        <div class="pal">
          <Swatch v-for="c in colors" :key="c" :color="c" :size="34" show-hex />
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 9px 0;
}
.field > .muted:first-child {
  width: 5.2em;
  flex: none;
  font-size: 0.92em;
}
.field .slider {
  flex: 1;
}
.field .input {
  flex: 1;
  min-width: 0;
}
.val {
  width: 3.2em;
  text-align: right;
  font-size: 0.9em;
  color: var(--text-2);
}
.canvas-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 14px;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-card);
  background: var(--preview-bg);
}
.canvas {
  image-rendering: pixelated;
  background: var(--card);
}
/* 空帧时把画布淡下去，让空态提示更清楚 */
.canvas.ghost {
  opacity: 0.15;
}
.pal {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-top: 8px;
}
</style>
