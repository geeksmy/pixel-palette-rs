<script setup>
/**
 * 🗂 作品集 —— 展示与导出练习作品，按来源/阶段筛选、进度对比。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dataUrl, dt, pickSave, stars, pct } from '../lib/util'

const list = ref([])
const loading = ref(true)
const sourceFilter = ref('all')
const stageFilter = ref(0)
const query = ref('')
const selected = ref(null)
const refs = ref([])

const SOURCES = [
  { id: 'all', name: '全部' },
  { id: 'original', name: '原创' },
  { id: 'import', name: '导入' },
  { id: 'correction', name: '改画' },
]
const STAGES = ['全部阶段', '1 起稿', '2 轮廓', '3 铺色', '4 明暗', '5 细节', '6 完成']

onMounted(async () => {
  try {
    list.value = await api.store.artworks()
  } catch (e) {
    toast(String(e))
  } finally {
    loading.value = false
  }
  try {
    refs.value = await api.learn.refsAll()
  } catch {
    refs.value = []
  }
})

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase()
  return list.value
    .filter((a) => (sourceFilter.value === 'all' ? true : a.source === sourceFilter.value))
    .filter((a) => (stageFilter.value === 0 ? true : a.stage_index === stageFilter.value))
    .filter((a) => (q ? (a.title + a.note).toLowerCase().includes(q) : true))
    .sort((a, b) => (a.time < b.time ? 1 : -1))
})

const stats = computed(() => {
  const n = list.value.length
  const avg = n ? list.value.reduce((s, a) => s + (a.accuracy || 0), 0) / n : 0
  const best = n ? Math.max(...list.value.map((a) => a.accuracy || 0)) : 0
  const colors = n ? Math.round(list.value.reduce((s, a) => s + (a.color_count || 0), 0) / n) : 0
  return {
    n,
    avg: pct(avg * 100),
    best: pct(best * 100),
    colors,
    hasAcc: list.value.some((a) => a.accuracy > 0),
  }
})

/** 按阶段统计数量，画成长条 */
const byStage = computed(() => {
  const arr = [0, 0, 0, 0, 0, 0]
  list.value.forEach((a) => {
    if (a.stage_index >= 1 && a.stage_index <= 6) arr[a.stage_index - 1]++
  })
  const max = Math.max(1, ...arr)
  return arr.map((v, i) => ({ stage: i + 1, n: v, w: (v / max) * 100 }))
})

function refName(id) {
  const r = refs.value.find((x) => x.id === id)
  return r ? r.name : ''
}

function grade(acc) {
  if (acc >= 0.95) return 'S'
  if (acc >= 0.9) return 'A'
  if (acc >= 0.8) return 'B'
  if (acc >= 0.7) return 'C'
  return 'D'
}

async function removeItem(a) {
  if (!confirm(`删除《${a.title || '未命名'}》？`)) return
  try {
    await api.store.artworkDelete(a.id)
    list.value = list.value.filter((x) => x.id !== a.id)
    if (selected.value?.id === a.id) selected.value = null
    toast('已删除')
  } catch (e) {
    toast(String(e))
  }
}

/** 导出为一份 JSON 藏品清单 */
async function exportManifest() {
  if (!list.value.length) return toast('作品集是空的')
  const path = await pickSave('portfolio.json', 'json', 'JSON 清单')
  if (!path) return
  const payload = {
    app: 'PixelPalette',
    exportedAt: new Date().toISOString(),
    count: list.value.length,
    stats: stats.value,
    works: list.value,
  }
  try {
    await api.app.saveTextFile(JSON.stringify(payload, null, 2), path)
    toast('已导出清单')
  } catch (e) {
    toast(String(e))
  }
}

function thumbOf(a) {
  // 后端的 thumbnail_path 是本地绝对路径，无法直接用于 img；用 image_path 通过 file 协议读取不可靠，
  // 这里改成占位，点击后由主进程读取。
  return ''
}
</script>

