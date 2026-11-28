<script setup>
/**
 * 调色板健康度 —— 给一组颜色打分，指出重复、脏色与明度/色相覆盖问题。
 *
 * 输入可以从内置色板载入，也可以直接粘贴 hex；分析结果顶部是大号分数，
 * 下面拆成六个指标卡 + 重复色对 / 脏色展示 + 问题与建议两列。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast, switchTab } from '../lib/state'
import { copyText } from '../lib/util'

const DEFAULT = ['#FF8C00', '#1E1E1E', '#4A90D9', '#F2C94C', '#E8E8E8', '#C0392B'].join('\n')

const text = ref(DEFAULT)
const result = ref(null)
const busy = ref(false)
const palettes = ref([])
const picked = ref('')

/** 解析 textarea：换行 / 逗号 / 空白都算分隔，3 位补全成 6 位 */
function parseHexList(src) {
  const parts = String(src || '')
    .split(/[\s,;，；]+/)
    .map((s) => s.trim())
    .filter(Boolean)
  const out = []
  let bad = 0
  for (const p of parts) {
    let s = p.startsWith('#') ? p : '#' + p
    if (/^#[0-9a-fA-F]{3}$/.test(s)) s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3]
    if (!/^#[0-9a-fA-F]{6}$/.test(s)) {
      bad++
      continue
    }
    out.push(s.toUpperCase())
  }
  return { out, bad }
}

async function analyze() {
  const { out, bad } = parseHexList(text.value)
  if (bad) toast(`忽略了 ${bad} 个不合法的色值`, 2600)
  if (!out.length) {
    result.value = null
    toast('请至少填一个 #RRGGBB')
    return
  }
  busy.value = true
  try {
    result.value = await api.palette.paletteHealth(out)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

async function loadPalettes() {
  try {
    palettes.value = (await api.palette.paletteAll()) || []
  } catch (e) {
    console.warn(e)
  }
}

/** 从下拉里选一套内置色板填进 textarea */
function fillFromPalette() {
  const p = palettes.value.find((x) => x.id === picked.value)
  if (!p) return
  text.value = p.colors.join('\n')
  analyze()
}

/** 分数颜色只在进度条上体现，其余保持主题变量 */
const score = computed(() => result.value?.score ?? 0)
const gradeClass = computed(() => {
  const g = String(result.value?.grade || '')
  if (/A|优秀/.test(g)) return 'good'
  if (/B|良好/.test(g)) return 'ok'
  if (/C|一般/.test(g)) return 'warn'
  return 'bad'
})

/** 点色块只做复制，不覆盖用户正在编辑的输入 */
async function useSwatch(hex) {
  if (await copyText(hex)) toast('已复制 ' + hex)
  else toast('复制失败')
}

onMounted(() => {
  loadPalettes()
  analyze()
})
</script>

<template>
  <Page title="调色板健康度" sub="检查一组颜色的重复、脏色与明度/色相覆盖是否够用">
    <div class="grid-2">
      <!-- 输入 -->
      <div class="card">
        <div class="card-title">📋 输入调色板</div>
        <textarea
          v-model="text"
          class="textarea mono"
          rows="8"
          spellcheck="false"
          placeholder="#FF8C00&#10;#1E1E1E&#10;也可以逗号分隔"
        ></textarea>
        <div class="row-wrap" style="margin-top: 10px">
          <button class="btn btn-primary" :disabled="busy" @click="analyze">
            {{ busy ? '分析中…' : '分析' }}
          </button>
          <button class="btn" @click="text = DEFAULT">恢复默认</button>
        </div>

        <hr class="hsep" />
        <div class="row-wrap">
          <select v-model="picked" class="input" style="flex: 1; min-width: 160px">
            <option value="">从内置色板载入…</option>
            <option v-for="p in palettes" :key="p.id" :value="p.id">
              {{ p.name }}（{{ p.colors.length }} 色）
            </option>
          </select>
          <button class="btn btn-sm" :disabled="!picked" @click="fillFromPalette">载入</button>
        </div>
      </div>

      <!-- 分数 -->
      <div class="card">
        <div class="card-title">🏅 健康度</div>
        <div v-if="result" class="col" style="gap: 12px">
          <div class="score-row">
            <div class="score-num" :class="gradeClass">{{ result.score }}</div>
            <div class="col" style="gap: 4px">
              <span class="badge badge-accent grade" :class="gradeClass">{{ result.grade }}</span>
              <span class="muted">{{ result.count }} 色 · {{ result.unique }} 个唯一色</span>
            </div>
          </div>
          <div class="progress">
            <i :style="{ width: Math.max(0, Math.min(100, score)) + '%' }"></i>
          </div>
          <p class="muted" style="margin: 0; line-height: 1.6">
            分数综合了重复率、明度层次、色相跨度与脏色数量；60 分以下通常说明这组颜色撑不起一张完整的图。
          </p>
        </div>
        <div v-else class="empty">
          <span class="big">🎯</span>
          <span>{{ busy ? '分析中…' : '填入颜色后点「分析」查看分数。' }}</span>
        </div>
      </div>
    </div>

    <template v-if="result">
      <!-- 六指标 -->
      <div class="card" style="margin-top: 14px">
        <div class="card-title">📐 指标</div>
        <div class="metrics">
          <div class="metric">
            <div class="kv"><span>色数</span><span class="mono">{{ result.count }}</span></div>
          </div>
          <div class="metric">
            <div class="kv"><span>唯一色</span><span class="mono">{{ result.unique }}</span></div>
          </div>
          <div class="metric">
            <div class="kv"><span>明度跨度</span><span class="mono">{{ result.value_spread }} / 255</span></div>
          </div>
          <div class="metric">
            <div class="kv"><span>色相跨度</span><span class="mono">{{ result.hue_spread }}°</span></div>
          </div>
          <div class="metric">
            <div class="kv"><span>重复色对</span><span class="mono">{{ result.duplicate_pairs?.length || 0 }}</span></div>
          </div>
          <div class="metric">
            <div class="kv"><span>脏色数</span><span class="mono">{{ result.muddy_colors?.length || 0 }}</span></div>
          </div>
        </div>
      </div>

      <div class="grid-2" style="margin-top: 14px">
        <!-- 重复色对 -->
        <div class="card">
          <div class="card-title">🧬 过于接近的色对</div>
          <div v-if="result.duplicate_pairs?.length" class="col">
            <div v-for="(pair, i) in result.duplicate_pairs" :key="i" class="pair">
              <Swatch :color="pair[0]" :size="26" :title="pair[0]" @pick="useSwatch" />
              <span class="mono">{{ pair[0] }}</span>
              <span class="muted">↔</span>
              <Swatch :color="pair[1]" :size="26" :title="pair[1]" @pick="useSwatch" />
              <span class="mono">{{ pair[1] }}</span>
            </div>
          </div>
          <p v-else class="muted">没有过于接近的颜色，区分度不错。</p>
        </div>

        <!-- 脏色 -->
        <div class="card">
          <div class="card-title">🌫 脏色 / 灰浊色</div>
          <div v-if="result.muddy_colors?.length" class="row-wrap">
            <div v-for="c in result.muddy_colors" :key="c" class="muddy">
              <Swatch :color="c" :size="30" :title="c" @pick="useSwatch" />
              <span class="mono">{{ c }}</span>
            </div>
          </div>
          <p v-else class="muted">没有明显的灰浊色，饱和度分布健康。</p>
          <p class="muted" style="margin: 8px 0 0; line-height: 1.6">
            脏色通常指饱和度低又没到纯灰、明度还卡在中间的颜色；用它们做大面积底色容易显得发闷。
          </p>
        </div>
      </div>

      <div class="grid-2" style="margin-top: 14px">
        <div class="card">
          <div class="card-title">⚠️ 问题</div>
          <ul v-if="result.issues?.length" class="list bad">
            <li v-for="(s, i) in result.issues" :key="i">{{ s }}</li>
          </ul>
          <p v-else class="muted">没有发现明显问题。</p>
        </div>
        <div class="card">
          <div class="card-title">💡 建议</div>
          <ul v-if="result.tips?.length" class="list good">
            <li v-for="(s, i) in result.tips" :key="i">{{ s }}</li>
          </ul>
          <p v-else class="muted">保持当前配置即可。</p>
        </div>
      </div>

      <div class="row-wrap" style="margin-top: 14px">
        <button class="btn" @click="switchTab(37)">去配色灵感找更多</button>
        <button class="btn" @click="switchTab(2)">看色彩关系</button>
      </div>
    </template>
  </Page>
</template>

<style scoped>
.score-row {
  display: flex;
  align-items: center;
  gap: 14px;
}
.score-num {
  font-size: 3em;
  font-weight: 700;
  line-height: 1;
  font-variant-numeric: tabular-nums;
  color: var(--text);
}
.grade {
  align-self: flex-start;
}
/* 分数色只用主题色系，避免写死语义色 */
.score-num.good,
.grade.good {
  color: var(--accent);
}
.score-num.ok {
  color: var(--text);
}
.score-num.warn {
  color: var(--text-2);
}
.score-num.bad {
  color: var(--text-dim);
}
.metrics {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px 14px;
}
.metric {
  background: var(--bg-alt);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
  padding: 6px 10px;
}
.pair {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
}
.muddy {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  font-size: 10.5px;
  color: var(--text-dim);
}
.list {
  margin: 0;
  padding-left: 18px;
  font-size: 12.5px;
  line-height: 1.75;
  color: var(--text-2);
}
.list.bad li::marker {
  color: var(--accent);
}
.list.good li::marker {
  color: var(--accent);
}
</style>
