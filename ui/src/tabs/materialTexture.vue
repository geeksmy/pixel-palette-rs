<script setup>
/**
 * 材质模板 —— 对齐 Qt 版 MaterialTextureTab（简化为单张成品 + 色板 + 要点）。
 * 纯前端：每个预设用一个固定种子的伪随机数，在 32×32 画布上程序化画出像素纹理，
 * 再用 imageSmoothingEnabled = false 放大预览；保存时把预览画布转成 PNG 交给后端导出。
 */
import { ref, computed, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { pickSave, bareB64 } from '../lib/util'

const TEX = 32 // 纹理原始尺寸
const PREVIEW = 256 // 预览放大尺寸

/* ------------------------------------------------------------ 伪随机 */
/** 固定种子的线性同余，保证每次生成的纹理完全一致 */
function makeRng(seed) {
  let s = seed >>> 0
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0
    return s / 4294967296
  }
}

function hexToRgb(hex) {
  const h = String(hex).replace('#', '')
  return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)]
}

const clampIdx = (v) => Math.max(0, Math.min(4, v))

/* ------------------------------------------------------------ 各材质生成器 */
/* 生成器只填「调色板索引」数组 idx（0 = 最深，4 = 最亮），再统一上色 */

function genMetal(idx, rand) {
  // 5 段硬明暗：亮部 → 高光带 → 中间 → 暗部 → 极暗
  for (let y = 0; y < TEX; y++) {
    const band = y < 4 ? 3 : y < 7 ? 4 : y < 18 ? 2 : y < 28 ? 1 : 0
    for (let x = 0; x < TEX; x++) idx[y * TEX + x] = band
  }
  // 磨损点：暗点 + 紧邻的亮点，模拟划痕与铆钉
  for (let i = 0; i < 9; i++) {
    const x = 4 + Math.floor(rand() * (TEX - 6))
    const y = 4 + Math.floor(rand() * (TEX - 6))
    idx[y * TEX + x] = 0
    idx[y * TEX + x + 1] = 3
  }
}

function genStone(idx, rand) {
  // 低分辨率噪声双线性放大 → 成团的块面
  const G = 6
  const grid = []
  for (let i = 0; i < G * G; i++) grid.push(rand())
  const at = (gx, gy) => grid[Math.min(G - 1, gy) * G + Math.min(G - 1, gx)]
  for (let y = 0; y < TEX; y++) {
    const fy = (y / (TEX - 1)) * (G - 1)
    const y0 = Math.floor(fy)
    const ty = fy - y0
    for (let x = 0; x < TEX; x++) {
      const fx = (x / (TEX - 1)) * (G - 1)
      const x0 = Math.floor(fx)
      const tx = fx - x0
      const top = at(x0, y0) * (1 - tx) + at(x0 + 1, y0) * tx
      const bot = at(x0, y0 + 1) * (1 - tx) + at(x0 + 1, y0 + 1) * tx
      const v = top * (1 - ty) + bot * ty
      idx[y * TEX + x] = v < 0.3 ? 0 : v < 0.5 ? 1 : v < 0.72 ? 2 : v < 0.9 ? 3 : 4
    }
  }
  // 裂纹：随机游走，暗线旁边补一条亮边，做出「石缝」
  for (let k = 0; k < 3; k++) {
    let x = Math.floor(rand() * TEX)
    let y = Math.floor(rand() * TEX)
    for (let step = 0; step < 22; step++) {
      if (x < 0 || y < 0 || x >= TEX || y >= TEX) break
      idx[y * TEX + x] = 0
      const ny = y + 1 < TEX ? (y + 1) * TEX + x : y * TEX + x
      if (idx[ny] > 2) idx[ny] = 3
      x += rand() < 0.5 ? 0 : rand() < 0.5 ? 1 : -1
      y += rand() < 0.7 ? 1 : 0
    }
  }
}

function genWood(idx, rand) {
  // 竖向木纹：每列的相位不同，明暗按正弦环切，宽窄不均
  for (let x = 0; x < TEX; x++) {
    const wobble = Math.sin(x * 0.55) * 2.2 + Math.sin(x * 0.21) * 1.4
    const ring = Math.sin((x + wobble) * 1.15)
    const base = ring > 0.55 ? 3 : ring > 0.1 ? 2 : ring > -0.45 ? 1 : 0
    for (let y = 0; y < TEX; y++) {
      // 沿纹理方向加轻微随机，避免死板
      const jitter = rand() < 0.12 ? (rand() < 0.5 ? 1 : -1) : 0
      idx[y * TEX + x] = clampIdx(base + (y > 26 ? -1 : 0) + jitter)
    }
  }
  // 一个木节
  const kx = 6 + Math.floor(rand() * (TEX - 12))
  const ky = 6 + Math.floor(rand() * (TEX - 12))
  for (let dy = -3; dy <= 3; dy++) {
    for (let dx = -2; dx <= 2; dx++) {
      const x = kx + dx
      const y = ky + dy
      if (x < 0 || y < 0 || x >= TEX || y >= TEX) continue
      const d = Math.abs(dx) / 2 + Math.abs(dy) / 3
      idx[y * TEX + x] = d < 0.55 ? 0 : d < 1 ? 1 : 2
    }
  }
}

