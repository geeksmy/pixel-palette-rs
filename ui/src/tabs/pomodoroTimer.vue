<script setup>
/**
 * 番茄钟 —— 倒计时 + 专注统计。
 *
 * 计时用「结束时间戳」而不是累加秒数，避免 setInterval 漂移。
 * 倒计时归零时写一条 completed 记录到后端并播放 WebAudio 合成的提示音。
 * 参考：docs/frontend-conventions.md、tabs/pomodoroTimer.vue 的 store 数据形状。
 */
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { nowIso, uid } from '../lib/util'

/* ------------------------------------------------------------ 计时器 */
const PRESETS = [15, 25, 45]
const minutes = ref(25) // 当前选择的时长（分钟）
const totalMs = computed(() => minutes.value * 60 * 1000)
const remainMs = ref(minutes.value * 60 * 1000)
const running = ref(false)
const task = ref('')
const finishedCount = ref(0) // 本次会话内完成的番茄数

let timer = 0
let endAt = 0
let startedAtIso = '' // 本轮开始时间，写入记录

const R = 54 // 进度环半径
const C = 2 * Math.PI * R

const remainText = computed(() => {
  const s = Math.max(0, Math.ceil(remainMs.value / 1000))
  const m = Math.floor(s / 60)
  const ss = s % 60
  return String(m).padStart(2, '0') + ':' + String(ss).padStart(2, '0')
})
/** 剩余比例 → 进度环 dashoffset */
const dashOffset = computed(() => {
  const ratio = totalMs.value > 0 ? remainMs.value / totalMs.value : 0
  return C * (1 - Math.min(1, Math.max(0, ratio)))
})
const progressPct = computed(() => Math.round((1 - remainMs.value / totalMs.value) * 100))

function clearTimer() {
  if (timer) {
    clearInterval(timer)
    timer = 0
  }
}

function startPause() {
  if (running.value) {
    // 暂停：把剩余时间定住
    running.value = false
    clearTimer()
    remainMs.value = Math.max(0, endAt - Date.now())
    return
  }
  if (remainMs.value <= 0) resetTimer()
  startedAtIso = nowIso()
  endAt = Date.now() + remainMs.value
  running.value = true
  clearTimer()
  timer = setInterval(tick, 200)
}

function tick() {
  const left = endAt - Date.now()
  remainMs.value = Math.max(0, left)
  if (left <= 0) {
    clearTimer()
    running.value = false
    onFinish()
  }
}

function resetTimer() {
  clearTimer()
  running.value = false
  remainMs.value = totalMs.value
}

// 换时长时若没在跑，同步重置显示
watch(minutes, () => {
  if (!running.value) remainMs.value = totalMs.value
})

/** 选时长：正在计时就先停下并重置，避免进度环与总量错位 */
function pickPreset(p) {
  if (p === minutes.value) return
  if (running.value) {
    clearTimer()
    running.value = false
  }
  minutes.value = p
  remainMs.value = p * 60 * 1000
}

/** 归零：写记录 + beep + toast + 刷新统计 */
async function onFinish() {
  const payload = {
    id: uid(),
    started_at: startedAtIso || nowIso(),
    minutes: minutes.value,
    task: task.value.trim(),
    completed: true
  }
  try {
    await api.store.pomodoroAdd(payload)
    finishedCount.value++
    toast('🍅 专注完成，休息一下', 3000)
    await loadStats()
  } catch (e) {
    toast(String(e), 3000)
  }
  beep()
  remainMs.value = totalMs.value
}

/* ---------------------------------------------------------- 提示音 */
let audioCtx = null
/** 用 WebAudio 合成两声短 beep，不引入音频文件 */
function beep() {
  try {
    audioCtx = audioCtx || new (window.AudioContext || window.webkitAudioContext)()
    const play = (freq, delay, dur) => {
      const osc = audioCtx.createOscillator()
      const gain = audioCtx.createGain()
      osc.type = 'sine'
      osc.frequency.value = freq
      gain.gain.setValueAtTime(0.0001, audioCtx.currentTime + delay)
      gain.gain.exponentialRampToValueAtTime(0.18, audioCtx.currentTime + delay + 0.02)
      gain.gain.exponentialRampToValueAtTime(0.0001, audioCtx.currentTime + delay + dur)
      osc.connect(gain).connect(audioCtx.destination)
      osc.start(audioCtx.currentTime + delay)
      osc.stop(audioCtx.currentTime + delay + dur + 0.02)
    }
    play(880, 0, 0.16)
    play(1320, 0.2, 0.22)
  } catch {
    /* 浏览器不给出声就安静结束，不打扰用户 */
  }
}

