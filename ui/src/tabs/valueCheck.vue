<script setup>
/**
 * 明度检查 —— 对齐 Qt 版 ValueCheckTab。
 *
 * 单色：读一个颜色的灰度/明度档位，在灰阶轴上标出位置。
 * 调色板：整组 hex 批量读数，按灰度排序成表，方便检查层次是否拉开。
 */
import { ref, computed, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useAsync } from '../lib/useImage'

const mode = ref('single') // single | palette

/* ------------------------------------------------------------ 单色模式 */
const hex = ref('#FF8C00')
const reading = ref(null)
const one = useAsync()

/** 读一条明度结果；空值/失败时保留上一次读数会误导，所以失败置空 */
async function readOne() {
  const r = await one.call(() => api.color.valueReading(hex.value), '明度检查')
  if (r) reading.value = r
}

/** 灰度在 0..255，明度条按 0..100 展示，这里换算成百分比定位 */
const grayPct = computed(() => {
  const g = reading.value?.gray ?? 0
  return Math.max(0, Math.min(100, (g / 255) * 100))
})

watch(hex, readOne)

/* ------------------------------------------------------------ 调色板模式 */
const text = ref('#FF8C00\n#1E1E1E\n#4A90D9\n#F2C94C\n#E8E8E8')
const rows = ref([])
const all = useAsync()

/** 从 textarea 里解析 hex：换行 / 逗号 / 分号 / 空白都当分隔符
 *  接受 3 位或 6 位，缺 # 自动补；解析不了的直接跳过并计数 */
function parseHexList(src) {
  const parts = String(src || '')
    .split(/[\s,;，；]+/)
    .map((s) => s.trim())
    .filter(Boolean)
  const out = []
  let bad = 0
  for (const p of parts) {
    let s = p.startsWith('#') ? p : '#' + p
    if (/^#[0-9a-fA-F]{3}$/.test(s)) {
      s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3]
    }
    if (!/^#[0-9a-fA-F]{6}$/.test(s)) {
      bad++
      continue
    }
    out.push(s.toUpperCase())
  }
  return { out, bad }
}

/** 批量读数并按灰度从暗到亮排序 */
async function readAll() {
  const { out, bad } = parseHexList(text.value)
  if (bad) toast(`忽略了 ${bad} 个不合法的色值`, 2600)
  if (!out.length) {
    rows.value = []
    toast('没有可用的色值，每行一个 #RRGGBB')
    return
  }
  const list = await all.call(() => api.effects.valueReadings(out), '批量明度检查')
  if (list) rows.value = [...list].sort((a, b) => a.gray - b.gray)
}

/** 表格里点一行把颜色送回单色模式，方便细看 */
function inspect(r) {
  hex.value = r.hex
  mode.value = 'single'
}

onMounted(() => {
  readOne()
  readAll()
})
</script>

