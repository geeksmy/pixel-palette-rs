<script setup>
/**
 * 冷暖颜色学习 —— 教学 + 交互。
 *
 * 上半部分是色相滑块：拖动即可实时看到该色相落在哪一档冷暖和为什么。
 * 中间是五档横向对比卡。下半部分可以对一整组配色做冷暖分析并统计比例。
 */
import { ref, computed, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast, switchTab } from '../lib/state'
import { hsvToHex, hexToHsv } from '../lib/util'

/** 色相滑块默认从天蓝开始，比纯红更能体现"同一色相变明度会偏冷暖" */
const hue = ref(200)
const sat = ref(72)
const val = ref(88)
const current = ref(null)
const busy = ref(false)

/** 当前滑块对应的颜色（本地算，不往返后端） */
const hex = computed(() => hsvToHex(hue.value, sat.value, val.value))

/** 五档代表色：自己写死，避免依赖后端分类顺序 */
const TIERS = [
  { hex: '#FF5722', label: '暖色', note: '红橙黄，前进感强，适合主体与高光。' },
  { hex: '#FFB74D', label: '中性偏暖', note: '黄绿过渡带，最百搭，配哪边都不违和。' },
  { hex: '#9E9E9E', label: '中性色', note: '黑白灰没有色温，是天然的过渡与间隔色。' },
  { hex: '#64B5F6', label: '中性偏冷', note: '蓝紫中间地带，往红偏暖、往蓝偏冷。' },
  { hex: '#3F51B5', label: '冷色', note: '青蓝紫，后退感强，适合背景与阴影。' }
]
const tiers = ref(TIERS.map((t) => ({ ...t, info: null })))

/** 读取某个颜色的温度档位 */
async function tempOf(h) {
  return await api.color.colorTemperature(h)
}

