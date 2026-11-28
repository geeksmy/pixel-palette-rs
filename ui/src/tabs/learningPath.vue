<script setup>
/**
 * 学习路线 —— 把 29 个技能按 level 1~5 分成五个阶段纵向排列。
 * 状态：已掌握（已解锁且已通过）/ 可练习（已解锁未通过）/ 未解锁（显示前置要求）。
 * 分类用不同边框色区分，点击卡片展开 hint 与通过阈值。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { pct } from '../lib/util'

const skills = ref([])
const loading = ref(true)
const openId = ref('')
const filterCat = ref('')

/** 分类 → 色相，只用来生成边框色（用 hsl，仍属主题外的强调色，克制使用） */
const CAT_HUE = {
  基础: 210,
  轮廓: 265,
  明暗: 45,
  颜色: 330,
  细节: 165,
  场景: 95,
  动画: 20,
  进阶: 285
}
const CAT_ALL = ['基础', '轮廓', '明暗', '颜色', '细节', '场景', '动画', '进阶']
const LEVEL_TITLE = {
  1: '入门：先把手感练出来',
  2: '基础：形状与明暗',
  3: '进阶：颜色与细节',
  4: '综合：场景与动画',
  5: '精进：风格与效率'
}

/** 排序：level → 分类顺序 → 名称 */
const CAT_ORDER = Object.fromEntries(CAT_ALL.map((c, i) => [c, i]))

const sorted = computed(() =>
  [...skills.value].sort(
    (a, b) =>
      Number(a.level) - Number(b.level) ||
      (CAT_ORDER[a.category] ?? 99) - (CAT_ORDER[b.category] ?? 99) ||
      String(a.id).localeCompare(String(b.id))
  )
)

/** 按 level 分组为 5 个阶段 */
const stages = computed(() => {
  const out = []
  for (let lv = 1; lv <= 5; lv++) {
    const list = sorted.value.filter((s) => Number(s.level) === lv && (!filterCat.value || s.category === filterCat.value))
    if (!list.length && filterCat.value) continue
    out.push({ level: lv, title: LEVEL_TITLE[lv] || `阶段 ${lv}`, list })
  }
  return out
})

/** 总进度：已掌握 / 总数 */
const total = computed(() => skills.value.length)

const masteredCount = computed(
  () => skills.value.filter((s) => isPassed(s)).length
)

const progressPct = computed(() => (total.value ? (masteredCount.value / total.value) * 100 : 0))

/** 已通过：progress.passed 或 best_accuracy 达到阈值（两者都是 0~1 的小数） */
function isPassed(s) {
  const th = Number(s.pass_threshold ?? 0.85)
  const p = s.progress || {}
  if (p.passed === true) return true
  const best = Number(p.best_accuracy ?? 0)
  return best > 0 && best >= th
}

/** 0~1 的小数阈值 → 显示用的百分数 */
const thPct = (s) => Math.round(Number(s.pass_threshold ?? 0) * 100)

function stateOf(s) {
  if (!s.unlocked) return 'locked'
  return isPassed(s) ? 'done' : 'ready'
}

const STATE_META = {
  done: { text: '已掌握', cls: 'st-done' },
  ready: { text: '可练习', cls: 'st-ready' },
  locked: { text: '未解锁', cls: 'st-locked' }
}

function borderStyle(cat) {
  const h = CAT_HUE[cat] ?? 210
  return { borderLeftColor: `hsl(${h} 60% 55%)` }
}

function toggle(s) {
  openId.value = openId.value === s.id ? '' : s.id
}

/** 前置技能名（prereq 是 Vec<String>） */
function prereqText(s) {
  const ids = Array.isArray(s.prereq) ? s.prereq : s.prereq ? [s.prereq] : []
  if (!ids.length) return ''
  return ids
    .map((id) => {
      const p = skills.value.find((x) => x.id === id)
      return p ? p.name : String(id)
    })
    .join('、')
}

/** 该技能当前最好成绩 */
function bestText(s) {
  const b = Number(s.progress?.best_accuracy ?? 0)
  return b > 0 ? pct(b, 0) : '还没练过'
}