function genCloth(idx, rand) {
  // 2×2 编织：经纬交错，每隔 4 格压一条暗线
  for (let y = 0; y < TEX; y++) {
    for (let x = 0; x < TEX; x++) {
      const weave = ((x >> 1) + (y >> 1)) % 2
      let v = weave ? 3 : 2
      if (x % 4 === 0 || y % 4 === 0) v -= 1
      const r = rand()
      if (r < 0.06) v += 1
      else if (r < 0.12) v -= 1
      idx[y * TEX + x] = clampIdx(v)
    }
  }
}

function genGrass(idx, rand) {
  // 暗绿底 + 斑驳抖动
  for (let i = 0; i < TEX * TEX; i++) {
    const r = rand()
    idx[i] = r < 0.4 ? 1 : r < 0.68 ? 2 : r < 0.88 ? 3 : 1
  }
  // 草尖：若干根 2~3 像素的亮绿小竖线
  for (let k = 0; k < 26; k++) {
    const x = Math.floor(rand() * TEX)
    const y = 6 + Math.floor(rand() * (TEX - 10))
    const len = 2 + Math.floor(rand() * 2)
    for (let i = 0; i < len; i++) {
      const yy = y + i
      if (yy >= TEX) break
      idx[yy * TEX + x] = i === len - 1 ? 4 : 3
    }
  }
}

function genWater(idx, rand) {
  // 横向波纹：两组正弦叠加，波峰给亮色、波谷给深色
  for (let y = 0; y < TEX; y++) {
    for (let x = 0; x < TEX; x++) {
      const v =
        Math.sin(x * 0.5 + y * 0.8) + Math.sin(x * 0.23 - y * 0.4) * 0.8 + (rand() - 0.5) * 0.25
      idx[y * TEX + x] = v > 1.1 ? 4 : v > 0.4 ? 3 : v > -0.35 ? 2 : v > -1.05 ? 1 : 0
    }
  }
}

/* ------------------------------------------------------------ 预设表 */
const PRESETS = [
  {
    id: 'metal',
    icon: '⚙',
    name: '金属',
    palette: ['#1A1A1A', '#404040', '#808080', '#C0C0C0', '#FFFFFF'],
    tips: '高对比、硬高光、冷色偏移。明暗只走 5 档硬边，别做平滑过渡；高光条要窄，暗部要压得住。',
    seed: 12345,
    gen: genMetal
  },
  {
    id: 'stone',
    icon: '🪨',
    name: '石头',
    palette: ['#2A2520', '#4A4035', '#6B5D4A', '#8F8268', '#B5A88C'],
    tips: '块面化、边缘破碎、噪点要成团。受光面提亮一档，裂缝用最深色，缝边补一像素亮面。',
    seed: 2026,
    gen: genStone
  },
  {
    id: 'wood',
    icon: '🪵',
    name: '木头',
    palette: ['#3A2010', '#6B3F1E', '#A0622D', '#C88A4A', '#E8B67A'],
    tips: '木纹线顺同一方向、间距不均。亮暗交替不要等宽，留一两个木节打破规律。',
    seed: 777,
    gen: genWood
  },
  {
    id: 'cloth',
    icon: '🧵',
    name: '布料',
    palette: ['#2B2B3A', '#3F3F55', '#5A5A75', '#7C7C96', '#A8A8BE'],
    tips: '经纬十字交错，亮暗隔格出现。整体压低饱和度，缝线处用一档暗色。',
    seed: 4321,
    gen: genCloth
  },
  {
    id: 'grass',
    icon: '🌿',
    name: '草地',
    palette: ['#1B3A1F', '#2E5B32', '#4A7C3A', '#7FB069', '#B8D98F'],
    tips: '核心是「斑驳」：深绿打底，中绿成片，亮绿只做草尖。不要均匀撒噪点。',
    seed: 42,
    gen: genGrass
  },
  {
    id: 'water',
    icon: '🌊',
    name: '水面',
    palette: ['#0A2B4A', '#1B4A78', '#2E7EB5', '#5BA8D9', '#B0E0F0'],
    tips: '横向波纹、亮线断续。高光只落在波峰，波谷留深蓝，别整片提亮。',
    seed: 909,
    gen: genWater
  }
]

const presetId = ref('metal')
const current = computed(() => PRESETS.find((p) => p.id === presetId.value) || PRESETS[0])
const previewEl = ref(null)
const dataUrlSrc = ref('')

