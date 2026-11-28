<script setup>
/**
 * 颜色基础 —— 交互式教学页，四个模块共用 .tabs 切换：
 * 1) 色相环：canvas 画 12 个色相扇区，点击看名称与 hex
 * 2) 明度/饱和度：6×6 网格，点击看 HSV 与 hex
 * 3) 冷暖：调 colorTemperature 看五档对比
 * 4) 配色关系：调 harmonyRules + harmonyPalette 画色条
 */
import { ref, computed, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { hsvToHex } from '../lib/util'

const tab = ref('hue')
const TABS = [
  { id: 'hue', name: '色相环' },
  { id: 'sv', name: '明度 / 饱和度' },
  { id: 'temp', name: '冷暖' },
  { id: 'harmony', name: '配色关系' }
]

/* ================================================================ 色相环 */
const wheel = ref(null)
/** 12 个色相扇区的名字 */
const HUE_NAMES = [
  '红', '橙红', '橙', '橙黄', '黄', '黄绿',
  '绿', '青绿', '青', '蓝', '紫', '品红'
]
const huePicked = ref(0) // 0~11

/** 取第 i 个扇区的代表色（hsvToHex 保证和色环一致） */
const hueHex = (i) => hsvToHex(i * 30, 80, 92)

/** canvas 拿不到 CSS 变量，只能手动读一次 */
function cssVar(name, fallback) {
  const v = getComputedStyle(document.documentElement).getPropertyValue(name).trim()
  return v || fallback
}

const pickedHue = computed(() => ({
  index: huePicked.value,
  name: HUE_NAMES[huePicked.value],
  angle: huePicked.value * 30,
  hex: hueHex(huePicked.value)
}))

/** 画 12 个扇区 */
function drawWheel() {
  const c = wheel.value
  if (!c) return
  const dpr = window.devicePixelRatio || 1
  const size = 240
  c.width = size * dpr
  c.height = size * dpr
  c.style.width = size + 'px'
  c.style.height = size + 'px'
  const ctx = c.getContext('2d')
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, size, size)
  const cx = size / 2
  const cy = size / 2
  const R = size / 2 - 4
  const step = (Math.PI * 2) / 12
  for (let i = 0; i < 12; i++) {
    // canvas 0 度在右侧，色相从 12 点方向开始，故整体减 90°
    const a0 = i * step - Math.PI / 2
    const a1 = a0 + step
    ctx.beginPath()
    ctx.moveTo(cx, cy)
    ctx.arc(cx, cy, R, a0, a1)
    ctx.closePath()
    ctx.fillStyle = hueHex(i)
    ctx.fill()
    if (i === huePicked.value) {
      ctx.lineWidth = 3
      ctx.strokeStyle = 'rgba(0,0,0,0.55)'
      ctx.stroke()
    } else {
      ctx.lineWidth = 1
      ctx.strokeStyle = 'rgba(0,0,0,0.15)'
      ctx.stroke()
    }
  }
  // 中心留白（跟随主题卡片色）
  ctx.beginPath()
  ctx.arc(cx, cy, R * 0.34, 0, Math.PI * 2)
  ctx.fillStyle = cssVar('--card', '#ffffff')
  ctx.fill()
  ctx.strokeStyle = 'rgba(0,0,0,0.18)'
  ctx.lineWidth = 1
  ctx.stroke()
}

function clickWheel(e) {
  const c = wheel.value
  const rect = c.getBoundingClientRect()
  const dx = e.clientX - rect.left - rect.width / 2
  const dy = e.clientY - rect.top - rect.height / 2
  const r = Math.hypot(dx, dy)
  if (r > rect.width / 2 - 4) {
    toast('点在圆环上才有颜色')
    return
  }
  // 屏幕角度 → 12 扇区索引（从 12 点顺时针）
  let ang = (Math.atan2(dy, dx) * 180) / Math.PI + 90
  if (ang < 0) ang += 360
  huePicked.value = Math.round(ang / 30) % 12
  drawWheel()
}

const goHue = (i) => {
  huePicked.value = i
  drawWheel()
}

