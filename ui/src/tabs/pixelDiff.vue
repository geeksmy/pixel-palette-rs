<script setup>
/**
 * 像素画对比 —— 参考图 vs 我的作品，调 compareDraw 得到完整差异报告。
 * 报告里 accuracy 是 0~1 的小数，展示时再乘 100。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { bareB64, stars } from '../lib/util'

/* 参考图只用来比对，不进 useImage 的结果流 */
const refImg = ref(null) // { png, width, height }
const refPng = ref('')

const usrPng = ref('')
const usrMeta = ref(null)

const colorThreshold = ref(30)
const valueThreshold = ref(10)
const report = ref(null)
const busy = ref(false)

function onRefLoaded(img) {
  if (!img || !img.png) return
  refImg.value = img
  refPng.value = bareB64(img.png)
  report.value = null
}

function onUsrLoaded(img) {
  if (!img || !img.png) return
  usrMeta.value = img
  usrPng.value = bareB64(img.png)
  report.value = null
}

const ready = computed(() => !!refPng.value && !!usrPng.value)

async function run() {
  if (!ready.value) return
  busy.value = true
  try {
    report.value = await api.ops.compareDraw(
      usrPng.value,
      refPng.value,
      Number(colorThreshold.value),
      Number(valueThreshold.value)
    )
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

/* ------------------------------------------------------ 派生展示值 */
const accuracyPct = computed(() => (report.value ? report.value.accuracy * 100 : 0))

const parts = computed(() => {
  const r = report.value
  if (!r || !r.total) return []
  // 四类占比：绿 = 一致，红 = 多余，蓝 = 缺失，黄 = 偏色（配色见文件末尾 .c-* 类）
  return [
    { key: 'same', label: '一致', value: r.same },
    { key: 'extra', label: '多余', value: r.extra },
    { key: 'missing', label: '缺失', value: r.missing },
    { key: 'color_off', label: '偏色', value: r.color_off }
  ].map((p) => ({ ...p, pct: (p.value / r.total) * 100 }))
})

const centroidDist = computed(() => {
  const r = report.value
  if (!r) return 0
  const dx = (r.ref_centroid?.[0] ?? 0) - (r.usr_centroid?.[0] ?? 0)
  const dy = (r.ref_centroid?.[1] ?? 0) - (r.usr_centroid?.[1] ?? 0)
  return Math.sqrt(dx * dx + dy * dy)
})

const valueDiff = computed(() => {
  const r = report.value
  return r ? r.usr_value - r.ref_value : 0
})

function centroidText(c) {
  if (!c) return '—'
  return `${Number(c[0]).toFixed(1)}, ${Number(c[1]).toFixed(1)}`
}
</script>

<template>
  <Page title="像素画对比" sub="把你的作品与参考图逐像素比对，看准确率与差在哪">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 参考图</div>
        <ImageDrop label="拖入参考图" :height="180" @loaded="onRefLoaded" />
        <div v-if="refImg" class="kv" style="margin-top: 8px">
          <span>尺寸</span><span class="mono">{{ refImg.width }} × {{ refImg.height }}</span>
        </div>
      </div>
      <div class="card">
        <div class="card-title">✍️ 我的作品</div>
        <ImageDrop label="拖入你的作品" :height="180" @loaded="onUsrLoaded" />
        <div v-if="usrMeta" class="kv" style="margin-top: 8px">
          <span>尺寸</span><span class="mono">{{ usrMeta.width }} × {{ usrMeta.height }}</span>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">⚙️ 比对参数</div>
      <div class="row">
        <span class="muted" style="min-width: 6em">颜色阈值</span>
        <input v-model.number="colorThreshold" class="slider" type="range" min="0" max="80" step="1" />
        <span class="mono" style="width: 3em; text-align: right">{{ colorThreshold }}</span>
      </div>
      <div class="row" style="margin-top: 10px">
        <span class="muted" style="min-width: 6em">明度阈值</span>
        <input v-model.number="valueThreshold" class="slider" type="range" min="0" max="40" step="1" />
        <span class="mono" style="width: 3em; text-align: right">{{ valueThreshold }}</span>
      </div>
      <div class="row" style="margin-top: 12px">
        <button class="btn btn-primary" :disabled="!ready || busy" @click="run">
          {{ busy ? '比对中…' : '开始比对' }}
        </button>
        <span v-if="!ready" class="muted">需要同时载入参考图与作品</span>
      </div>
    </div>

    <div v-if="report" class="card" style="margin-top: 14px">
      <div class="score-row">
        <div>
          <div class="score-num">{{ accuracyPct.toFixed(1) }}<span class="score-unit">%</span></div>
          <div class="muted">准确率</div>
        </div>
        <div class="score-stars">{{ stars(report.stars) }}</div>
        <div class="spacer"></div>
        <div class="kv-mini">
          <div class="kv"><span>总像素</span><span class="mono">{{ report.total }}</span></div>
          <div class="kv"><span>星级</span><span class="mono">{{ report.stars }} / 5</span></div>
        </div>
      </div>

      <div class="hsep"></div>

      <div v-for="p in parts" :key="p.key" class="bar-row">
        <span class="bar-label">{{ p.label }}</span>
        <div class="progress" :class="'c-' + p.key"><i :style="{ width: p.pct + '%' }"></i></div>
        <span class="bar-val mono">{{ p.value }}</span>
        <span class="bar-pct mono">{{ p.pct.toFixed(1) }}%</span>
      </div>

      <div class="hsep"></div>

      <div class="grid-2">
        <div>
          <div class="kv">
            <span>参考质心</span><span class="mono">{{ centroidText(report.ref_centroid) }}</span>
          </div>
          <div class="kv">
            <span>作品质心</span><span class="mono">{{ centroidText(report.usr_centroid) }}</span>
          </div>
          <div class="kv">
            <span>质心偏移</span>
            <span class="mono">{{ centroidDist.toFixed(2) }} px（越小越贴合）</span>
          </div>
        </div>
        <div>
          <div class="kv">
            <span>参考明度</span><span class="mono">{{ report.ref_value.toFixed(1) }}</span>
          </div>
          <div class="kv">
            <span>作品明度</span><span class="mono">{{ report.usr_value.toFixed(1) }}</span>
          </div>
          <div class="kv">
            <span>明度差</span>
            <span class="mono">
              {{ valueDiff >= 0 ? '+' : '' }}{{ valueDiff.toFixed(1) }}
              （{{ Math.abs(valueDiff) < 3 ? '接近' : valueDiff > 0 ? '偏亮' : '偏暗' }}）
            </span>
          </div>
        </div>
      </div>
    </div>

    <div v-if="report" class="card" style="margin-top: 14px">
      <div class="card-title">💡 改进建议</div>
      <ul v-if="report.suggestions && report.suggestions.length" class="sug-list">
        <li v-for="(s, i) in report.suggestions" :key="i">{{ s }}</li>
      </ul>
      <div v-else class="empty">
        <div class="big">👍</div>
        <div>没有明显问题，继续保持</div>
      </div>
    </div>

    <div v-if="report" class="card" style="margin-top: 14px">
      <div class="card-title">🔍 差异图</div>
      <ImagePane
        :before="usrPng"
        :after="report.diff_image"
        before-label="我的作品"
        after-label="差异图"
        :max-height="360"
      />
    </div>

    <div v-if="!report" class="card" style="margin-top: 14px">
      <div class="empty">
        <div class="big">🔍</div>
        <div>载入两张图后点击「开始比对」</div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.score-row {
  display: flex;
  align-items: center;
  gap: 18px;
  flex-wrap: wrap;
}
.score-num {
  font-size: 2.6em;
  font-weight: 700;
  color: var(--accent);
  line-height: 1.05;
}
.score-unit {
  font-size: 0.45em;
  color: var(--text-2);
  margin-left: 2px;
}
.score-stars {
  font-size: 1.6em;
  letter-spacing: 2px;
  color: var(--accent);
}
.kv-mini {
  min-width: 160px;
}
.bar-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 8px 0;
}
.bar-label {
  width: 3.2em;
  color: var(--text-2);
  flex: none;
}
.bar-row .progress {
  flex: 1;
}
.bar-val {
  width: 4.5em;
  text-align: right;
  flex: none;
}
.bar-pct {
  width: 4em;
  text-align: right;
  color: var(--text-dim);
  flex: none;
}
.sug-list {
  margin: 6px 0 0;
  padding-left: 1.3em;
  line-height: 1.8;
  color: var(--text-2);
}
</style>

<style>
/* 四类差异的语义配色：浅色/深色主题各一套（进度条 i 内部继承 background） */
.progress.c-same > i {
  background: #43a047;
}
.progress.c-extra > i {
  background: #e53935;
}
.progress.c-missing > i {
  background: #1e88e5;
}
.progress.c-color_off > i {
  background: #fdd835;
}
html[data-theme='dark'] .progress.c-same > i {
  background: #66bb6a;
}
html[data-theme='dark'] .progress.c-extra > i {
  background: #ef5350;
}
html[data-theme='dark'] .progress.c-missing > i {
  background: #64b5f6;
}
html[data-theme='dark'] .progress.c-color_off > i {
  background: #ffe082;
}
</style>
