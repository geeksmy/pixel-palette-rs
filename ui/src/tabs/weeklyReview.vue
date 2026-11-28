<script setup>
/**
 * 每周复盘 —— 最近 7 天的练习概览。
 *
 * 三路数据：learn.weeklyReview() 给练习次数/准确率/活跃天，
 * store.learningCurve(7) 给每天的柱状图，store.pomodoroStats(7) 给专注分钟。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { pct } from '../lib/util'

const review = ref(null)
const curve = ref(null)
const pomo = ref(null)
const busy = ref(false)

/* ------------------------------------------------------------ 派生统计 */
const days = computed(() => review.value?.days || [])
const activeDays = computed(() => days.value.filter((d) => Number(d.count) > 0).length)
/** 本周练习次数：由 days 汇总（后端 totalRecords 是全量历史，不是本周） */
const totalCount = computed(() => days.value.reduce((s, d) => s + (Number(d.count) || 0), 0))

/** 本周平均准确率：按次数加权，未练习的天不参与 */
const avg = computed(() => {
  if (!totalCount.value) return 0
  const sum = days.value.reduce((s, d) => s + (Number(d.accuracy) || 0) * (Number(d.count) || 0), 0)
  return sum / totalCount.value
})

/** 历史总记录数，仅作参考展示 */
const allTime = computed(() => Number(review.value?.totalRecords) || 0)

/** 最活跃的一天：练习次数最多；次数相同取准确率高者 */
const busiest = computed(() => {
  const list = days.value.filter((d) => Number(d.count) > 0)
  if (!list.length) return null
  return list.reduce((a, b) =>
    Number(b.count) > Number(a.count) ||
    (Number(b.count) === Number(a.count) && Number(b.accuracy) > Number(a.accuracy))
      ? b
      : a
  )
})

/* ------------------------------------------------------------ 柱状图 */
/**
 * 柱状图优先用 weeklyReview 的 days：它严格是最近 7 天、每天一条（含没练的 0）。
 * learningCurve(7) 是按记录条数聚合的，天数不一定是 7，只在 days 缺失时兜底。
 */
const bars = computed(() => {
  if (days.value.length) {
    return days.value.map((d) => ({ date: d.date, count: Number(d.count) || 0, accuracy: Number(d.accuracy) || 0 }))
  }
  const pts = curve.value?.points || []
  return [...pts].sort((a, b) => String(a.date).localeCompare(String(b.date)))
})
const barMax = computed(() => Math.max(1, ...bars.value.map((b) => Number(b.count) || 0)))
const BH = 168 // 柱区高度

/* ------------------------------------------------------------ 本周小结 */
/** 按简单阈值拼 3~4 条中文评价 */
const summary = computed(() => {
  const out = []
  if (!totalCount.value) return ['本周还没有练习记录，挑一天从简单关卡开始吧。']

  // 1. 练习量 + 稳定性
  if (activeDays.value >= 5) {
    out.push(`本周有 ${activeDays.value} 天在练，节奏很稳，保持这个频率。`)
  } else if (activeDays.value >= 3) {
    out.push(`本周练习 ${activeDays.value} 天，比只练一两天好，试着再补两天。`)
  } else {
    out.push(`本周只练习了 ${activeDays.value} 天，间隔太久手感容易生，建议每天练一张。`)
  }

  // 2. 准确率
  if (avg.value >= 0.9) {
    out.push(`平均准确率 ${pct(avg.value)}，已经进入高分区，可以去挑战更难的参考图。`)
  } else if (avg.value >= 0.8) {
    out.push(`平均准确率 ${pct(avg.value)}，距离 90% 还差一点，注意边缘像素的取舍。`)
  } else {
    out.push(`平均准确率 ${pct(avg.value)}，先放慢速度，把轮廓和主色块摆准再补细节。`)
  }

  // 3. 波动 / 最活跃一天
  if (busiest.value) {
    const d = busiest.value
    out.push(
      `${String(d.date).slice(5)} 是最活跃的一天，练了 ${d.count} 次，准确率 ${pct(d.accuracy)}。`
    )
  }

  // 4. 专注时长
  const mins = Number(pomo.value?.total_minutes) || 0
  if (mins >= 120) {
    out.push(`本周专注 ${mins} 分钟，投入相当可观，注意别一次坐太久。`)
  } else if (mins > 0) {
    out.push(`本周专注 ${mins} 分钟，还可以再多安排几个番茄钟。`)
  } else {
    out.push('本周没有番茄专注记录，试试用番茄钟练一张，节奏会更稳。')
  }

  return out
})

