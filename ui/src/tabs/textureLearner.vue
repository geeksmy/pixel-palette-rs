<script setup>
/**
 * 材质质感 —— 6 种常见材质的教学卡片 + 程序化示例纹理。
 *
 * 每种材质给：典型色板（5 色）、绘制步骤、常见错误；
 * 右侧用固定种子噪声 + 该材质色板渲染一张 32×32 的示例纹理，可放大预览。
 * 纯前端页面，不调用后端命令。
 */
import { ref, computed, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'
import Swatch from '../components/ui/Swatch.vue'
import { toast } from '../lib/state'
import { copyText } from '../lib/util'

/* ------------------------------------------------------------------ 数据 */
const MATERIALS = [
  {
    id: 'metal',
    name: '金属',
    emoji: '🔩',
    tagline: '高光窄而亮、暗部冷色偏移、反射环境色',
    colors: ['#2B2F3A', '#4A5262', '#8A93A6', '#C9D1DE', '#FFFFFF'],
    steps: [
      '先用中灰定出整体形，别一上来就上亮色。',
      '按光源方向铺一条窄而亮的高光带，宽度只占受光面的 1/6 左右。',
      '暗部整体往冷色（蓝紫）偏移一档，避免用纯黑。',
      '在朝下的边缘补一道环境反弹光，颜色取周围环境的低饱和色。',
      '最后点 1~2 个高光碎点表现镜面反射。'
    ],
    mistakes: [
      '高光画得太宽太散，金属看起来像塑料。',
      '暗部直接用黑色，丢掉金属的冷调。',
      '大面积柔和渐变，在像素画里会显得脏。'
    ],
    gen: 'metal'
  },
  {
    id: 'stone',
    name: '石头',
    emoji: '🪨',
    tagline: '中低饱和、块面分明、边缘硬',
    colors: ['#3A3A3E', '#55565C', '#74767D', '#94979E', '#B9BCC2'],
    steps: [
      '用 2~3 个块面概括大形，先分出受光面和背光面。',
      '块面边缘保持硬边，不要做柔和过渡。',
      '在块面转折处加一条更暗的窄边，强化棱角。',
      '用少量浅灰点出受光面的粗糙颗粒。',
      '整体压在中低饱和，避免任何鲜艳颜色。'
    ],
    mistakes: [
      '加太多渐变，把石头画成面团。',
      '用高饱和色（纯蓝、纯橙）当暗部。',
      '颗粒点得又密又均匀，失去块状感。'
    ],
    gen: 'stone'
  },
  {
    id: 'wood',
    name: '木头',
    emoji: '🪵',
    tagline: '纹理顺向、结疤深色、木色偏暖',
    colors: ['#4A2E1C', '#6B4326', '#8C5A33', '#B07A4A', '#D2A171'],
    steps: [
      '先铺中间调的木色作为底色。',
      '沿木纹方向画 3~5 条深浅交替的纹理线，线要有粗细变化。',
      '在纹理分叉处加一两个深色结疤，结疤外围补一圈亮色。',
      '受光面整体提亮一阶，背光面压暗一阶。',
      '最后用最暗色勾出木板边缘。'
    ],
    mistakes: [
      '纹理线完全平行等距，像印刷贴图。',
      '结疤画成规则圆形。',
      '木色饱和度拉满，整块发橙。'
    ],
    gen: 'wood'
  },
  {
    id: 'cloth',
    name: '布料',
    emoji: '🧵',
    tagline: '柔和褶皱、明度差小、软边过渡',
    colors: ['#4B4A52', '#5F5E68', '#77767F', '#918F98', '#AEACB5'],
    steps: [
      '用中间调铺满整块布，先不管褶皱。',
      '按布料下垂方向画几条柔和的明暗带，明度差控制在 2~3 阶。',
      '褶皱转折处用软边（相邻像素过渡），不要硬切。',
      '在褶皱交汇处加一点最亮的窄高光。',
      '边缘稍微提亮，表现布料的薄透感。'
    ],
    mistakes: [
      '明度差拉得太大，布看起来像金属。',
      '褶皱方向互相打架。',
      '高光画成一条笔直的线。'
    ],
    gen: 'cloth'
  },
  {
    id: 'grass',
    name: '草地',
    emoji: '🌿',
    tagline: '密集短笔触、随机明度、层次分明',
    colors: ['#24401C', '#35602A', '#4A7F38', '#63A047', '#8CC46A'],
    steps: [
      '先铺最深的一层草色作为底。',
      '用中绿色画密集的短笔触（每笔 1~2 像素），方向略微倾斜。',
      '随机挑约 1/5 的笔触用亮一阶的绿，制造明度跳动。',
      '在底部加一层更暗的绿表现阴影。',
      '少量点缀黄绿色的小花或枯草，打破单调。'
    ],
    mistakes: [
      '笔触又长又稀，像划痕。',
      '整片只用一种绿。',
      '亮色均匀分布，失去随机感。'
    ],
    gen: 'grass'
  },
  {
    id: 'water',
    name: '水面',
    emoji: '🌊',
    tagline: '水平条纹、高光破碎、远处密近处宽',
    colors: ['#123A5A', '#1C5A80', '#2E86A8', '#57B4C9', '#A8E0E8'],
    steps: [
      '先用中间调的蓝铺满水面。',
      '沿水平方向画深浅交替的条纹，条纹要断续、不要贯通整幅。',
      '在条纹断口处点 1~2 像素的亮色，表现破碎的高光。',
      '远处（画面上方）条纹更密更窄，近处更宽。',
      '用最暗的蓝勾几条深水纹，增加层次。'
    ],
    mistakes: [
      '高光连成一条直线。',
      '条纹斜着画，失去水平感。',
      '整片水面只有一种亮度。'
    ],
    gen: 'water'
  }
]

const current = ref(MATERIALS[0])
const seed = ref(20261128)
const zoom = ref(8) // 8x → 256px
const canvas = ref(null)

const ZOOMS = [4, 8, 12]

/* --------------------------------------------------------- 随机 / 噪声 */
/** 二维整数哈希 → 0..1，用作逐像素噪声 */
function hash2(x, y, s) {
  let h = Math.imul(x + 1, 374761393) ^ Math.imul(y + 1, 668265263) ^ Math.imul(s, 69069)
  h = Math.imul(h ^ (h >>> 13), 1274126177)
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296
}

/** 4×4 Bayer 矩阵：少量有序抖动，让色阶过渡更像手绘像素画 */
const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]

