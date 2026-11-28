<script setup>
/**
 * 批量换色 —— 按容差把图中若干源色替换成目标色。
 * 后端 replaceColors(png, swaps)，swaps 元素形如 { from, to, tolerance }。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import ColorField from '../components/ui/ColorField.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'

const im = useImage()

/* 规则列表：至少一条，否则无从下手 */
const rules = ref([{ id: 1, from: '#000000', to: '#FF8C00', tolerance: 0 }])
let seq = 1
const activeIdx = ref(0) // 提取颜色时填到哪条规则

const extracted = ref([])
const extracting = ref(false)

function addRule() {
  seq += 1
  // 新规则的源色沿用上一条，方便连续微调
  const last = rules.value[rules.value.length - 1]
  rules.value.push({
    id: seq,
    from: last ? last.from : '#000000',
    to: '#FFFFFF',
    tolerance: 0
  })
  activeIdx.value = rules.value.length - 1
}

function removeRule(i) {
  if (rules.value.length <= 1) {
    toast('至少保留一条规则')
    return
  }
  rules.value.splice(i, 1)
  if (activeIdx.value >= rules.value.length) activeIdx.value = rules.value.length - 1
}

function onLoaded(img) {
  im.set(img)
  extracted.value = []
  activeIdx.value = 0
}

/** 放弃当前图与提取结果，回到空态 */
function reset() {
  im.clear()
  extracted.value = []
  activeIdx.value = 0
}

async function run() {
  const swaps = rules.value.map((r) => ({
    from: r.from,
    to: r.to,
    tolerance: Number(r.tolerance) || 0
  }))
  await im.run((png) => api.ops.replaceColors(png, swaps), '换色')
}

/* ------------------------------------------------------ 从图中提取颜色 */
async function extract() {
  if (!im.image.value?.png) {
    toast('请先选择一张图片')
    return
  }
  extracting.value = true
  try {
    extracted.value = await api.ops.extractColors(im.image.value.png, 8)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    extracting.value = false
  }
}

/** 点色块 → 填进当前选中规则的源色 */
function useAsFrom(hex) {
  const r = rules.value[activeIdx.value]
  if (!r) return
  r.from = String(hex).toUpperCase()
  toast(`已把 ${hex} 填入规则 ${activeIdx.value + 1} 的源色`, 2000)
}

const ruleCount = computed(() => rules.value.length)
</script>

<template>
  <Page title="批量换色" sub="按容差批量替换配色，改一套色就能换掉整张图">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 源图</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :before-meta="`${im.image.value.width}×${im.image.value.height}`"
            :max-height="260"
          />
          <div class="kv" style="margin-top: 10px">
            <span>原图用色数</span><span class="mono">{{ im.image.value.colors }}</span>
          </div>
          <div class="row" style="margin-top: 10px">
            <button class="btn btn-ghost btn-sm" @click="reset()">重新选择</button>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">
          🎨 替换规则
          <span class="badge" style="margin-left: auto">{{ ruleCount }} 条</span>
        </div>

        <div v-for="(r, i) in rules" :key="r.id" class="rule" :class="{ active: i === activeIdx }">
          <div class="rule-head" @click="activeIdx = i">
            <span class="mono muted">#{{ i + 1 }}</span>
            <span v-if="i === activeIdx" class="badge badge-accent">当前</span>
            <div class="spacer"></div>
            <button class="btn btn-danger btn-sm" @click.stop="removeRule(i)">删除</button>
          </div>
          <div class="row-wrap">
            <ColorField v-model="r.from" label="源色" />
            <span class="muted">→</span>
            <ColorField v-model="r.to" label="目标色" />
          </div>
          <div class="row" style="margin-top: 8px">
            <span class="muted" style="min-width: 3em">容差</span>
            <input v-model.number="r.tolerance" class="slider" type="range" min="0" max="100" step="1" />
            <span class="mono" style="width: 3em; text-align: right">{{ r.tolerance }}</span>
          </div>
        </div>

        <div class="row" style="margin-top: 12px">
          <button class="btn" @click="addRule">＋ 添加规则</button>
          <div class="spacer"></div>
          <button class="btn btn-primary" :disabled="!im.hasImage.value || im.busy.value" @click="run">
            {{ im.busy.value ? '处理中…' : '应用换色' }}
          </button>
        </div>
        <p class="muted" style="margin: 8px 0 0">
          容差 0 = 只换完全相同的颜色；数值越大，邻近色一起被换掉。
        </p>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        🔎 从图中提取颜色
        <span class="muted" style="margin-left: auto">点色块填入「规则 {{ activeIdx + 1 }}」的源色</span>
      </div>
      <div class="row-wrap">
        <button class="btn" :disabled="!im.hasImage.value || extracting" @click="extract">
          {{ extracting ? '提取中…' : '提取 8 色' }}
        </button>
        <Swatch
          v-for="c in extracted"
          :key="c"
          :color="c"
          :size="30"
          show-hex
          :title="'用作源色：' + c"
          @pick="useAsFrom"
        />
        <span v-if="!extracted.length" class="muted">尚未提取</span>
      </div>
    </div>

    <div v-if="im.result.value" class="card" style="margin-top: 14px">
      <div class="card-title">🖼 前后对比</div>
      <ImagePane
        :before="im.image.value.png"
        :after="im.result.value.png"
        before-label="原图"
        after-label="换色后"
        :before-meta="`${im.image.value.colors} 色`"
        :after-meta="`${im.result.value.colors} 色`"
        :max-height="360"
      />
      <div class="row" style="margin-top: 12px">
        <button class="btn btn-primary" @click="im.saveAs('replaced.png')">保存结果</button>
      </div>
    </div>

    <div v-else class="card" style="margin-top: 14px">
      <div class="empty">
        <div class="big">🎨</div>
        <div>加好规则后点「应用换色」，结果会显示在这里。</div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.rule {
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
  padding: 10px 12px;
  margin-bottom: 10px;
  background: var(--bg-alt);
}
.rule.active {
  border-color: var(--accent);
  background: var(--hover-bg);
}
.rule-head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
  cursor: pointer;
}
</style>