async function refreshCurrent() {
  busy.value = true
  try {
    current.value = await tempOf(hex.value)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

/** 五档卡的颜色是固定的，只需在挂载时各查一次 */
async function loadTiers() {
  const out = []
  for (const t of TIERS) {
    let info = null
    try {
      info = await tempOf(t.hex)
    } catch (e) {
      console.warn(e)
    }
    out.push({ ...t, info })
  }
  tiers.value = out
}

watch([hue, sat, val], refreshCurrent)

/* ── 批量分析 ─────────────────────────────── */
const DEFAULT_LIST = '#FF8C00\n#F2C94C\n#E8E8E8\n#4A90D9\n#1E1E1E\n#7E57C2'
const listText = ref(DEFAULT_LIST)
const rows = ref([])
const listBusy = ref(false)

function parseHexList(src) {
  const parts = String(src || '')
    .split(/[\s,;，；]+/)
    .map((s) => s.trim())
    .filter(Boolean)
  const out = []
  const bad = []
  for (const p of parts) {
    let s = p.startsWith('#') ? p : '#' + p
    if (/^#[0-9a-fA-F]{3}$/.test(s)) s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3]
    if (!/^#[0-9a-fA-F]{6}$/.test(s)) {
      bad.push(p)
      continue
    }
    out.push(s.toUpperCase())
  }
  return { out, bad }
}

/** 把后端档位名归到"暖 / 中性 / 冷"三类，用于比例统计 */
function bucketOf(info) {
  if (!info || info.achromatic) return 'neutral'
  const n = info.name || ''
  if (n.includes('偏暖')) return 'warm'
  if (n.includes('偏冷')) return 'cool'
  if (n.includes('暖')) return 'warm'
  if (n.includes('冷')) return 'cool'
  return 'neutral'
}

const stats = computed(() => {
  const s = { warm: 0, neutral: 0, cool: 0, total: rows.value.length }
  for (const r of rows.value) s[bucketOf(r.info)]++
  return s
})

function ratio(k) {
  const t = stats.value.total
  return t ? Math.round((stats.value[k] / t) * 100) : 0
}

async function analyzeList() {
  const { out, bad } = parseHexList(listText.value)
  if (bad.length) toast(`忽略了 ${bad.length} 个不合法的色值`, 2600)
  if (!out.length) {
    rows.value = []
    toast('请至少填一个 #RRGGBB')
    return
  }
  listBusy.value = true
  try {
    const res = []
    for (const h of out) {
      let info = null
      try {
        info = await tempOf(h)
      } catch (e) {
        console.warn(e)
      }
      res.push({ hex: h, info })
    }
    rows.value = res
  } finally {
    listBusy.value = false
  }
}

/** 点五档卡：直接把滑块搬到那个代表色上（含饱和度/明度，中性灰也能还原） */
function useTier(hex) {
  const [h, s, v] = hexToHsv(hex)
  hue.value = h
  sat.value = s
  val.value = v
}

onMounted(() => {
  // 光影推演页可能送来一个主光色，直接站在那上面继续看
  const carried = sessionStorage.getItem('pp.temp.hex')
  if (carried && /^#[0-9a-fA-F]{6}$/.test(carried)) {
    const [h, s, v] = hexToHsv(carried)
    hue.value = h
    sat.value = s
    val.value = v
  }
  refreshCurrent()
  loadTiers()
  analyzeList()
})
</script>

<template>
  <Page title="冷暖颜色学习" sub="冷暖是相对关系：先看懂色相，再谈配色">
    <div class="grid-2">
      <!-- 色相滑块 -->
      <div class="card">
        <div class="card-title">🎚 拖动色相看档位</div>

        <div class="row" style="gap: 8px; align-items: center">
          <div class="preview grow" :style="{ background: hex }"></div>
          <span class="value-chip mono">{{ hex }}</span>
        </div>

        <div class="ctl">
          <label class="lab">色相 <b class="mono">{{ hue }}°</b></label>
          <input v-model.number="hue" class="slider hue-slider" type="range" min="0" max="360" step="1" />
        </div>
        <div class="ctl">
          <label class="lab">饱和度 <b class="mono">{{ sat }}%</b></label>
          <input v-model.number="sat" class="slider" type="range" min="0" max="100" step="1" />
        </div>
        <div class="ctl">
          <label class="lab">明度 <b class="mono">{{ val }}%</b></label>
          <input v-model.number="val" class="slider" type="range" min="0" max="100" step="1" />
        </div>

        <div v-if="current" class="verdict">
          <div class="row" style="gap: 8px; align-items: center">
            <span class="badge badge-accent">{{ current.name }}</span>
            <span class="short">{{ current.short_label }}</span>
            <span v-if="current.achromatic" class="muted">（无彩色）</span>
          </div>
          <p class="hint">{{ current.hint }}</p>
        </div>
        <div v-else class="empty">
          <span class="big">🌡</span>
          <span>{{ busy ? '计算中…' : '拖动滑块查看冷暖档位。' }}</span>
        </div>
      </div>

      <!-- 教学文字 -->
      <div class="card">
        <div class="card-title">📖 三个要点</div>
        <div class="teach">
          <div class="teach-item">
            <span class="num-badge">1</span>
            <div>
              <b>冷暖是相对关系。</b>
              没有绝对暖的颜色——同一种橙，放在蓝色旁边显得更暖，放在红色旁边反而偏中性。
              判断冷暖永远看它和谁在一起。
            </div>
          </div>
          <div class="teach-item">
            <span class="num-badge">2</span>
            <div>
              <b>同一色相，不同明度也会偏冷暖。</b>
              把橙色压暗会显出土黄般的暖，提亮到接近白则趋于中性；
              往暗部掺一点蓝紫，暗面立刻"后退"，画面就有了空气感。
            </div>
          </div>
          <div class="teach-item">
            <span class="num-badge">3</span>
            <div>
              <b>像素画里冷暖对比用来分离主体与背景。</b>
              主体给暖、背景给冷（或反过来），即使明度接近也能一眼分开；
              这比单纯加深阴影更省颜色，也更容易控制整体氛围。
            </div>
          </div>
        </div>
        <hr class="hsep" />
        <p class="muted" style="margin: 0; line-height: 1.7">
          经验比例：暖色占 60%、冷色占 30%、中性色 10% 左右比较稳；
          冷暖各占一半容易打架，除非你想要的就是这种对立感。
        </p>
      </div>
    </div>

    <!-- 五档对比 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">🌈 五档对比</div>
      <div class="tiers">
        <div v-for="t in tiers" :key="t.hex" class="tier" @click="useTier(t.hex)">
          <div class="tier-color" :style="{ background: t.hex }"></div>
          <div class="tier-name">{{ t.info ? t.info.name : t.label }}</div>
          <div class="tier-badge badge">{{ t.info ? t.info.short_label : '—' }}</div>
          <div class="tier-hex mono">{{ t.hex }}</div>
          <p class="tier-note">{{ t.note }}</p>
        </div>
      </div>
    </div>

    <!-- 批量分析 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">🔍 给你的配色做冷暖分析</div>
      <div class="grid-2">
        <div class="col">
          <textarea
            v-model="listText"
            class="textarea mono"
            rows="7"
            spellcheck="false"
            placeholder="每行一个 #RRGGBB"
          ></textarea>
          <div class="row-wrap">
            <button class="btn btn-primary" :disabled="listBusy" @click="analyzeList">
              {{ listBusy ? '分析中…' : '分析' }}
            </button>
            <button class="btn" @click="listText = DEFAULT_LIST">恢复默认</button>
          </div>
        </div>

        <!-- 比例 -->
        <div class="col">
          <div v-if="rows.length" class="mix">
            <div class="mix-bar">
              <i class="warm" :style="{ width: ratio('warm') + '%' }"></i>
              <i class="neutral" :style="{ width: ratio('neutral') + '%' }"></i>
              <i class="cool" :style="{ width: ratio('cool') + '%' }"></i>
            </div>
            <div class="mix-legend">
              <span><i class="dot warm"></i>暖 {{ stats.warm }} 色 · {{ ratio('warm') }}%</span>
              <span><i class="dot neutral"></i>中性 {{ stats.neutral }} 色 · {{ ratio('neutral') }}%</span>
              <span><i class="dot cool"></i>冷 {{ stats.cool }} 色 · {{ ratio('cool') }}%</span>
            </div>
            <p class="muted" style="margin: 6px 0 0; line-height: 1.6">
              {{ stats.warm >= stats.cool ? '整体偏暖' : '整体偏冷' }}；
              {{ Math.abs(ratio('warm') - ratio('cool')) > 40 ? '冷暖差距明显，画面调子统一但需要过渡色。' : '冷暖接近平衡，注意别让两边抢焦点。' }}
            </p>
          </div>
          <div v-else class="empty small">
            <span class="big">🧪</span>
            <span>填入颜色后点「分析」。</span>
          </div>
        </div>
      </div>

      <!-- 表格 -->
      <div v-if="rows.length" class="table-wrap">
        <table class="table">
          <thead>
            <tr>
              <th style="width: 46px">色</th>
              <th style="width: 96px">Hex</th>
              <th style="width: 100px">档位</th>
              <th>说明</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="r in rows" :key="r.hex">
              <td>
                <span class="dot-lg" :style="{ background: r.hex }"></span>
              </td>
              <td class="mono">{{ r.hex }}</td>
              <td>
                <span v-if="r.info" class="badge" :class="'t-' + bucketOf(r.info)">
                  {{ r.info.name }}
                </span>
                <span v-else class="muted">—</span>
              </td>
              <td class="advice">{{ r.info ? r.info.hint : '—' }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <div class="row-wrap" style="margin-top: 14px">
      <button class="btn" @click="switchTab(65)">去光影推演看冷暖</button>
      <button class="btn" @click="switchTab(2)">看色彩关系</button>
    </div>
  </Page>
</template>

<style scoped>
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
.preview {
  height: 96px;
  border-radius: var(--radius-card);
  border: 1px solid var(--border);
  transition: background 0.12s;
}
/* 色相条用彩虹渐变，属于内容色，不参与主题 */
.hue-slider {
  background: linear-gradient(
    to right,
    #ff0000 0%,
    #ffff00 17%,
    #00ff00 33%,
    #00ffff 50%,
    #0000ff 67%,
    #ff00ff 83%,
    #ff0000 100%
  );
}
.verdict {
  margin-top: 12px;
  padding: 10px 12px;
  background: var(--bg-alt);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
}
.short {
  font-size: 12px;
  color: var(--text-2);
}
.hint {
  margin: 6px 0 0;
  font-size: 12.5px;
  line-height: 1.65;
  color: var(--text-2);
}
.teach {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.teach-item {
  display: flex;
  gap: 10px;
  font-size: 12.5px;
  line-height: 1.7;
  color: var(--text-2);
}
.teach-item b {
  color: var(--text);
}
.num-badge {
  flex: none;
  width: 20px;
  height: 20px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-size: 11px;
  font-weight: 700;
  background: var(--accent-soft);
  color: var(--accent);
  margin-top: 1px;
}
.tiers {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 10px;
}
.tier {
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  overflow: hidden;
  background: var(--bg-alt);
  cursor: pointer;
  transition: transform 0.12s, box-shadow 0.12s;
}
.tier:hover {
  transform: translateY(-2px);
  box-shadow: var(--shadow);
}
.tier-color {
  height: 72px;
}
.tier-hex {
  font-size: 10px;
  color: var(--text-dim);
  margin: 2px 10px 0;
}
.tier-name {
  font-size: 12.5px;
  font-weight: 600;
  padding: 8px 10px 0;
}
.tier-badge {
  margin: 4px 10px 0;
  align-self: flex-start;
  display: inline-block;
}
.tier-note {
  margin: 6px 10px 10px;
  font-size: 11px;
  line-height: 1.55;
  color: var(--text-dim);
}
.mix {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.mix-bar {
  display: flex;
  height: 22px;
  border-radius: 6px;
  overflow: hidden;
  border: 1px solid var(--border-soft);
}
.mix-bar i {
  display: block;
  height: 100%;
}
/* 冷暖只用主题色深浅区分，避免写死红蓝 */
.mix-bar .warm {
  background: var(--accent);
}
.mix-bar .cool {
  background: var(--text-2);
}
.mix-bar .neutral {
  background: var(--border-strong, var(--border));
}
.mix-legend {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 14px;
  font-size: 11.5px;
  color: var(--text-2);
}
.mix-legend .dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  margin-right: 4px;
}
.dot.warm {
  background: var(--accent);
}
.dot.cool {
  background: var(--text-2);
}
.dot.neutral {
  background: var(--border-strong, var(--border));
}
.table-wrap {
  max-height: 320px;
  overflow: auto;
  margin-top: 12px;
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
}
.dot-lg {
  display: block;
  width: 20px;
  height: 20px;
  border-radius: 5px;
  border: 1px solid var(--border);
}
.advice {
  font-size: 12px;
  line-height: 1.55;
  color: var(--text-2);
}
.t-warm {
  border-color: var(--accent);
  color: var(--accent);
}
.empty.small {
  padding: 22px 10px;
}
</style>