async function load() {
  busy.value = true
  try {
    const r = await api.learn.weeklyReview()
    // 调试用：确认后端字段名（totalRecords / average / days）
    console.log('[weeklyReview]', r)
    review.value = r
    const [c, p] = await Promise.all([api.store.learningCurve(7), api.store.pomodoroStats(7)])
    curve.value = c
    pomo.value = p
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

onMounted(load)
</script>

<template>
  <Page title="每周复盘" sub="最近 7 天的练习量、准确率与专注时长">
    <div class="card">
      <div class="row-wrap">
        <span class="muted">统计区间：最近 7 天（含今天）</span>
        <span v-if="allTime" class="badge">累计 {{ allTime }} 条记录</span>
        <span class="spacer"></span>
        <span v-if="busy" class="muted">读取中…</span>
        <button class="btn btn-sm" :disabled="busy" @click="load">刷新</button>
      </div>
    </div>

    <div v-if="!busy && !totalCount" class="empty" style="margin-top: 14px">
      <div class="big">📊</div>
      <div>这一周还没有练习记录，去学习中心练一张吧</div>
    </div>

    <template v-else>
      <!-- 四张统计卡 -->
      <div class="grid-2" style="margin-top: 14px">
        <div class="card stat">
          <div class="stat-label">练习次数</div>
          <div class="stat-value mono">{{ totalCount }}</div>
          <div class="muted">次</div>
        </div>
        <div class="card stat">
          <div class="stat-label">平均准确率</div>
          <div class="stat-value mono">{{ pct(avg) }}</div>
          <div class="progress" style="margin-top: 8px">
            <i :style="{ width: Math.round(avg * 100) + '%' }"></i>
          </div>
        </div>
        <div class="card stat">
          <div class="stat-label">练习天数</div>
          <div class="stat-value mono">{{ activeDays }} <span class="unit">/ 7</span></div>
          <div class="muted">天有记录</div>
        </div>
        <div class="card stat">
          <div class="stat-label">最活跃的一天</div>
          <div class="stat-value mono" style="font-size: 1.35em">
            {{ busiest ? String(busiest.date).slice(5) : '—' }}
          </div>
          <div class="muted">
            {{ busiest ? `练了 ${busiest.count} 次` : '暂无记录' }}
          </div>
        </div>
      </div>

      <!-- 7 天柱状图 -->
      <div class="card" style="margin-top: 14px">
        <div class="card-title">📅 每日练习次数</div>
        <div class="bars">
          <div v-for="b in bars" :key="b.date" class="bar-col" :title="`${b.date}：${b.count} 次`">
            <div class="bar-count mono">{{ b.count || '' }}</div>
            <div class="bar-track">
              <div
                class="bar"
                :style="{ height: Math.max(2, (Number(b.count) || 0) / barMax * BH) + 'px' }"
              ></div>
            </div>
            <div class="bar-label muted">{{ String(b.date).slice(5) }}</div>
          </div>
        </div>
        <div v-if="!bars.length" class="muted" style="padding: 8px 0">暂无曲线数据</div>
      </div>

      <!-- 专注时长 -->
      <div class="card" style="margin-top: 14px">
        <div class="card-title">🍅 本周专注</div>
        <div class="row-wrap">
          <div>
            <span class="big-num mono">{{ pomo?.total_minutes ?? 0 }}</span>
            <span class="muted"> 分钟</span>
          </div>
          <div class="muted">·</div>
          <div class="muted">{{ pomo?.total_pomodoros ?? 0 }} 个番茄钟</div>
          <div class="muted">·</div>
          <div class="muted">连续 {{ pomo?.streak ?? 0 }} 天</div>
        </div>
        <div v-if="(pomo?.daily_minutes || []).some((m) => m > 0)" class="pomo-bars">
          <div v-for="(m, i) in pomo.daily_minutes" :key="i" class="pomo-col">
            <div class="pomo-track">
              <div
                class="pomo-bar"
                :style="{
                  height: Math.max(2, (m / Math.max(1, ...pomo.daily_minutes)) * 88) + 'px'
                }"
                :title="`${pomo.labels?.[i] || ''}：${m} 分钟`"
              ></div>
            </div>
            <div class="pomo-label muted">{{ pomo.labels?.[i] || '' }}</div>
          </div>
        </div>
      </div>

      <!-- 本周小结 -->
      <div class="card" style="margin-top: 14px">
        <div class="card-title">📝 本周小结</div>
        <ul class="summary">
          <li v-for="(s, i) in summary" :key="i">{{ s }}</li>
        </ul>
      </div>
    </template>
  </Page>
</template>

<style scoped>
.stat {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.stat-label {
  font-size: 0.92em;
  color: var(--text-dim);
}
.stat-value {
  font-size: 1.7em;
  font-weight: 600;
  color: var(--text);
  line-height: 1.25;
}
.unit {
  font-size: 0.55em;
  color: var(--text-dim);
  font-weight: 400;
}
.big-num {
  font-size: 1.7em;
  font-weight: 600;
  color: var(--accent);
}
.bars {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  padding: 10px 2px 0;
}
.bar-col {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  min-width: 0;
}
.bar-count {
  font-size: 0.82em;
  color: var(--text-2);
  height: 1.2em;
}
.bar-track {
  height: 168px;
  width: 100%;
  display: flex;
  align-items: flex-end;
  justify-content: center;
}
.bar {
  width: 68%;
  max-width: 42px;
  background: var(--accent);
  border-radius: 4px 4px 0 0;
  opacity: 0.85;
  transition: opacity 0.15s;
}
.bar:hover {
  opacity: 1;
}
.bar-label {
  font-size: 0.8em;
  white-space: nowrap;
}
.pomo-bars {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  margin-top: 12px;
}
.pomo-col {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
}
.pomo-track {
  height: 88px;
  width: 100%;
  display: flex;
  align-items: flex-end;
  justify-content: center;
}
.pomo-bar {
  width: 60%;
  max-width: 30px;
  background: var(--text-2);
  opacity: 0.5;
  border-radius: 3px 3px 0 0;
}
.pomo-label {
  font-size: 0.78em;
  white-space: nowrap;
}
.summary {
  margin: 4px 0 0;
  padding-left: 1.2em;
  display: flex;
  flex-direction: column;
  gap: 7px;
}
.summary li {
  line-height: 1.6;
  color: var(--text-2);
}
</style>
