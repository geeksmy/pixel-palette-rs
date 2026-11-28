<script setup>
/**
 * 📏 尺寸计算器 —— 画布尺寸换算、像素密度、打印与导出尺寸。
 */
import { ref, computed, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast, state } from '../lib/state'

const MODE = [
  { id: 'scale', name: '倍率换算' },
  { id: 'target', name: '目标尺寸' },
  { id: 'print', name: '打印尺寸' },
]
const PRESETS = [
  { name: '16×16 图标', w: 16, h: 16 },
  { name: '32×32 小怪', w: 32, h: 32 },
  { name: '48×48 头像', w: 48, h: 48 },
  { name: '64×64 中型', w: 64, h: 64 },
  { name: '128×128 场景', w: 128, h: 128 },
  { name: '192×192 立绘', w: 192, h: 192 },
  { name: '256×256 大图', w: 256, h: 256 },
  { name: '320×180 横版', w: 320, h: 180 },
  { name: '1920×1080 壁纸', w: 1920, h: 1080 },
]

const mode = ref('scale')
const srcW = ref(32)
const srcH = ref(32)
const factor = ref(4)
const targetW = ref(128)
const targetH = ref(128)
const keepAspect = ref(true)
const dpi = ref(72) // 打印用 DPI
const printW = ref(10) // 厘米
const printH = ref(10)

/** 倍率换算结果 */
const scaled = computed(() => ({
  w: Math.round(srcW.value * factor.value),
  h: Math.round(srcH.value * factor.value),
}))

/** 目标尺寸反推倍率 */
const inverse = computed(() => {
  const fx = targetW.value / (srcW.value || 1)
  const fy = targetH.value / (srcH.value || 1)
  const uniform = Math.abs(fx - fy) < 0.001
  return {
    fx: Math.round(fx * 1000) / 1000,
    fy: Math.round(fy * 1000) / 1000,
    uniform,
    note: uniform ? '横纵一致，是整数倍缩放' : '横纵倍率不同，会拉伸变形',
  }
})

/** 打印尺寸：像素 / DPI * 2.54 = 厘米 */
const printInfo = computed(() => {
  const cw = (srcW.value / (dpi.value || 1)) * 2.54
  const ch = (srcH.value / (dpi.value || 1)) * 2.54
  return {
    cw: Math.round(cw * 10) / 10,
    ch: Math.round(ch * 10) / 10,
    needW: Math.round((printW.value / 2.54) * dpi.value),
    needH: Math.round((printH.value / 2.54) * dpi.value),
  }
})

/** 像素数统计 */
const pixels = computed(() => {
  const w = mode.value === 'scale' ? scaled.value.w : mode.value === 'target' ? targetW.value : srcW.value
  const h = mode.value === 'scale' ? scaled.value.h : mode.value === 'target' ? targetH.value : srcH.value
  const n = w * h
  return {
    n,
    text: n > 1000000 ? (n / 1000000).toFixed(2) + ' M' : n.toLocaleString('zh-CN'),
    kb: Math.round((n * 4) / 1024),
  }
})

/** 常见缩放倍率阶梯 */
const LADDER = [1, 2, 3, 4, 5, 6, 8, 10, 12, 16]
const ladder = computed(() =>
  LADDER.map((f) => ({
    f,
    w: srcW.value * f,
    h: srcH.value * f,
    ok: srcW.value * f <= 4096 && srcH.value * f <= 4096,
  }))
)

function applyPreset(p) {
  srcW.value = p.w
  srcH.value = p.h
  if (keepAspect.value) targetH.value = Math.round((targetW.value * p.h) / p.w)
}

// 保持比例：改宽时联动高
watch(targetW, (v) => {
  if (!keepAspect.value) return
  targetH.value = Math.max(1, Math.round((v * srcH.value) / (srcW.value || 1)))
})
watch(srcW, () => {
  if (keepAspect.value && mode.value === 'target') {
    targetH.value = Math.max(1, Math.round((targetW.value * srcH.value) / (srcW.value || 1)))
  }
})

const tabs = computed(() => [
  { label: '画布', value: `${srcW.value} × ${srcH.value}` },
  { label: '像素', value: pixels.value.text },
  { label: '预计内存', value: pixels.value.kb + ' KB' },
])

function copyResult() {
  const w = mode.value === 'scale' ? scaled.value.w : mode.value === 'target' ? targetW.value : srcW.value
  const h = mode.value === 'scale' ? scaled.value.h : mode.value === 'target' ? targetH.value : srcH.value
  const txt = `${w} × ${h}`
  navigator.clipboard
    .writeText(txt)
    .then(() => toast('已复制 ' + txt))
    .catch(() => toast('复制失败'))
}