let texCanvas = null // 32×32 原始纹理

/** 按当前预设生成纹理并放大到预览画布 */
function render() {
  const p = current.value
  const rand = makeRng(p.seed)
  const idx = new Array(TEX * TEX).fill(2)
  p.gen(idx, rand)

  const pal = p.palette.map(hexToRgb)
  texCanvas = document.createElement('canvas')
  texCanvas.width = TEX
  texCanvas.height = TEX
  const tctx = texCanvas.getContext('2d')
  const img = tctx.createImageData(TEX, TEX)
  for (let i = 0; i < TEX * TEX; i++) {
    const c = pal[clampIdx(idx[i])]
    img.data[i * 4] = c[0]
    img.data[i * 4 + 1] = c[1]
    img.data[i * 4 + 2] = c[2]
    img.data[i * 4 + 3] = 255
  }
  tctx.putImageData(img, 0, 0)

  // 预览：关闭插值，放大后仍是硬边像素
  const cv = previewEl.value
  if (!cv) return
  cv.width = PREVIEW
  cv.height = PREVIEW
  const ctx = cv.getContext('2d')
  ctx.imageSmoothingEnabled = false
  ctx.clearRect(0, 0, PREVIEW, PREVIEW)
  ctx.drawImage(texCanvas, 0, 0, PREVIEW, PREVIEW)
  dataUrlSrc.value = cv.toDataURL('image/png')
}

async function save() {
  const cv = previewEl.value
  if (!cv) return
  const path = await pickSave(`material-${current.value.id}.png`)
  if (!path) return
  try {
    // toDataURL 带 data: 前缀，交给后端前统一剥掉
    await api.image.exportImage(bareB64(cv.toDataURL('image/png')), path)
    toast('已保存到 ' + path, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3500)
  }
}

watch(presetId, render)
onMounted(render)

function copy(hex) {
  navigator.clipboard?.writeText(hex).then(() => toast('已复制 ' + hex))
}
</script>

<template>
  <Page title="材质模板" sub="六种常见材质的像素纹理范式：色板 + 绘制要点 + 32×32 程序化模板">
    <div class="card">
      <div class="card-title">🧱 材质预设</div>
      <div class="row-wrap">
        <div class="segmented">
          <button
            v-for="p in PRESETS"
            :key="p.id"
            :class="{ active: p.id === presetId }"
            @click="presetId = p.id"
          >
            {{ p.icon }} {{ p.name }}
          </button>
        </div>
      </div>
    </div>

    <div class="grid-2" style="margin-top: 14px">
      <div class="card">
        <div class="card-title">
          🖼 {{ current.name }}模板
          <span class="muted" style="margin-left: auto">32×32 → 放大预览</span>
        </div>
        <div class="preview-wrap checker">
          <canvas ref="previewEl" class="pixelated"></canvas>
        </div>
        <div class="row" style="margin-top: 12px">
          <span class="badge">{{ current.icon }} {{ current.name }}</span>
          <div class="spacer"></div>
          <button class="btn btn-primary" @click="save">保存 PNG</button>
        </div>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">🎨 色板</div>
          <div class="row-wrap">
            <Swatch
              v-for="c in current.palette"
              :key="c"
              :color="c"
              :size="34"
              show-hex
              :title="c + '（点击复制）'"
              @pick="copy"
            />
          </div>
          <p class="muted" style="margin: 10px 0 0">
            从最深到最亮共 {{ current.palette.length }} 档，够用就不要多加中间色。
          </p>
        </div>

        <div class="card">
          <div class="card-title">✏️ 绘制要点</div>
          <p class="tip-text">{{ current.tips }}</p>
        </div>

        <div class="card">
          <div class="card-title">📄 当前数据</div>
          <div class="kv"><span>预设</span><span class="mono">{{ current.id }}</span></div>
          <div class="kv"><span>纹理尺寸</span><span class="mono">{{ TEX }} × {{ TEX }}</span></div>
          <div class="kv"><span>色数</span><span class="mono">{{ current.palette.length }}</span></div>
          <div class="kv">
            <span>导出</span>
            <span class="mono">{{ dataUrlSrc ? '已就绪' : '生成中…' }}</span>
          </div>
          <img v-if="dataUrlSrc" :src="dataUrlSrc" class="thumb pixelated" alt="" />
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.preview-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background: var(--preview-bg);
  padding: 10px;
}
.preview-wrap canvas {
  width: 256px;
  height: 256px;
  max-width: 100%;
  display: block;
}
.tip-text {
  margin: 0;
  line-height: 1.75;
  color: var(--text-2);
  font-size: 0.95em;
}
.thumb {
  width: 48px;
  height: 48px;
  border: 1px solid var(--border);
  border-radius: 4px;
  margin-top: 8px;
}
</style>
