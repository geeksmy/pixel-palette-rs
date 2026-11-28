<script setup>
/**
 * 色阶生成 —— 对齐 Qt 版 ShadingRampTab。
 *
 * 用一个主色（可选再给一个结束色）拉出一条 3~15 阶的明暗阶梯，
 * 点色块复制 HEX，也可以整条导出成 GIMP 的 .gpl 调色板。
 */
import { ref, watch, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useAsync } from '../lib/useImage'
import { pickSave } from '../lib/util'

const base = ref('#FF8C00')
const dual = ref(false) // 双色渐变开关
const endHex = ref('#1E1E1E')
const steps = ref(7)
const strength = ref(100) // 0..100，传给后端前 /100
const stops = ref([])
const paletteName = ref('Ramp')
const job = useAsync()

/** 强度滑块是 0~100 的整数，后端要 0~1 的系数 */
const strengthFactor = computed(() => strength.value / 100)

async function generate() {
  const list = await job.call(
    () =>
      api.color.shadingRamp(
        base.value,
        steps.value,
        dual.value ? endHex.value : null,
        strengthFactor.value
      ),
    '生成色阶'
  )
  if (list) stops.value = list
}

/* 参数一变就重算：这几个控件都是低成本的纯计算，不需要手动「生成」 */
watch([base, dual, endHex, steps, strength], generate)

/** 点色块复制；clipboard 在非安全上下文可能失败，统一 toast */
async function copy(hex) {
  try {
    await navigator.clipboard.writeText(hex)
    toast('已复制 ' + hex)
  } catch (e) {
    toast('复制失败：' + e)
  }
}

/** 导出 GPL：先选路径，再把当前色阶的 hex 交给后端写文件 */
async function exportGpl() {
  if (!stops.value.length) {
    toast('还没有可导出的色阶')
    return
  }
  try {
    const path = await pickSave('ramp.gpl', 'gpl', 'GIMP 调色板')
    if (!path) return
    await api.palette.paletteExportGpl(
      paletteName.value || 'Ramp',
      stops.value.map((s) => s.hex),
      path
    )
    toast('已导出到 ' + path, 2600)
  } catch (e) {
    toast('导出失败：' + e, 3500)
  }
}

onMounted(generate)
</script>

<template>
  <Page title="色阶生成" sub="从一个颜色拉出明暗阶梯，检查过渡是否够用">
    <!-- 参数区 -->
    <div class="card">
      <div class="row-wrap">
        <ColorField v-model="base" label="主色" />
        <label class="check">
          <input v-model="dual" type="checkbox" />
          双色渐变
        </label>
        <ColorField v-if="dual" v-model="endHex" label="结束色" />

        <span class="hsep-v"></span>

        <span class="muted">阶数</span>
        <input v-model.number="steps" class="slider" style="width: 150px" type="range" min="3" max="15" step="2" />
        <span class="value-chip mono">{{ steps }}</span>

        <span class="muted">强度</span>
        <input v-model.number="strength" class="slider" style="width: 150px" type="range" min="0" max="100" step="1" />
        <span class="value-chip mono">{{ strength }}%</span>
      </div>
      <p class="muted" style="margin: 10px 0 0">
        阶数固定取奇数，中间那阶就是主色本身；强度控制两端拉开的幅度。
        <span v-if="dual">双色模式下会从主色一路过渡到结束色。</span>
      </p>
    </div>

    <!-- 色阶结果 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        📊 色阶结果
        <span class="muted" style="font-weight: 400">{{ stops.length }} 阶 · 点击色块复制</span>
        <span class="spacer"></span>
        <input v-model="paletteName" class="input input-sm" style="width: 120px" placeholder="调色板名" />
        <button class="btn btn-sm" :disabled="job.busy.value || !stops.length" @click="exportGpl">
          导出为 GPL
        </button>
      </div>

      <div v-if="stops.length" class="ramp-row">
        <div v-for="s in stops" :key="s.label" class="stop" @click="copy(s.hex)">
          <div class="stop-color" :style="{ background: s.hex }"></div>
          <div class="stop-label">{{ s.label }}</div>
          <div class="stop-hex mono">{{ s.hex }}</div>
          <div class="stop-v mono">V {{ s.v }}</div>
        </div>
      </div>
      <div v-else class="empty">
        <span class="big">📊</span>
        <span>{{ job.busy.value ? '生成中…' : '选好主色后会自动生成色阶' }}</span>
      </div>

      <p v-if="job.error.value" class="muted" style="margin: 10px 0 0">{{ job.error.value }}</p>
    </div>
  </Page>
</template>

<style scoped>
/* 竖向分隔，避免控件挤在一起 */
.hsep-v {
  width: 1px;
  height: 22px;
  background: var(--border-soft);
  margin: 0 2px;
}

/* 横向一排列，超出可滚动 */
.ramp-row {
  display: flex;
  gap: 8px;
  overflow-x: auto;
  padding-bottom: 4px;
}
.stop {
  flex: 0 0 auto;
  width: 86px;
  text-align: center;
  cursor: pointer;
}
.stop-color {
  height: 76px;
  border-radius: var(--radius-input);
  border: 1px solid var(--border);
  margin-bottom: 4px;
  transition: transform 0.12s;
}
.stop:hover .stop-color {
  transform: translateY(-2px);
}
.stop-label {
  font-size: 11.5px;
  color: var(--text-2);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.stop-hex {
  font-size: 10.5px;
  color: var(--text-dim);
}
.stop-v {
  font-size: 10px;
  color: var(--text-dim);
}
</style>
