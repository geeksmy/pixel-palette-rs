<script setup>
/**
 * 色盲模拟 —— 对齐 Qt 版 ColorBlindTab。
 *
 * 「颜色列表」区：一组颜色在选定色盲类型下模拟前后并排对照，方便判断配色是否可辨。
 * 「图片」区：整图模拟，前后对比。
 * 切换类型时，若已有图片会自动重算。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage, useAsync } from '../lib/useImage'

/* 色盲类型列表由后端给，保证 id/name/desc 和 Rust 侧一致 */
const types = ref([])
const kind = ref('normal')
const typeJob = useAsync()

/* ------------------------------------------------------------ 颜色列表 */
const colors = ref(['#FF8C00', '#1E1E1E', '#4A90D9', '#F2C94C', '#E8E8E8', '#C0392B'])
const simulated = ref([])
const colorJob = useAsync()

const currentType = computed(() => types.value.find((t) => t.id === kind.value))

async function loadTypes() {
  const list = await typeJob.call(() => api.effects.colorBlindTypes(), '读取色盲类型')
  if (list && list.length) {
    types.value = list
    if (!list.find((t) => t.id === kind.value)) kind.value = list[0].id
  }
}

/** 批量模拟：后端按输入顺序返回 hex 数组，和 colors 一一对应 */
async function simColors() {
  if (!colors.value.length) {
    simulated.value = []
    return
  }
  const out = await colorJob.call(
    () => api.effects.simulateColors(colors.value, kind.value),
    '模拟颜色'
  )
  simulated.value = out || []
}

function addColor() {
  if (colors.value.length >= 12) {
    toast('最多 12 个颜色')
    return
  }
  colors.value.push('#808080')
}

function removeColor(i) {
  colors.value.splice(i, 1)
}

/** 逐个改色后自动重算，改动很小，不值得再点按钮 */
function onColorChange() {
  simColors()
}

/* ------------------------------------------------------------ 图片 */
const im = useImage()

async function simImage() {
  await im.run((png) => api.effects.simulateImage(png, kind.value), '图片色盲模拟')
}

/** 切换类型：两种视图都尽量保持同步 */
async function changeKind(id) {
  kind.value = id
  await simColors()
  if (im.hasImage.value) await simImage()
}

/** 载入新图后直接按当前类型模拟一次 */
async function onLoaded(img) {
  im.set(img)
  await simImage()
}

function copy(hex) {
  navigator.clipboard?.writeText(hex).then(
    () => toast('已复制 ' + hex),
    () => toast('复制失败')
  )
}

onMounted(async () => {
  await loadTypes()
  await simColors()
})
</script>

<template>
  <Page title="色盲模拟" sub="检查配色在常见色觉类型下是否还分得清">
    <!-- 类型选择 -->
    <div class="card">
      <div class="card-title">👁 模拟类型</div>
      <div class="row-wrap">
        <div class="segmented">
          <button
            v-for="t in types"
            :key="t.id"
            :class="{ active: t.id === kind }"
            @click="changeKind(t.id)"
          >
            {{ t.name }}
          </button>
        </div>
      </div>
      <p v-if="currentType" class="muted" style="margin: 10px 0 0">{{ currentType.desc }}</p>
    </div>

    <!-- ============ 颜色列表 ============ -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        🎨 颜色列表
        <span class="muted" style="font-weight: 400">原始 vs 模拟后</span>
        <span class="spacer"></span>
        <button class="btn btn-sm" @click="addColor">＋ 添加颜色</button>
      </div>

      <div v-if="colors.length" class="compare-grid">
        <div v-for="(c, i) in colors" :key="i" class="cmp-item">
          <div class="cmp-head">
            <ColorField v-model="colors[i]" @update:model-value="onColorChange" />
            <button class="btn btn-sm btn-ghost" title="移除" @click="removeColor(i)">✕</button>
          </div>
          <div class="cmp-pair">
            <div class="cmp-cell" @click="copy(c)">
              <div class="cmp-swatch" :style="{ background: c }"></div>
              <div class="cmp-hex mono">{{ c }}</div>
            </div>
            <div class="cmp-arrow">→</div>
            <div class="cmp-cell" @click="copy(simulated[i] || '')">
              <div class="cmp-swatch" :style="{ background: simulated[i] || c }"></div>
              <div class="cmp-hex mono">{{ simulated[i] || '—' }}</div>
            </div>
          </div>
        </div>
      </div>
      <div v-else class="empty">
        <span class="big">🎨</span>
        <span>还没有颜色，点「添加颜色」开始对比。</span>
      </div>
    </div>

    <!-- ============ 图片 ============ -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">🖼 图片模拟</div>
      <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
      <template v-else>
        <ImagePane
          :before="im.image.value.png"
          :after="im.result.value?.png || ''"
          before-label="原图"
          after-label="模拟后"
          :before-meta="`${im.image.value.width}×${im.image.value.height}`"
          :after-meta="im.result.value ? `${im.result.value.width}×${im.result.value.height}` : ''"
        />
        <div class="row" style="margin-top: 12px">
          <button class="btn btn-primary" :disabled="im.busy.value" @click="simImage">
            {{ im.busy.value ? '处理中…' : '重新模拟' }}
          </button>
          <button class="btn" :disabled="!im.result.value" @click="im.saveAs('colorblind.png')">
            保存结果
          </button>
          <button class="btn btn-ghost" @click="im.clear()">换一张</button>
        </div>
      </template>
    </div>
  </Page>
</template>

<style scoped>
/* 每个颜色一行：上面取色器，下面 原始→模拟 两个色块 */
.compare-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
  gap: 12px;
}
.cmp-item {
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  padding: 8px 10px 10px;
  background: var(--bg-alt);
}
.cmp-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  margin-bottom: 8px;
}
.cmp-pair {
  display: flex;
  align-items: center;
  gap: 6px;
}
.cmp-cell {
  flex: 1;
  min-width: 0;
  cursor: pointer;
  text-align: center;
}
.cmp-swatch {
  height: 46px;
  border-radius: var(--radius-input);
  border: 1px solid var(--border);
  margin-bottom: 3px;
}
.cmp-hex {
  font-size: 10.5px;
  color: var(--text-dim);
}
.cmp-arrow {
  color: var(--text-dim);
  font-size: 12px;
  flex: 0 0 auto;
}
</style>