/* ------------------------------------------------------------ 统计 */
const stats = ref(null)
const STAT_DAYS = 30

async function loadStats() {
  try {
    stats.value = await api.store.pomodoroStats(STAT_DAYS)
  } catch (e) {
    toast(String(e), 3000)
  }
}

/** daily_minutes 的最后一项是今天 */
const dailyMinutes = computed(() => (stats.value && stats.value.daily_minutes) || [])
const todayMin = computed(() => {
  const a = dailyMinutes.value
  return a.length ? a[a.length - 1] : 0
})
const weekMin = computed(() => dailyMinutes.value.slice(-7).reduce((s, v) => s + (v || 0), 0))
const streak = computed(() => (stats.value && stats.value.streak) || 0)
const totalMin = computed(() => (stats.value && stats.value.total_minutes) || 0)

/** by_task 后端是 [[name,minutes]]，这里兼容 {name,minutes} 对象写法 */
const byTask = computed(() => {
  const raw = (stats.value && stats.value.by_task) || []
  return raw
    .map((it) => {
      if (Array.isArray(it)) return { name: it[0] || '未命名任务', min: it[1] || 0 }
      return { name: it.name || '未命名任务', min: it.minutes || 0 }
    })
    .filter((it) => it.min > 0)
})
const taskMax = computed(() => byTask.value.reduce((m, it) => Math.max(m, it.min), 0) || 1)

/** 最近 14 天柱状图 */
const chart = computed(() => {
  const mins = dailyMinutes.value.slice(-14)
  const labels = ((stats.value && stats.value.labels) || []).slice(-14)
  const max = mins.reduce((m, v) => Math.max(m, v || 0), 0) || 1
  return mins.map((v, i) => ({
    min: v || 0,
    label: labels[i] || '',
    h: Math.round(((v || 0) / max) * 100),
    isToday: i === mins.length - 1
  }))
})
const chartMax = computed(() => {
  const mins = dailyMinutes.value.slice(-14)
  return mins.reduce((m, v) => Math.max(m, v || 0), 0)
})

const hasData = computed(() => totalMin.value > 0 || byTask.value.length > 0)

function barH(h) {
  return Math.max(h, h > 0 ? 4 : 1) + '%'
}

/** 今日任务分布里取前 6 条，避免撑太长 */
const topTasks = computed(() => byTask.value.slice(0, 6))

onMounted(loadStats)
onUnmounted(clearTimer)
</script>