/* ================================================================ 明度/饱和度 */
const svHue = ref(30)
const svPick = ref({ s: 3, v: 2 })
const S_STEPS = [10, 25, 40, 55, 70, 85]
const V_STEPS = [95, 82, 68, 54, 40, 26]

const svGrid = computed(() =>
  V_STEPS.map((v, vi) => S_STEPS.map((s, si) => ({ s, v, vi, si, hex: hsvToHex(svHue.value, s, v) })))
)

const svPicked = computed(() => {
  const g = svGrid.value[svPick.value.vi]?.[svPick.value.si]
  return g || { s: 0, v: 0, hex: '#000000' }
})

function pickSV(vi, si) {
  svPick.value = { vi, si }
}

/* ================================================================ 冷暖 */
const tempInput = ref('#E85D3D')
const tempResult = ref(null)
/** 五档代表色：从暖到冷 */
// 五档各取一个真正落在对应色相区间的代表色：
// 暖色 h<60 / 中性偏暖 60~90 / 冷色 90~270 / 中性偏冷 270~330 / 无彩色=中性色
const TEMP_BARS = [
  { title: '暖色', hex: '#E8542E' }, // h≈12
  { title: '中性偏暖', hex: '#B8C43C' }, // h≈65
  { title: '中性色', hex: '#9A9A9A' }, // 无彩色
  { title: '中性偏冷', hex: '#9A5FD0' }, // h≈271
  { title: '冷色', hex: '#4F7FB8' } // h≈213
]
const tempBars = ref([])

async function loadTemp() {
  try {
    // 五个代表色各查一次，保留后端返回的名称与提示
    const res = await Promise.all(
      TEMP_BARS.map(async (b) => {
        const r = await api.color.colorTemperature(b.hex).catch(() => null)
        return { ...b, api: r }
      })
    )
    tempBars.value = res
  } catch (e) {
    toast('读取色温失败：' + e, 3000)
  }
}

async function queryTemp() {
  if (!/^#?[0-9a-fA-F]{6}$/.test(tempInput.value.trim())) {
    toast('请输入 6 位 hex，如 #E85D3D')
    return
  }
  try {
    tempResult.value = await api.color.colorTemperature(tempInput.value.trim())
  } catch (e) {
    toast('查询失败：' + e, 3000)
  }
}

/* ================================================================ 配色关系 */
const HARMONY_BASE = '#E85D3D'
const harmony = ref([])
const harmonyLoading = ref(true)
const baseColor = ref(HARMONY_BASE)

async function loadHarmony() {
  harmonyLoading.value = true
  try {
    const rules = await api.color.harmonyRules()
    const withPalette = await Promise.all(
      (rules || []).map(async (r) => {
        const pal = await api.color.harmonyPalette(baseColor.value, r.id).catch(() => [])
        return { ...r, palette: pal || [] }
      })
    )
    harmony.value = withPalette
  } catch (e) {
    toast('读取配色规则失败：' + e, 3000)
  } finally {
    harmonyLoading.value = false
  }
}

function applyBase(hex) {
  baseColor.value = hex
  loadHarmony()
}

/* ================================================================ 生命周期 */
onMounted(async () => {
  await nextTick()
  drawWheel()
  loadTemp()
  loadHarmony()
})
</script>