onMounted(async () => {
  try {
    skills.value = (await api.store.skills()) || []
  } catch (e) {
    toast('读取技能失败：' + e, 3000)
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <Page title="学习路线" sub="29 个技能分五个阶段，从基础握笔一路练到风格化的场景与动画">
    <!-- 总进度 -->
    <div class="card">
      <div class="row" style="align-items: baseline; gap: 10px">
        <span class="card-title" style="margin: 0">总体进度</span>
        <span class="spacer"></span>
        <span class="mono muted">{{ masteredCount }} / {{ total }} 已掌握</span>
      </div>
      <div class="progress" style="margin-top: 8px">
        <i :style="{ width: progressPct.toFixed(1) + '%' }"></i>
      </div>
      <div class="row-wrap" style="margin-top: 10px">
        <div class="segmented">
          <button :class="{ active: filterCat === '' }" @click="filterCat = ''">全部分类</button>
          <button v-for="c in CAT_ALL" :key="c" :class="{ active: filterCat === c }" @click="filterCat = c">{{ c }}</button>
        </div>
      </div>
    </div>

    <div v-if="loading" class="muted" style="margin-top: 14px">读取中…</div>

    <div v-else-if="!skills.length" class="empty" style="margin-top: 14px">
      <span class="big">🗺</span>
      <span>还没有技能数据，先去后端初始化技能表。</span>
    </div>

    <template v-else>
      <div v-for="st in stages" :key="st.level" class="stage">
        <div class="stage-head">
          <span class="lv">Lv.{{ st.level }}</span>
          <span class="stage-title">{{ st.title }}</span>
          <span class="spacer"></span>
          <span class="muted tiny">{{ st.list.filter((s) => isPassed(s)).length }} / {{ st.list.length }}</span>
        </div>

        <div v-if="!st.list.length" class="empty small">
          <span>这个阶段还没有技能</span>
        </div>

        <div v-else class="skills">
          <div
            v-for="s in st.list"
            :key="s.id"
            class="skill"
            :class="[stateOf(s), { open: openId === s.id }]"
            :style="borderStyle(s.category)"
            @click="toggle(s)"
          >
            <div class="sk-head">
              <span class="sk-name">{{ s.name }}</span>
              <span class="badge">{{ s.category }}</span>
              <span class="spacer"></span>
              <span class="badge" :class="STATE_META[stateOf(s)].cls">{{ STATE_META[stateOf(s)].text }}</span>
            </div>

            <div v-if="stateOf(s) === 'locked'" class="req">
              前置：{{ s.requirement || prereqText(s) || '完成上一阶段' }}
            </div>

            <div class="sk-meta muted tiny">
              最好成绩 {{ bestText(s) }} · 通过线 {{ thPct(s) }}%
              <span v-if="stateOf(s) === 'done'"> · {{ s.progress?.attempt_count || 0 }} 次练习</span>
            </div>

            <!-- 展开详情 -->
            <div v-if="openId === s.id" class="sk-more">
              <div class="row" style="align-items: center; gap: 8px">
                <span class="muted tiny">通过阈值</span>
                <div class="progress grow" style="max-width: 220px">
                  <i :style="{ width: Math.min(100, thPct(s)) + '%' }"></i>
                </div>
                <span class="value-chip mono">{{ thPct(s) }}%</span>
              </div>
              <div class="row" style="gap: 8px; margin-top: 6px">
                <span class="muted tiny">当前最好</span>
                <span class="mono tiny">{{ bestText(s) }}</span>
              </div>
              <p v-if="s.hint" class="hint">💡 {{ s.hint }}</p>
              <p v-else class="hint muted">这个技能还没写提示。</p>
              <div v-if="s.prereq" class="muted tiny" style="margin-top: 4px">
                前置技能：{{ prereqText(s) }}
              </div>
            </div>
          </div>
        </div>
      </div>
    </template>
  </Page>
</template>

<style scoped>
/* 状态语义色（主题里没有绿/橙，只能在这里定义一次） */
.stage, .skills {
  --ok: hsl(145 55% 42%);
  --warn: hsl(32 90% 52%);
  --on-solid: #fff;
}
.tiny {
  font-size: 0.85em;
}
.stage {
  margin-top: 18px;
}
.stage-head {
  display: flex;
  align-items: baseline;
  gap: 8px;
  margin-bottom: 8px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--border-soft);
}
.lv {
  font-family: ui-monospace, Menlo, Consolas, monospace;
  font-size: 0.82em;
  color: var(--accent-ink);
  background: var(--accent);
  padding: 1px 7px;
  border-radius: 10px;
  font-weight: 600;
}
.stage-title {
  font-weight: 600;
}

.skills {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 8px;
}
.skill {
  border: 1px solid var(--border-soft);
  border-left: 4px solid var(--border);
  border-radius: 8px;
  background: var(--card);
  padding: 9px 11px;
  cursor: pointer;
  transition: background 0.12s, border-color 0.12s;
}
.skill:hover {
  background: var(--hover-bg);
}
.skill.open {
  background: var(--card-2);
  box-shadow: var(--shadow);
}
.skill.locked {
  opacity: 0.72;
}
.sk-head {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}
.sk-name {
  font-weight: 600;
}
.sk-meta {
  margin-top: 5px;
}
.req {
  margin-top: 5px;
  font-size: 0.88em;
  color: var(--text-2);
  padding: 3px 7px;
  border-left: 2px solid var(--border);
  background: var(--bg-alt);
  border-radius: 0 4px 4px 0;
}
.sk-more {
  margin-top: 9px;
  padding-top: 8px;
  border-top: 1px dashed var(--border-soft);
}
.hint {
  margin: 7px 0 0;
  font-size: 0.9em;
  line-height: 1.65;
  color: var(--text-2);
  padding: 7px 10px;
  background: var(--accent-soft);
  border-radius: 6px;
}

/* 状态徽章：语义色集中在这里，正文一律走主题变量 */
.st-done {
  background: var(--ok);
  color: var(--on-solid);
}
.st-ready {
  background: var(--warn);
  color: var(--on-solid);
}
.st-locked {
  background: var(--bg-alt);
  color: var(--text-dim);
  border: 1px solid var(--border);
}
.empty.small {
  padding: 12px;
  font-size: 0.9em;
}
</style>