function quantIndex(v, n, x, y) {
  const t = (BAYER[(y % 4) * 4 + (x % 4)] + 0.5) / 16
  const idx = Math.floor(v * n + (t - 0.5) * 0.85)
  return Math.max(0, Math.min(n - 1, idx))
}

/* ------------------------------------------------------- 各材质的明度场 */
/** 每个生成器返回 0..1 的明度值；色相交给材质色板决定 */
const GENERATORS = {
  metal(x, y, n, s) {
    const bandY = 13 + Math.sin(x * 0.18 + s * 0.001) * 5
    const d = Math.abs(y - bandY)
    // 窄高光带 + 下方暗部 + 细碎反光
    let v = 0.42 + 0.1 * hash2(x, y, s)
    if (d < 1.1) v = 0.97
    else if (d < 2.6) v = 0.78
    else if (y > bandY) v = 0.3 + 0.1 * hash2(x, y, s + 7)
    if (hash2(x, y, s + 31) > 0.965) v = 1
    // 竖向拉丝
    if (x % 7 === 0) v -= 0.05
    return v
  },
  stone(x, y, n, s) {
    const cellX = Math.floor((x + (y % 8) * 1.2) / 7)
    const cellY = Math.floor(y / 8)
    const base = 0.28 + 0.45 * hash2(cellX, cellY, s)
    let v = base + (hash2(x, y, s + 3) - 0.5) * 0.16
    // 块面边缘压暗，形成硬边
    const inEdge = (x + (y % 8)) % 7 === 0 || y % 8 === 0
    if (inEdge) v -= 0.22
    return v
  },
  wood(x, y, n, s) {
    const warp = Math.sin(y * 0.45 + s * 0.01) * 1.4
    let v = 0.52 + 0.3 * Math.sin((x + warp) * 0.55)
    // 结疤
    const kx = 19
    const ky = 14
    const kd = Math.hypot(x - kx, (y - ky) * 1.3)
    if (kd < 3.4) v = kd < 1.6 ? 0.08 : 0.85 - kd * 0.1
    v += (hash2(x, y, s) - 0.5) * 0.07
    return v
  },
  cloth(x, y, n, s) {
    let v =
      0.48 +
      0.16 * Math.sin(x * 0.42 + 1.1 * Math.sin(y * 0.14 + s * 0.01)) +
      0.06 * Math.sin(y * 0.9 + 2.0)
    v += (hash2(x, y, s) - 0.5) * 0.05
    return v
  },
  grass(x, y, n, s) {
    const blade = Math.sin(x * 1.9 + y * 0.7 + s * 0.02) * 0.5 + 0.5
    let v = 0.28 + 0.38 * blade
    // 随机亮笔触
    if (hash2(x, y, s) > 0.82) v += 0.28
    if (hash2(x, y, s + 5) > 0.93) v += 0.2
    // 底部压暗
    v -= (y / n) * 0.16
    return v
  },
  water(x, y, n, s) {
    const wob = Math.sin(x * 0.35 + s * 0.01) * 0.9
    let v = 0.5 + 0.3 * Math.sin(y * 0.95 + wob)
    // 断续：按列截断条纹
    if (hash2(Math.floor(x / 3), Math.floor(y / 2), s) > 0.72) v += 0.14
    // 破碎高光
    if (hash2(x, y, s + 11) > 0.9) v = 1
    // 远处更亮一点
    v += (1 - y / n) * 0.08
    return v
  }
}