function sendToDim() {
  // 把当前画布参数留在 sessionStorage，并在剪贴板里放一份文字版，方便粘到别处
  try {
    sessionStorage.setItem('pp.dim.payload', JSON.stringify({ w: srcW.value, h: srcH.value, dpi: dpi.value }))
  } catch {
    /* 存储不可用不影响主流程 */
  }
  navigator.clipboard
    ?.writeText(`${srcW.value} × ${srcH.value} @ ${dpi.value} DPI`)
    .then(() => toast(`已复制 ${srcW.value} × ${srcH.value} @ ${dpi.value} DPI`))
    .catch(() => toast('复制失败'))
}

/* ------------------------------------------------------------ 跨页联动 */
/**
 * 两个上游页面会往 sessionStorage 里塞东西：
 *   pp.dim.proportion —— 人体比例页发来的 { headBodyRatio, totalHeight }
 *   pp.resize.pick    —— 分辨率对照页「采用此尺寸」的裸 base64 PNG
 * 进页面时各读一次，读完即清（只消费一次）。
 */
onMounted(async () => {
  try {
    const raw = sessionStorage.getItem('pp.dim.proportion')
    if (raw) {
      sessionStorage.removeItem('pp.dim.proportion')
      const p = JSON.parse(raw)
      const h = Math.max(1, Math.round(Number(p.totalHeight) || 0))
      const ratio = Number(p.headBodyRatio) || 0
      if (h) {
        srcH.value = h
        // 头身比 → 宽度取 1:1 之外的近似（像素小人一般窄高）
        if (ratio > 0) srcW.value = Math.max(1, Math.round(h / (ratio * 2.2)))
        toast(`已载入人体比例：${ratio} 头身 / 总高 ${h}px`)
      }
    }
  } catch {
    /* 忽略 */
  }
  try {
    const b64 = sessionStorage.getItem('pp.resize.pick')
    if (b64) {
      sessionStorage.removeItem('pp.resize.pick')
      const r = await api.image.loadImagePng(b64)
      if (r?.width) {
        srcW.value = r.width
        srcH.value = r.height
        toast(`已载入分辨率对照的尺寸 ${r.width} × ${r.height}`)
      }
    }
  } catch {
    /* 忽略 */
  }
})
</script>