<template>
  <Page title="明度检查" sub="把颜色换算成灰度，判断它在明度轴上的位置与用途">
    <!-- 顶部模式切换 -->
    <div class="row" style="margin-bottom: 14px">
      <div class="segmented">
        <button :class="{ active: mode === 'single' }" @click="mode = 'single'">单色</button>
        <button :class="{ active: mode === 'palette' }" @click="mode = 'palette'">调色板</button>
      </div>
      <span class="muted">
        {{ mode === 'single' ? '看单个颜色的明度读数' : '一次检查一组颜色的明暗层次' }}
      </span>
    </div>

    <!-- ============ 单色 ============ -->
    <div v-if="mode === 'single'" class="grid-2">
      <div class="card">
        <div class="card-title">🔍 选一个颜色</div>
        <ColorField v-model="hex" label="颜色" />
        <div v-if="reading" class="preview-box checker" style="margin-top: 12px">
          <div class="preview-fill" :style="{ background: reading.hex }"></div>
        </div>
        <p class="muted" style="margin: 12px 0 0">
          灰度取 0.299R + 0.587G + 0.114B，和像素画的明度判断一致。
        </p>
      </div>

      <div class="card">
        <div class="card-title">📐 明度读数</div>
        <div v-if="reading">
          <!-- 大字档位 -->
          <div class="level-row">
            <div class="level-num">
              {{ reading.level }}<span class="level-max">/10</span>
            </div>
            <div class="col" style="gap: 2px">
              <span class="badge badge-accent">{{ reading.band }}</span>
              <span class="muted mono">HEX {{ reading.hex }}</span>
            </div>
          </div>

          <!-- 0-100 灰阶明度条，标出当前 gray -->
          <div class="valbar">
            <div class="valbar-track">
              <span class="valbar-mark" :style="{ left: grayPct + '%' }"></span>
            </div>
            <div class="valbar-scale">
              <span>0</span><span>50</span><span>100</span>
            </div>
          </div>

          <div class="kv"><span>灰度 gray</span><span class="mono">{{ reading.gray }} / 255</span></div>
          <div class="kv"><span>HSV 明度 V</span><span class="mono">{{ reading.hsv_v }}</span></div>
          <p class="muted" style="margin: 10px 0 0; line-height: 1.6">{{ reading.advice }}</p>
        </div>
        <div v-else class="empty">
          <span class="big">🎨</span>
          <span>{{ one.busy.value ? '读取中…' : '选一个颜色，读取它的明度档位' }}</span>
        </div>
      </div>
    </div>

    <!-- ============ 调色板 ============ -->
    <div v-else class="col">
      <div class="card">
        <div class="card-title">📋 输入调色板</div>
        <textarea
          v-model="text"
          class="textarea mono"
          rows="6"
          spellcheck="false"
          placeholder="#FF8C00&#10;#1E1E1E&#10;也可以逗号分隔"
        ></textarea>
        <div class="row" style="margin-top: 10px">
          <button class="btn btn-primary" :disabled="all.busy.value" @click="readAll">
            {{ all.busy.value ? '计算中…' : '分析明度' }}
          </button>
          <span class="muted">每行一个 hex，或用逗号 / 空格分隔；会自动按灰度排序。</span>
        </div>
      </div>

      <div class="card">
        <div class="card-title">📊 明度分布（{{ rows.length }} 色）</div>
        <div v-if="rows.length" class="table-wrap">
          <table class="table">
            <thead>
              <tr>
                <th style="width: 110px">颜色</th>
                <th style="width: 90px">灰度</th>
                <th style="width: 120px">色阶</th>
                <th>建议</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="r in rows" :key="r.hex" style="cursor: pointer" @click="inspect(r)">
                <td>
                  <span class="row" style="gap: 6px">
                    <i class="dot" :style="{ background: r.hex }"></i>
                    <span class="mono">{{ r.hex }}</span>
                  </span>
                </td>
                <td class="mono">{{ r.gray }}</td>
                <td><span class="badge">{{ r.level }}/10 · {{ r.band }}</span></td>
                <td class="muted">{{ r.advice }}</td>
              </tr>
            </tbody>
          </table>
        </div>
        <div v-else class="empty">
          <span class="big">📋</span>
          <span>还没有读数。填入几个 hex 后点「分析明度」。</span>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
/* 单色模式的整块预览色 */
.preview-box {
  height: 120px;
  border-radius: var(--radius-card);
  border: 1px solid var(--border-soft);
  overflow: hidden;
}
.preview-fill {
  width: 100%;
  height: 100%;
}

/* 大字档位 */
.level-row {
  display: flex;
  align-items: flex-end;
  gap: 14px;
  margin-bottom: 12px;
}
.level-num {
  font-size: 2.6em;
  font-weight: 700;
  line-height: 1;
  color: var(--text);
  font-variant-numeric: tabular-nums;
}
.level-max {
  font-size: 0.42em;
  font-weight: 500;
  color: var(--text-dim);
  margin-left: 2px;
}

/* 灰阶明度条：这是「明度数据」的渐变，不是主题色 */
.valbar {
  margin: 14px 0 10px;
}
.valbar-track {
  position: relative;
  height: 18px;
  border-radius: 5px;
  border: 1px solid var(--border);
  background: linear-gradient(90deg, #000000, #ffffff);
}
.valbar-mark {
  position: absolute;
  top: -5px;
  width: 3px;
  height: 26px;
  margin-left: -1.5px;
  border-radius: 2px;
  background: var(--accent);
  box-shadow: 0 0 0 1px var(--card);
}
.valbar-scale {
  display: flex;
  justify-content: space-between;
  font-size: 10.5px;
  color: var(--text-dim);
  margin-top: 4px;
  font-variant-numeric: tabular-nums;
}

.dot {
  display: inline-block;
  width: 15px;
  height: 15px;
  border-radius: 3px;
  border: 1px solid var(--border);
  flex: 0 0 auto;
}
.table-wrap {
  max-height: 460px;
  overflow: auto;
}
</style>
