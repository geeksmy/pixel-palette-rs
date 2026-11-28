<script setup>
/**
 * 📸 作品对比 —— 两幅作品并排查看（可同步缩放/平移），并给出色彩与明暗的差异统计。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dataUrl } from '../lib/util'

const left = ref(null)
const right = ref(null)
const zoom = ref(1)
const sync = ref(true)
const pan = ref({ x: 0, y: 0 })
const dragging = ref(false)
const startPoint = ref({ x: 0, y: 0 })
const startPan = ref({ x: 0, y: 0 })

const diff = ref(null)
const busy = ref(false)

function setSide(side, img) {
  if (side === 'left') left.value = img
  else right.value = img
  diff.value = null
}

function onDown(e) {
  if (zoom.value <= 1) return
  dragging.value = true
  startPoint.value = { x: e.clientX, y: e.clientY }
  startPan.value = { ...pan.value }
  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseup', onUp)
}
function onMove(e) {
  if (!dragging.value) return
  pan.value = {
    x: startPan.value.x + (e.clientX - startPoint.value.x),
    y: startPan.value.y + (e.clientY - startPoint.value.y)
  }
}
function onUp() {
  dragging.value = false
  window.removeEventListener('mousemove', onMove)
  window.removeEventListener('mouseup', onUp)
}

function resetView() {
  zoom.value = 1
  pan.value = { x: 0, y: 0 }
}

const both = computed(() => left.value?.png && right.value?.png)

/** 对比两图的用色与明暗分布 */
async function analyze() {
  if (!both.value) return
  busy.value = true
  try {
    const [lc, rc, lh, rh] = await Promise.all([
      api.ops.extractColors(left.value.png, 24),
      api.ops.extractColors(right.value.png, 24),
      api.color.imageValueHistogram(left.value.png),
      api.color.imageValueHistogram(right.value.png)
    ])
    const lset = new Set(lc)
    const rset = new Set(rc)
    const shared = lc.filter((c) => rset.has(c))
    diff.value = {
      leftColors: lc,
      rightColors: rc,
      leftCount: lc.length,
      rightCount: rc.length,
      shared,
      leftHist: lh,
      rightHist: rh
    }
  } catch (e) {
    toast('分析失败：' + e, 3000)
  } finally {
    busy.value = false
  }
}

function sizeOf(img) {
  return img ? `${img.width}×${img.height}` : ''
}
</script>

<template>
  <Page title="作品对比" sub="并排查看两幅作品，检查色数与明暗的变化">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">A · 旧作</div>
        <ImageDrop v-if="!left" label="拖入或点击选择图片 A" @loaded="(i) => setSide('left', i)" />
        <template v-else>
          <div class="viewer" @mousedown="onDown">
            <img
              :src="dataUrl(left.png)"
              class="pixelated"
              :style="{ transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})` }"
            />
          </div>
          <div class="row" style="margin-top: 8px">
            <span class="muted">{{ sizeOf(left) }} · {{ left.colors }} 色</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="setSide('left', null)">换图</button>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">B · 新作</div>
        <ImageDrop v-if="!right" label="拖入或点击选择图片 B" @loaded="(i) => setSide('right', i)" />
        <template v-else>
          <div class="viewer" @mousedown="onDown">
            <img
              :src="dataUrl(right.png)"
              class="pixelated"
              :style="{ transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})` }"
            />
          </div>
          <div class="row" style="margin-top: 8px">
            <span class="muted">{{ sizeOf(right) }} · {{ right.colors }} 色</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="setSide('right', null)">换图</button>
          </div>
        </template>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="row">
        <span class="muted">缩放</span>
        <input v-model.number="zoom" class="slider grow" type="range" min="1" max="8" step="0.5" />
        <span class="mono">{{ zoom.toFixed(1) }}×</span>
        <button class="btn btn-sm" @click="resetView">复位</button>
        <button class="btn btn-sm btn-primary" :disabled="!both || busy" @click="analyze">
          {{ busy ? '分析中…' : '对比差异' }}
        </button>
      </div>
    </div>

    <div v-if="diff" class="grid-2" style="margin-top: 14px">
      <div class="card">
        <div class="card-title">用色</div>
        <div class="kv"><span>A 色数</span><b>{{ diff.leftCount }}</b></div>
        <div class="kv"><span>B 色数</span><b>{{ diff.rightCount }}</b></div>
        <div class="kv"><span>共有颜色</span><b>{{ diff.shared.length }}</b></div>
        <div class="hsep"></div>
        <div class="muted" style="margin-bottom: 4px">A 的调色板</div>
        <div class="swatches">
          <i v-for="c in diff.leftColors" :key="'a' + c" :style="{ background: c }" :title="c"></i>
        </div>
        <div class="muted" style="margin: 10px 0 4px">B 的调色板</div>
        <div class="swatches">
          <i v-for="c in diff.rightColors" :key="'b' + c" :style="{ background: c }" :title="c"></i>
        </div>
      </div>

      <div class="card">
        <div class="card-title">明暗分布</div>
        <div v-for="(row, idx) in [diff.leftHist, diff.rightHist]" :key="idx" style="margin-bottom: 12px">
          <div class="muted">{{ idx === 0 ? 'A · 旧作' : 'B · 新作' }}</div>
          <div class="bars">
            <i
              v-for="(n, i) in row.buckets"
              :key="i"
              :style="{ height: Math.max(2, (n / Math.max(1, Math.max(...row.buckets))) * 48) + 'px' }"
              :title="`${row.labels[i]}：${n}`"
            ></i>
          </div>
        </div>
        <div class="muted">
          柱子从左到右是暗部到亮部。两侧分布形状如果差异很大，说明明暗结构有明显改变。
        </div>
      </div>
    </div>

    <div v-if="!both" class="empty">分别载入两张图片后可以对比用色与明暗</div>
  </Page>
</template>

<style scoped>
.viewer {
  height: 300px;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: 8px;
  cursor: grab;
}
.viewer img {
  max-width: 100%;
  max-height: 100%;
  transition: transform 0.05s linear;
}
.swatches {
  display: flex;
  flex-wrap: wrap;
  gap: 3px;
}
.swatches i {
  width: 18px;
  height: 18px;
  border-radius: 3px;
  border: 1px solid var(--border-soft);
}
.bars {
  display: flex;
  align-items: flex-end;
  gap: 2px;
  height: 52px;
  margin-top: 6px;
}
.bars i {
  flex: 1;
  background: var(--accent);
  opacity: 0.75;
  border-radius: 2px 2px 0 0;
}
</style>