<template>
  <Page title="番茄钟" icon="🍅" sub="25 分钟专注 + 5 分钟休息，把每段专注记进本地库">
    <div class="grid-2">
      <!-- ------------------------------------------------------ 计时器 -->
      <div class="card">
        <div class="card-title">⏱ 计时器</div>

        <div class="segmented" style="margin-bottom: 16px">
          <button v-for="p in PRESETS" :key="p" :class="{ active: minutes === p }" @click="pickPreset(p)">
            {{ p }} 分钟
          </button>
        </div>

        <div class="ring-wrap">
          <svg :width="R * 2 + 16" :height="R * 2 + 16" class="ring">
            <circle :cx="R + 8" :cy="R + 8" :r="R" class="ring-bg" />
            <circle
              :cx="R + 8"
              :cy="R + 8"
              :r="R"
              class="ring-fg"
              :stroke-dasharray="C"
              :stroke-dashoffset="dashOffset"
            />
          </svg>
          <div class="ring-center">
            <div class="count mono">{{ remainText }}</div>
            <div class="muted">{{ running ? '专注中' : progressPct > 0 ? '已暂停' : '准备开始' }}</div>
          </div>
        </div>

        <div class="row" style="justify-content: center; margin-bottom: 14px">
          <button class="btn btn-primary" @click="startPause">
            {{ running ? '⏸ 暂停' : '▶ 开始' }}
          </button>
          <button class="btn" @click="resetTimer">↺ 重置</button>
        </div>

        <label class="muted" style="display: block; margin-bottom: 6px">任务名（可留空）</label>
        <input v-model="task" class="input" placeholder="例如：画一张 64×64 的角色头像" maxlength="40" />

        <div v-if="finishedCount > 0" class="done-hint">
          ✅ 本次已记录 <b>{{ finishedCount }}</b> 个番茄
        </div>
      </div>

      <!-- -------------------------------------------------------- 统计 -->
      <div class="col">
        <div class="card">
          <div class="card-title">📊 专注概览</div>
          <div v-if="!hasData" class="empty">
            <div class="big">🍅</div>
            <div>还没有专注记录</div>
            <div class="muted">完成第一个番茄，这里就会亮起来</div>
          </div>
          <div v-else class="stat-grid">
            <div class="stat">
              <div class="stat-num">{{ todayMin }}</div>
              <div class="stat-label">今天（分钟）</div>
            </div>
            <div class="stat">
              <div class="stat-num">{{ weekMin }}</div>
              <div class="stat-label">本周（分钟）</div>
            </div>
            <div class="stat">
              <div class="stat-num">{{ streak }}</div>
              <div class="stat-label">连续天数</div>
            </div>
            <div class="stat">
              <div class="stat-num">{{ totalMin }}</div>
              <div class="stat-label">近 {{ STAT_DAYS }} 天（分钟）</div>
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-title">🗂 按任务分布</div>
          <div v-if="!byTask.length" class="empty">
            <div class="big">🗂</div>
            <div>还没有已完成的任务</div>
            <div class="muted">填写任务名并跑完一个番茄即可统计</div>
          </div>
          <div v-else class="dist">
            <div v-for="t in topTasks" :key="t.name" class="dist-row">
              <span class="dist-name" :title="t.name">{{ t.name }}</span>
              <div class="progress grow"><i :style="{ width: Math.round((t.min / taskMax) * 100) + '%' }"></i></div>
              <span class="value-chip mono">{{ t.min }}m</span>
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-title">📅 最近 14 天</div>
          <div v-if="!chart.length || chartMax === 0" class="empty">
            <div class="big">📅</div>
            <div>暂无数据</div>
          </div>
          <div v-else>
            <div class="bars">
              <div v-for="(b, i) in chart" :key="i" class="bar-col" :title="b.label + '：' + b.min + ' 分钟'">
                <div class="bar-track">
                  <div class="bar" :class="{ today: b.isToday }" :style="{ height: barH(b.h) }"></div>
                </div>
                <div class="bar-label">{{ b.label.slice(-2) }}</div>
              </div>
            </div>
            <div class="muted" style="margin-top: 8px">最高 {{ chartMax }} 分钟 / 天</div>
          </div>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.ring-wrap {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  margin: 0 auto 6px;
}
.ring {
  transform: rotate(-90deg);
}
.ring-bg {
  fill: none;
  stroke: var(--border-soft);
  stroke-width: 8;
}
.ring-fg {
  fill: none;
  stroke: var(--accent);
  stroke-width: 8;
  stroke-linecap: round;
  transition: stroke-dashoffset 0.2s linear;
}
.ring-center {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
}
.count {
  font-size: 2.1em;
  font-weight: 600;
  color: var(--text);
  letter-spacing: 0.02em;
}
.done-hint {
  margin-top: 12px;
  font-size: 12.4px;
  color: var(--text-dim);
}
.done-hint b {
  color: var(--accent);
}
.stat-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}
.stat {
  background: var(--card-2);
  border-radius: var(--radius-input);
  padding: 10px 12px;
}
.stat-num {
  font-size: 1.5em;
  font-weight: 600;
  color: var(--accent);
  line-height: 1.2;
}
.stat-label {
  font-size: 11.6px;
  color: var(--text-dim);
}
.dist {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.dist-row {
  display: flex;
  align-items: center;
  gap: 8px;
}
.dist-name {
  width: 96px;
  flex: none;
  font-size: 12.4px;
  color: var(--text-2);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.bars {
  display: flex;
  align-items: flex-end;
  gap: 4px;
  height: 96px;
}
.bar-col {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  height: 100%;
}
.bar-track {
  flex: 1;
  width: 100%;
  display: flex;
  align-items: flex-end;
}
.bar {
  width: 100%;
  min-height: 2px;
  background: var(--accent-soft);
  border-radius: 2px 2px 0 0;
  transition: height 0.3s ease;
}
.bar.today {
  background: var(--accent);
}
.bar-label {
  font-size: 9.5px;
  color: var(--text-dim);
  margin-top: 4px;
  font-variant-numeric: tabular-nums;
}
</style>