<template>
  <Page title="尺寸计算器" sub="画布换算、目标尺寸反推倍率、像素密度与打印尺寸">
    <div class="segmented" style="margin-bottom: 14px">
      <button v-for="m in MODE" :key="m.id" :class="['seg-btn', { on: mode === m.id }]" @click="mode = m.id">
        {{ m.name }}
      </button>
    </div>

    <div class="grid-2">
      <div class="card">
        <div class="card-title">基准画布</div>
        <div class="row gap">
          <label class="field">
            <span>宽</span>
            <input v-model.number="srcW" class="input input-sm" type="number" min="1" max="4096" />
          </label>
          <label class="field">
            <span>高</span>
            <input v-model.number="srcH" class="input input-sm" type="number" min="1" max="4096" />
          </label>
        </div>
        <div class="hsep"></div>
        <div class="hint">常用预设</div>
        <div class="chips">
          <button v-for="p in PRESETS" :key="p.name" class="chip" @click="applyPreset(p)">{{ p.name }}</button>
        </div>

        <template v-if="mode === 'scale'">
          <div class="hsep"></div>
          <label class="field">
            <span>放大倍率</span>
            <input v-model.number="factor" class="slider grow" type="range" min="1" max="16" />
            <b class="mono">{{ factor }}×</b>
          </label>
          <div class="big">
            {{ scaled.w }} <span class="x">×</span> {{ scaled.h }}
          </div>
          <div class="hint">原画 {{ srcW }}×{{ srcH }} 放大 {{ factor }} 倍后的输出尺寸</div>
        </template>

        <template v-else-if="mode === 'target'">
          <div class="hsep"></div>
          <div class="row gap">
            <label class="field">
              <span>目标宽</span>
              <input v-model.number="targetW" class="input input-sm" type="number" min="1" max="8192" />
            </label>
            <label class="field">
              <span>目标高</span>
              <input v-model.number="targetH" class="input input-sm" type="number" :disabled="keepAspect" />
            </label>
          </div>
          <label class="check" style="margin: 6px 0">
            <input v-model="keepAspect" type="checkbox" />
            <span>锁定原始比例</span>
          </label>
          <div class="big">
            {{ inverse.fx }}<span class="x">×</span>
            <template v-if="!inverse.uniform"> {{ inverse.fy }}<span class="x">×</span></template>
          </div>
          <div class="hint" :class="{ warn: !inverse.uniform }">{{ inverse.note }}</div>
        </template>

        <template v-else>
          <div class="hsep"></div>
          <label class="field">
            <span>DPI</span>
            <input v-model.number="dpi" class="input input-sm" type="number" min="24" max="600" />
          </label>
          <div class="row gap">
            <label class="field">
              <span>宽 cm</span>
              <input v-model.number="printW" class="input input-sm" type="number" min="1" max="200" />
            </label>
            <label class="field">
              <span>高 cm</span>
              <input v-model.number="printH" class="input input-sm" type="number" min="1" max="200" />
            </label>
          </div>
          <div class="big">{{ printInfo.cw }} <span class="x">×</span> {{ printInfo.ch }} <span class="unit">cm</span></div>
          <div class="hint">
            按 {{ dpi }} DPI 打印 {{ srcW }}×{{ srcH }} 约为 {{ printInfo.cw }}×{{ printInfo.ch }} cm；要打成
            {{ printW }}×{{ printH }} cm 需要 {{ printInfo.needW }}×{{ printInfo.needH }} px
          </div>
        </template>

        <div class="hsep"></div>
        <button class="btn btn-sm btn-block" @click="copyResult">复制尺寸</button>
        <button class="btn btn-sm btn-block" style="margin-top: 6px" @click="sendToDim">发送到光影推演</button>
      </div>

      <div class="card">
        <div class="card-title">倍率阶梯</div>
        <div class="table">
          <div class="tr th">
            <span>倍率</span><span>输出宽×高</span><span>像素数</span><span>内存</span><span></span>
          </div>
          <div v-for="r in ladder" :key="r.f" class="tr">
            <span class="mono">{{ r.f }}×</span>
            <span class="mono">{{ r.w }} × {{ r.h }}</span>
            <span class="muted">{{ (r.w * r.h).toLocaleString('zh-CN') }}</span>
            <span class="muted">{{ Math.round((r.w * r.h * 4) / 1024) }} KB</span>
            <span>
              <span v-if="!r.ok" class="badge badge-warn">偏大</span>
            </span>
          </div>
        </div>
        <div class="hsep"></div>
        <div class="hint">超过 4096 px 的边长部分引擎会拒绝，标「偏大」的仅作参考。</div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">换算速查</div>
      <div class="info-grid">
        <div class="info">
          <b>{{ tabs[0].value }}</b>
          <span>当前画布</span>
        </div>
        <div class="info">
          <b>{{ pixels.text }}</b>
          <span>像素总数</span>
        </div>
        <div class="info">
          <b>{{ pixels.kb }} KB</b>
          <span>RGBA 内存</span>
        </div>
        <div class="info">
          <b>{{ (srcW / srcH).toFixed(3) }}</b>
          <span>宽高比</span>
        </div>
      </div>
      <div class="hsep"></div>
      <div class="hint">倍数只取整数，非整数倍会在像素缩小时产生模糊；放大用最近邻可保持硬边。</div>
    </div>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}
.field > span:first-child {
  width: 56px;
  flex: none;
  color: var(--text-2);
  font-size: 0.9em;
}
.big {
  font-size: 1.8em;
  font-weight: 700;
  color: var(--accent);
  margin: 10px 0 4px;
}
.big .x {
  font-size: 0.6em;
  color: var(--text-dim);
  margin: 0 2px;
}
.big .unit {
  font-size: 0.45em;
  color: var(--text-2);
  margin-left: 2px;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.chip {
  border: 1px solid var(--border-soft);
  background: var(--card-2);
  color: var(--text-2);
  border-radius: 20px;
  padding: 4px 10px;
  font-size: 0.85em;
  cursor: pointer;
}
.chip:hover {
  border-color: var(--accent);
  color: var(--accent);
  background: var(--hover-bg);
}
.table .tr {
  display: grid;
  grid-template-columns: 56px 1fr 90px 74px 52px;
  gap: 8px;
  padding: 6px 4px;
  border-bottom: 1px solid var(--border-soft);
  font-size: 0.9em;
  align-items: center;
}
.table .th {
  color: var(--text-dim);
  font-size: 0.82em;
  border-bottom: 1px solid var(--border);
}
.badge-warn {
  background: var(--press-bg);
  color: var(--accent);
}
.warn {
  color: var(--accent);
}
.info-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
  gap: 10px;
}
.info {
  background: var(--card-2);
  border: 1px solid var(--border-soft);
  border-radius: 8px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.info b {
  font-size: 1.05em;
  color: var(--text);
}
.info span {
  font-size: 0.82em;
  color: var(--text-dim);
}
</style>