/* ------------------------------------------------------------------ 渲染 */
function hexToRgbArr(hex) {
  const h = String(hex).replace('#', '')
  return [
    parseInt(h.slice(0, 2), 16),
    parseInt(h.slice(2, 4), 16),
    parseInt(h.slice(4, 6), 16)
  ]
}

const noCanvas = ref(false) // 运行环境不支持 canvas 时给空态

function render() {
  const c = canvas.value
  if (!c) return
  const N = 32
  c.width = N
  c.height = N
  const ctx = c.getContext('2d')
  if (!ctx) {
    noCanvas.value = true
    return
  }
  const img = ctx.createImageData(N, N)
  const pal = current.value.colors.map(hexToRgbArr)
  const gen = GENERATORS[current.value.gen]
  const s = seed.value
  for (let y = 0; y < N; y++) {
    for (let x = 0; x < N; x++) {
      const v = Math.max(0, Math.min(1, gen(x, y, N, s)))
      const [r, g, b] = pal[quantIndex(v, pal.length, x, y)]
      const o = (y * N + x) * 4
      img.data[o] = r
      img.data[o + 1] = g
      img.data[o + 2] = b
      img.data[o + 3] = 255
    }
  }
  ctx.putImageData(img, 0, 0)
}

/** 换一张：换个种子重新生成 */
function reshuffle() {
  seed.value = (seed.value * 1103515245 + 12345) % 2147483647
  render()
}

function select(m) {
  current.value = m
  nextTick(render)
}

async function copy(hex) {
  if (await copyText(hex)) toast('已复制 ' + hex)
  else toast('复制失败')
}

const canvasStyle = computed(() => ({
  width: 32 * zoom.value + 'px',
  height: 32 * zoom.value + 'px'
}))

onMounted(render)
</script>