<template>
  <Page title="作品集" sub="收集练习作品、按阶段与来源归档、导出成一份清单">
    <div class="stats">
      <div class="stat"><b>{{ stats.n }}</b><span>作品数</span></div>
      <div class="stat"><b>{{ stats.avg }}</b><span>平均准确度</span></div>
      <div class="stat"><b>{{ stats.best }}</b><span>最好成绩</span></div>
      <div class="stat"><b>{{ stats.colors }}</b><span>平均用色</span></div>
      <div class="stat"><b>{{ stats.hasAcc ? grade(list.length ? Math.max(...list.map((a) => a.accuracy || 0)) : 0) : '—' }}</b><span>最高评级</span></div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="row">
        <div class="segmented">
          <button
            v-for="s in SOURCES"
            :key="s.id"
            :class="['seg-btn', { on: sourceFilter === s.id }]"
            @click="sourceFilter = s.id"
          >
            {{ s.name }}
          </button>
        </div>
        <select v-model.number="stageFilter" class="input input-sm">
          <option v-for="(s, i) in STAGES" :key="i" :value="i">{{ s }}</option>
        </select>
        <input v-model="query" class="input input-sm grow" placeholder="搜索标题或备注" />
        <button class="btn btn-sm" :disabled="!list.length" @click="exportManifest">导出清单</button>
      </div>
      <div class="hsep"></div>
      <div class="bars">
        <div v-for="b in byStage" :key="b.stage" class="bar-row">
          <span class="bar-label">{{ b.stage }} 阶</span>
          <div class="bar-track"><div class="bar-fill" :style="{ width: b.w + '%' }"></div></div>
          <span class="bar-n muted">{{ b.n }}</span>
        </div>
      </div>
    </div>

    <div v-if="loading" class="empty">读取中…</div>
    <div v-else-if="!filtered.length" class="empty">
      {{ list.length ? '没有符合条件的作品' : '还没有作品，去「学习中心」画一张并保存吧' }}
    </div>
    <div v-else class="cards">
      <div
        v-for="a in filtered"
        :key="a.id"
        :class="['work', { sel: selected?.id === a.id }]"
        @click="selected = a"
      >
        <div class="work-head">
          <b class="work-title">{{ a.title || '未命名作品' }}</b>
          <span v-if="a.accuracy > 0" class="badge grade" :class="'g-' + grade(a.accuracy)">{{ grade(a.accuracy) }}</span>
        </div>
        <div class="work-meta">
          <span class="muted">{{ dt(a.time) }}</span>
          <span class="badge">{{ { original: '原创', import: '导入', correction: '改画' }[a.source] || a.source }}</span>
          <span v-if="a.stage_index" class="badge">{{ a.stage_index }} 阶</span>
        </div>
        <div class="work-body">
          <div class="kv"><span>尺寸</span><b class="mono">{{ a.width }} × {{ a.height }}</b></div>
          <div class="kv"><span>用色</span><b>{{ a.color_count }}</b></div>
          <div v-if="a.accuracy > 0" class="kv"><span>准确度</span><b>{{ pct(a.accuracy * 100) }}</b></div>
          <div v-if="a.skill_id" class="kv"><span>技能</span><b class="mono">{{ a.skill_id }}</b></div>
          <div v-if="a.reference_id" class="kv"><span>参考</span><b>{{ refName(a.reference_id) || a.reference_id }}</b></div>
          <div v-if="a.note" class="note">{{ a.note }}</div>
        </div>
        <div class="work-foot">
          <span class="mono path" :title="a.image_path">{{ a.image_path }}</span>
          <button class="btn btn-sm" @click.stop="removeItem(a)">删除</button>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.stats {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
  gap: 10px;
}
.stat {
  background: var(--card);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.stat b {
  font-size: 1.4em;
  color: var(--accent);
}
.stat span {
  font-size: 0.82em;
  color: var(--text-dim);
}
.bars {
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.bar-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 0.85em;
}
.bar-label {
  width: 42px;
  flex: none;
  color: var(--text-2);
}
.bar-track {
  flex: 1;
  height: 8px;
  background: var(--card-2);
  border-radius: 4px;
  overflow: hidden;
}
.bar-fill {
  height: 100%;
  background: var(--accent);
  border-radius: 4px;
  transition: width 0.25s;
}
.bar-n {
  width: 28px;
  text-align: right;
  flex: none;
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 12px;
  margin-top: 14px;
}
.work {
  background: var(--card);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  padding: 12px;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.work:hover {
  border-color: var(--accent);
}
.work.sel {
  border-color: var(--accent);
  box-shadow: 0 0 0 2px var(--accent-soft);
}
.work-head {
  display: flex;
  align-items: center;
  gap: 8px;
}
.work-title {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.grade {
  font-weight: 700;
}
.g-S { background: var(--accent); color: #fff; }
.g-A { background: var(--accent-soft); color: var(--accent); }
.g-B { background: var(--card-2); color: var(--text-2); }
.g-C, .g-D { background: var(--card-2); color: var(--text-dim); }
.work-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
  font-size: 0.8em;
}
.work-body {
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-size: 0.86em;
}
.note {
  color: var(--text-2);
  font-size: 0.92em;
  line-height: 1.5;
  border-left: 2px solid var(--border);
  padding-left: 8px;
  margin-top: 4px;
}
.work-foot {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: auto;
  padding-top: 6px;
  border-top: 1px solid var(--border-soft);
}
.path {
  flex: 1;
  font-size: 0.76em;
  color: var(--text-dim);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