<template>
  <Page title="颜色基础" sub="色相、明度、饱和度、冷暖、配色关系——像素画的色彩五件套">
    <div class="card">
      <div class="tabs" style="margin-bottom: 0">
        <button v-for="t in TABS" :key="t.id" :class="{ active: tab === t.id }" @click="tab = t.id">
          {{ t.name }}
        </button>
      </div>
    </div>

    <!-- ============================================ 色相环 -->
    <div v-if="tab === 'hue'" class="card" style="margin-top: 12px">
      <div class="card-title">🎡 色相环</div>
      <p class="lead">
        色相（Hue）是颜色在色环上的角度，0°~360° 一圈。像素画里说的「换一个色相」，
        通常就是沿色环转动 15°~30°，让阴影或高光微微偏色，而不是纯加黑纯加白。
      </p>

      <div class="row" style="gap: 22px; align-items: flex-start; flex-wrap: wrap">
        <div class="wheel-wrap">
          <canvas ref="wheel" @click="clickWheel"></canvas>
        </div>

        <div class="col" style="gap: 10px; min-width: 200px">
          <div class="picked">
            <div class="chip-big" :style="{ background: pickedHue.hex }"></div>
            <div class="col" style="gap: 2px">
              <span class="picked-name">{{ pickedHue.name }}</span>
              <span class="mono muted">{{ pickedHue.hex }}</span>
              <span class="muted tiny">色相角 {{ pickedHue.angle }}°</span>
            </div>
          </div>

          <div class="sw-row">
            <button
              v-for="(n, i) in HUE_NAMES"
              :key="n"
              class="hue-btn"
              :class="{ on: huePicked === i }"
              :style="{ background: hueHex(i) }"
              :title="n + ' · ' + hueHex(i)"
              @click="goHue(i)"
            ></button>
          </div>

          <div class="kv"><span>12 扇区步长</span><span class="mono">30°</span></div>
          <div class="kv"><span>饱和度 / 明度</span><span class="mono">80% / 92%</span></div>
        </div>
      </div>

      <div class="tip">💡 练习：给同一个方块配 3 个色相——主体、阴影（-20°）、高光（+15°），看看比纯黑纯白高级多少。</div>
    </div>

    <!-- ============================================ 明度 / 饱和度 -->
    <div v-else-if="tab === 'sv'" class="card" style="margin-top: 12px">
      <div class="card-title">🌗 明度与饱和度</div>
      <p class="lead">
        饱和度（S）决定颜色有多「艳」，明度（V）决定有多「亮」。
        像素画的体积感 90% 靠明度阶梯，而不是靠饱和度堆砌——把 V 拉出 4~6 档，画面就立起来了。
      </p>

      <div class="row" style="gap: 12px; align-items: center">
        <span class="muted tiny">色相基准</span>
        <input v-model.number="svHue" class="slider" style="width: 200px" type="range" min="0" max="359" step="1" />
        <span class="value-chip mono">{{ svHue }}°</span>
        <span class="chip-small" :style="{ background: hsvToHex(svHue, 80, 92) }"></span>
      </div>

      <div class="sv-wrap">
        <div class="sv-labels-y">
          <span v-for="v in V_STEPS" :key="'v' + v" class="muted tiny mono">{{ v }}%</span>
        </div>
        <div class="sv-grid">
          <div v-for="(row, vi) in svGrid" :key="vi" class="sv-row">
            <div
              v-for="cell in row"
              :key="cell.si"
              class="sv-cell"
              :class="{ on: svPick.vi === vi && svPick.si === cell.si }"
              :style="{ background: cell.hex }"
              :title="'S ' + cell.s + '% · V ' + cell.v + '%'"
              @click="pickSV(vi, cell.si)"
            ></div>
          </div>
          <div class="sv-labels-x">
            <span v-for="s in S_STEPS" :key="'s' + s" class="muted tiny mono">{{ s }}%</span>
          </div>
        </div>
      </div>

      <div class="picked" style="margin-top: 12px">
        <div class="chip-big" :style="{ background: svPicked.hex }"></div>
        <div class="col" style="gap: 2px">
          <span class="mono">H {{ svHue }} · S {{ svPicked.s }} · V {{ svPicked.v }}</span>
          <span class="mono muted">{{ svPicked.hex }}</span>
        </div>
      </div>

      <div class="tip">💡 练习：在同一列里从最上到最下取 4 格，就是一条现成的明暗阶梯，拿去做方块的高光→亮面→暗面→反光。</div>
    </div>

    <!-- ============================================ 冷暖 -->
    <div v-else-if="tab === 'temp'" class="card" style="margin-top: 12px">
      <div class="card-title">🌡 冷与暖</div>
      <p class="lead">
        暖色前进、冷色后退。像素画里最常见的用法：受光面偏暖、阴影偏冷，
        哪怕两块的明度一样，也能拉开层次。
      </p>

      <div class="temp-list">
        <div v-for="(b, i) in tempBars" :key="i" class="temp-row">
          <div class="temp-chip" :style="{ background: b.hex }"></div>
          <div class="col" style="gap: 2px; min-width: 90px">
            <span class="temp-name">{{ b.api?.name || b.title }}</span>
            <span class="mono muted tiny">{{ b.hex }}</span>
          </div>
          <div class="col grow" style="gap: 2px">
            <span class="muted tiny">{{ b.api?.badge_text || b.title }}</span>
            <span class="hint" v-if="b.api?.hint">{{ b.api.hint }}</span>
          </div>
          <span v-if="b.api?.badge_color" class="dot-badge" :style="{ background: b.api.badge_color }"></span>
        </div>
      </div>

      <div class="hsep"></div>

      <div class="row" style="gap: 10px; align-items: center; flex-wrap: wrap">
        <span class="muted tiny">查一个颜色</span>
        <ColorField v-model="tempInput" />
        <button class="btn btn-primary btn-sm" @click="queryTemp">判断冷暖</button>
      </div>

      <div v-if="tempResult" class="temp-card">
        <div class="row" style="gap: 10px; align-items: center">
          <div class="temp-chip" :style="{ background: tempInput }"></div>
          <div class="col" style="gap: 2px">
            <span class="temp-name">{{ tempResult.name }}</span>
            <span class="mono muted tiny">{{ tempInput }} · 色相 {{ Math.round(tempResult.hue) }}°</span>
          </div>
          <span class="spacer"></span>
          <span class="badge badge-accent">{{ tempResult.badge_text }}</span>
        </div>
        <p v-if="tempResult.hint" class="hint" style="margin: 8px 0 0">{{ tempResult.hint }}</p>
        <p v-if="tempResult.achromatic" class="hint" style="margin: 4px 0 0">
          这是一块低饱和的无彩色，冷暖主要由明度决定，很难从色相上判断。
        </p>
      </div>

      <div class="tip">💡 练习：画一个红色球，暗面往紫红偏、高光往橙黄偏，两者色相相差 30° 左右，球体立刻有体积。</div>
    </div>

    <!-- ============================================ 配色关系 -->
    <div v-else class="card" style="margin-top: 12px">
      <div class="card-title">🎨 配色关系</div>
      <p class="lead">
        配色关系是色环上取色的几何规则，决定了一组颜色看起来「和不和」。
        主色占 60%、辅助色 30%、点缀色 10%，是最好用的面积分配。
      </p>

      <div class="row" style="gap: 10px; align-items: center; margin-bottom: 12px">
        <span class="muted tiny">基准色</span>
        <ColorField v-model="baseColor" />
        <div class="sw-row" style="margin: 0">
          <button
            v-for="h in ['#E85D3D', '#E8B23C', '#5FA85A', '#4A7FC1', '#8A5FC1', '#C15F9B']"
            :key="h"
            class="hue-btn sm"
            :style="{ background: h }"
            :title="h"
            @click="applyBase(h)"
          ></button>
        </div>
      </div>

      <div v-if="harmonyLoading" class="muted">读取中…</div>
      <div v-else-if="!harmony.length" class="empty">
        <span class="big">🎨</span>
        <span>没有拿到配色规则</span>
      </div>

      <div v-else class="harmony-list">
        <div v-for="r in harmony" :key="r.id" class="har">
          <div class="har-head">
            <span class="har-title">{{ r.title }}</span>
            <span class="mono muted tiny">{{ r.id }}</span>
          </div>
          <p class="har-note">{{ r.note }}</p>
          <div class="bars">
            <div v-for="(p, i) in r.palette" :key="i" class="bar" :style="{ background: p.hex }" :title="p.label + ' ' + p.hex">
              <span class="bar-label">{{ p.label }}</span>
            </div>
          </div>
        </div>
      </div>

      <div class="tip">💡 练习：用「互补色」给角色配色——主色占大面积、互补色只点眼睛或武器，对比最强但不刺眼。</div>
    </div>
  </Page>