<template>
  <Page title="材质质感" icon="🎨" sub="6 种常见材质的色板、绘制步骤与常见错误，附程序化示例纹理">
    <!-- 材质切换 -->
    <div class="mat-grid">
      <button
        v-for="m in MATERIALS"
        :key="m.id"
        class="mat"
        :class="{ active: m.id === current.id }"
        @click="select(m)"
      >
        <span class="mat-emoji">{{ m.emoji }}</span>
        <span class="mat-name">{{ m.name }}</span>
        <span class="mat-tag">{{ m.tagline }}</span>
      </button>
    </div>

    <div class="grid-2" style="margin-top: 14px">
      <!-- 左：教学 -->
      <div class="col">
        <div class="card">
          <div class="card-title">{{ current.emoji }} {{ current.name }} · 典型色板</div>
          <div class="row-wrap">
            <Swatch
              v-for="c in current.colors"
              :key="c"
              :color="c"
              :size="34"
              show-hex
              @pick="copy"
            />
          </div>
          <p class="muted" style="margin: 12px 0 0">{{ current.tagline }}</p>
        </div>

        <div class="card">
          <div class="card-title">🖌 绘制步骤</div>
          <ol class="steps">
            <li v-for="(s, i) in current.steps" :key="i">{{ s }}</li>
          </ol>
        </div>

        <div class="card">
          <div class="card-title">⚠️ 常见错误</div>
          <ul class="mistakes">
            <li v-for="(m, i) in current.mistakes" :key="i">{{ m }}</li>
          </ul>
        </div>
      </div>

      <!-- 右：示例纹理 -->
      <div class="card">
        <div class="card-title">
          🧪 示例纹理（32×32）
          <span class="spacer"></span>
          <button class="btn btn-sm" @click="reshuffle">换一张</button>
        </div>
        <div v-if="noCanvas" class="empty">
          <div class="big">🖼</div>
          <div>当前环境不支持 canvas</div>
          <div class="muted">示例纹理无法生成，左侧的文字步骤仍可参考</div>
        </div>
        <div v-else class="preview checker">
          <canvas ref="canvas" class="tex pixelated" :style="canvasStyle"></canvas>
        </div>
        <div class="row" style="margin-top: 12px">
          <span class="muted">放大</span>
          <div class="segmented">
            <button
              v-for="z in ZOOMS"
              :key="z"
              :class="{ active: z === zoom }"
              @click="zoom = z"
            >
              {{ z }}×
            </button>
          </div>
          <span class="spacer"></span>
          <span class="value-chip mono">seed {{ seed }}</span>
        </div>
        <p class="muted" style="margin: 12px 0 0; line-height: 1.6">
          示例用固定种子的值噪声生成明度场，再用该材质的 5 色板做有序抖动量化 ——
          重点看「色板只有 5 色，但明暗层次依然成立」。
        </p>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.mat-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(158px, 1fr));
  gap: 10px;
}
.mat {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  text-align: left;
  padding: 10px 12px;
  background: var(--card);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  cursor: pointer;
  transition: border-color 0.12s, background 0.12s;
}
.mat:hover {
  border-color: var(--accent);
  background: var(--hover-bg);
}
.mat.active {
  border-color: var(--accent);
  background: var(--accent-soft);
}
html[data-theme='dark'] .mat.active {
  background: var(--hover-bg);
}
.mat-emoji {
  font-size: 1.35em;
  line-height: 1.1;
}
.mat-name {
  font-weight: 600;
  color: var(--text);
}
.mat-tag {
  font-size: 11.5px;
  color: var(--text-dim);
  line-height: 1.45;
}
.steps,
.mistakes {
  margin: 0;
  padding-left: 20px;
  line-height: 1.85;
  color: var(--text-2);
  font-size: 12.8px;
}
.mistakes {
  padding-left: 18px;
  list-style: '✕ ';
}
.mistakes li {
  padding-left: 4px;
}
.preview {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 12px;
  border-radius: 8px;
  min-height: 180px;
}
.tex {
  display: block;
  border-radius: 4px;
  border: 1px solid var(--border);
  image-rendering: pixelated;
}
</style>
