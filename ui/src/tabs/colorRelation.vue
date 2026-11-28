<script setup>
/**
 * 色彩关系 —— 对齐 Qt 版 ColorRelationTab。
 * 左侧选主色与配色规则，右侧给出整套配色与两两关系解读。
 */
import { ref, onMounted, watch } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'

const base = ref('#FF8C00')
const rules = ref([])
const rule = ref('complementary')
const palette = ref([])
const compare = ref(null)
const busy = ref(false)

async function loadRules() {
  try {
    rules.value = await api.color.harmonyRules()
    if (rules.value.length && !rules.value.find((r) => r.id === rule.value)) {
      rule.value = rules.value[0].id
    }
  } catch (e) {
    toast('读取配色规则失败：' + e)
  }
}

async function refresh() {
  busy.value = true
  try {
    palette.value = await api.color.harmonyPalette(base.value, rule.value)
  } catch (e) {
    toast(String(e))
  } finally {
    busy.value = false
  }
}

async function pick(c) {
  base.value = c
}

const current = () => rules.value.find((r) => r.id === rule.value)

async function compareWith(c) {
  try {
    compare.value = await api.color.colorRelation(base.value, c)
  } catch (e) {
    toast(String(e))
  }
}

function copy(hex) {
  navigator.clipboard?.writeText(hex).then(() => toast('已复制 ' + hex))
}

onMounted(async () => {
  await loadRules()
  await refresh()
})
watch([base, rule], refresh)
</script>

<template>
  <Page title="色彩关系" sub="按色相环规则生成和谐配色，并解读两两关系">
    <div class="card">
      <div class="row-wrap">
        <ColorField v-model="base" label="主色" />
        <div class="segmented" style="margin-left: 8px">
          <button
            v-for="r in rules"
            :key="r.id"
            :class="{ active: r.id === rule }"
            @click="rule = r.id"
          >
            {{ r.title }}
          </button>
        </div>
      </div>
      <p v-if="current()" class="muted" style="margin: 10px 0 0">{{ current().note }}</p>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">🎨 配色结果<span v-if="busy" class="muted">计算中…</span></div>
      <div class="palette-grid">
        <div v-for="s in palette" :key="s.label" class="cell" @click="copy(s.hex)">
          <div class="cell-color" :style="{ background: s.hex }"></div>
          <div class="cell-label">{{ s.label }}</div>
          <div class="cell-hex mono">{{ s.hex }}</div>
        </div>
      </div>
    </div>

    <div class="grid-2" style="margin-top: 14px">
      <div class="card">
        <div class="card-title">🔗 与主色的关系</div>
        <div v-if="palette.length > 1" class="row-wrap">
          <Swatch
            v-for="s in palette.slice(1)"
            :key="s.hex"
            :color="s.hex"
            :size="26"
            :title="s.label"
            @pick="compareWith"
          />
        </div>
        <div v-if="compare" class="col" style="margin-top: 10px">
          <div class="row">
            <span class="badge badge-accent">{{ compare.relation }}</span>
            <span class="muted">{{ compare.advice }}</span>
          </div>
          <div class="kv"><span>Δ色相</span><span class="mono">{{ compare.delta_h }}°</span></div>
          <div class="kv"><span>Δ饱和度</span><span class="mono">{{ compare.delta_s }}</span></div>
          <div class="kv"><span>Δ明度</span><span class="mono">{{ compare.delta_v }}</span></div>
        </div>
        <div v-else class="muted">点一个色块看它和主色的关系。</div>
      </div>

      <div class="card">
        <div class="card-title">📋 快速对照</div>
        <div class="kv" v-for="s in palette" :key="s.label">
          <span>{{ s.label }}</span>
          <span class="mono">{{ s.hex }}</span>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.palette-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
  gap: 10px;
}
.cell {
  cursor: pointer;
  text-align: center;
}
.cell-color {
  height: 68px;
  border-radius: 8px;
  border: 1px solid var(--border);
  margin-bottom: 4px;
  transition: transform 0.12s;
}
.cell:hover .cell-color {
  transform: translateY(-2px);
}
.cell-label {
  font-size: 11.5px;
  color: var(--text-2);
}
.cell-hex {
  font-size: 10.5px;
  color: var(--text-dim);
}
</style>