</template>

<style scoped>
.lead {
  margin: 0 0 12px;
  color: var(--text-2);
  line-height: 1.7;
}
.tiny {
  font-size: 0.85em;
}
.tip {
  margin-top: 14px;
  padding: 8px 11px;
  border-left: 3px solid var(--accent);
  background: var(--accent-soft);
  border-radius: 0 6px 6px 0;
  color: var(--text-2);
  font-size: 0.92em;
  line-height: 1.65;
}
.hint {
  color: var(--text-2);
  font-size: 0.88em;
  line-height: 1.6;
  margin: 0;
}

/* 色相环 */
.wheel-wrap {
  line-height: 0;
}
.wheel-wrap canvas {
  cursor: pointer;
  border-radius: 50%;
  box-shadow: var(--shadow);
}
.picked {
  display: flex;
  align-items: center;
  gap: 10px;
}
.chip-big {
  width: 52px;
  height: 52px;
  border-radius: 8px;
  border: 1px solid var(--border);
  flex: none;
}
.chip-small {
  width: 22px;
  height: 22px;
  border-radius: 4px;
  border: 1px solid var(--border);
  display: inline-block;
}
.picked-name {
  font-weight: 600;
  font-size: 1.05em;
}
.sw-row {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}
.hue-btn {
  width: 20px;
  height: 20px;
  border-radius: 4px;
  border: 1px solid var(--border);
  cursor: pointer;
  padding: 0;
}
.hue-btn.sm {
  width: 16px;
  height: 16px;
}
.hue-btn.on {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

/* 明暗网格 */
.sv-wrap {
  display: flex;
  gap: 6px;
  margin-top: 12px;
}
.sv-labels-y {
  display: flex;
  flex-direction: column;
  justify-content: space-around;
  padding: 1px 0 20px;
}
.sv-labels-y span {
  line-height: 1;
}
.sv-grid {
  display: flex;
  flex-direction: column;
}
.sv-row {
  display: flex;
}
.sv-cell {
  width: 34px;
  height: 26px;
  cursor: pointer;
  border: 1px solid transparent;
  box-sizing: border-box;
}
.sv-cell:hover {
  border-color: var(--accent);
}
.sv-cell.on {
  outline: 2px solid var(--accent);
  outline-offset: -3px;
}
.sv-labels-x {
  display: flex;
  gap: 0;
}
.sv-labels-x span {
  width: 34px;
  text-align: center;
  padding-top: 3px;
}

/* 冷暖 */
.temp-list {
  display: flex;
  flex-direction: column;
  gap: 7px;
}
.temp-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 7px 9px;
  border: 1px solid var(--border-soft);
  border-radius: 7px;
  background: var(--card-2);
}
.temp-chip {
  width: 38px;
  height: 38px;
  border-radius: 6px;
  border: 1px solid var(--border);
  flex: none;
}
.temp-name {
  font-weight: 600;
  font-size: 0.95em;
}
.dot-badge {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  flex: none;
}
.temp-card {
  margin-top: 12px;
  padding: 10px 12px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--card-2);
}

/* 配色关系 */
.harmony-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.har {
  padding: 9px 11px;
  border: 1px solid var(--border-soft);
  border-radius: 8px;
}
.har-head {
  display: flex;
  align-items: baseline;
  gap: 8px;
}
.har-title {
  font-weight: 600;
}
.har-note {
  margin: 4px 0 7px;
  color: var(--text-2);
  font-size: 0.9em;
  line-height: 1.6;
}
.bars {
  display: flex;
  height: 30px;
  border-radius: 5px;
  overflow: hidden;
  border: 1px solid var(--border-soft);
}
.bar {
  flex: 1;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  min-width: 0;
}
.bar-label {
  font-size: 0.68em;
  color: rgba(0, 0, 0, 0.62);
  background: rgba(255, 255, 255, 0.55);
  border-radius: 3px;
  padding: 0 4px;
  margin-bottom: 2px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 100%;
}
</style>
