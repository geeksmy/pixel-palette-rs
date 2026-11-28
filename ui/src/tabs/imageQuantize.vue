<script setup>
/**
 * 参考图简化 —— 对齐 Qt 版 ImageQuantizeTab。
 *
 * 把参考图缩到目标分辨率并减色，得到一张「理想化的像素画版本」，
 * 再从图里提调色板，或者直接送去抖动预览页继续玩。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64 } from '../lib/util'

const im = useImage()

/* 目标分辨率与减色数 */
const tw = ref(64)
const th = ref(64)
const colors = ref(16)

const presetSizes = [16, 32, 48, 64, 96, 128]

/* 提取出来的调色板 */
const palette = ref([])
const extracting = ref(false)

/** 结果图尺寸标注 */
const outMeta = computed(() =>
  im.result.value ? `${im.result.value.width}×${im.result.value.height} · ${im.result.value.colors} 色` : ''
)

/** 载入新图时把目标尺寸对齐到原图比例，避免一上来就拉变形 */
function onLoaded(img) {
  im.set(img)
  const w = img.width || 64
  const h = img.height || 64
  const long = Math.max(w, h)
  const scale = long > 0 ? Math.min(1, 64 / long) : 1
  tw.value = Math.max(1, Math.round(w * scale))
  th.value = Math.max(1, Math.round(h * scale))
  palette.value = []
}

function applyPreset(n) {
  tw.value = n
  th.value = n
}

async function runSimplify() {
  await im.run(
    (png) => api.effects.simplifyImage(png, Math.max(1, Math.round(tw.value)), Math.max(1, Math.round(th.value)), colors.value),
    '简化'
  )
  if (im.result.value) palette.value = []
}

/** 从原图里提主色，按出现频次由后端排好序 */
async function extractPalette() {
  if (!im.hasImage.value) {
    toast('请先选择一张图片')
    return
  }
  extracting.value = true
  try {
    palette.value = await api.ops.extractColors(bareB64(im.image.value.png), colors.value)
  } catch (e) {
    toast('提取调色板失败：' + e, 3500)
  } finally {
    extracting.value = false
  }
}

async function copy(hex) {
  try {
    await navigator.clipboard.writeText(hex)
    toast('已复制 ' + hex)
  } catch (e) {
    toast('复制失败：' + e)
  }
}

/** 跨页约定：把结果图裸 base64 存进 sessionStorage，抖动预览页会来读 */
function sendToDither() {
  const png = im.result.value?.png || im.image.value?.png
  if (!png) {
    toast('还没有可发送的图片')
    return
  }
  try {
    sessionStorage.setItem('pp.dither.src', bareB64(png))
    toast('已发送，去抖动预览页查看')
  } catch (e) {
    toast('发送失败：' + e)
  }
}
</script>

<template>
  <Page title="参考图简化" sub="先把参考图压成低分辨率 + 少色，抽离出可画的骨架">
    <!-- 原图 / 结果 -->
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🖼 原图</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :before-meta="`${im.image.value.width}×${im.image.value.height} · ${im.image.value.colors} 色`"
            :max-height="260"
          />
          <div class="row" style="margin-top: 10px">
            <button class="btn btn-sm" @click="im.clear()">换一张</button>
            <button class="btn btn-sm" @click="im.saveAs('simplified.png')">保存</button>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">🎛 参数</div>
        <div class="col">
          <!-- 目标分辨率 -->
          <div class="row-wrap">
            <span class="muted" style="width: 54px">目标</span>
            <input v-model.number="tw" class="input input-sm num" type="number" min="1" max="1024" />
            <span class="muted">×</span>
            <input v-model.number="th" class="input input-sm num" type="number" min="1" max="1024" />
            <span class="muted">px</span>
          </div>

          <!-- 常用方块尺寸快捷 -->
          <div class="row-wrap">
            <span class="muted" style="width: 54px">快捷</span>
            <button
              v-for="n in presetSizes"
              :key="n"
              class="btn btn-sm"
              :class="{ 'btn-primary': tw === n && th === n }"
              @click="applyPreset(n)"
            >
              {{ n }}
            </button>
          </div>

          <!-- 颜色数 -->
          <div class="row">
            <span class="muted" style="width: 54px">颜色数</span>
            <input v-model.number="colors" class="slider grow" type="range" min="2" max="32" step="1" />
            <span class="value-chip mono">{{ colors }} 色</span>
          </div>

          <div class="row" style="margin-top: 2px">
            <button class="btn btn-primary" :disabled="im.busy.value || !im.hasImage.value" @click="runSimplify">
              {{ im.busy.value ? '处理中…' : '简化' }}
            </button>
            <button class="btn" :disabled="extracting || !im.hasImage.value" @click="extractPalette">
              {{ extracting ? '提取中…' : '提取调色板' }}
            </button>
            <button class="btn" :disabled="!im.result.value" @click="sendToDither">发送到抖动预览</button>
          </div>
          <p class="muted" style="margin: 0">
            简化 = 最近邻缩到目标尺寸 + 量化到指定色数；先试 64×64 / 16 色，再往下压。
          </p>
        </div>
      </div>
    </div>

    <!-- 前后对比 -->
    <div v-if="im.result.value" class="card" style="margin-top: 14px">
      <div class="card-title">🔬 简化结果 <span class="muted" style="font-weight: 400">{{ outMeta }}</span></div>
      <ImagePane
        :before="im.image.value.png"
        :after="im.result.value.png"
        before-label="原图"
        after-label="简化后"
        :before-meta="`${im.image.value.width}×${im.image.value.height}`"
        :after-meta="`${im.result.value.width}×${im.result.value.height}`"
      />
      <div class="row" style="margin-top: 12px">
        <button class="btn" @click="im.saveAs('simplified.png')">保存结果</button>
      </div>
    </div>
    <div v-else-if="!im.hasImage.value" class="card" style="margin-top: 14px">
      <div class="empty">
        <span class="big">🖼</span>
        <span>拖入一张参考图，设好目标尺寸和颜色数后点「简化」。</span>
      </div>
    </div>

    <!-- 调色板 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        🎨 提取调色板
        <span v-if="palette.length" class="muted" style="font-weight: 400">{{ palette.length }} 色 · 点击复制</span>
      </div>
      <div v-if="palette.length" class="pal-row">
        <div v-for="c in palette" :key="c" class="pal-cell" @click="copy(c)">
          <div class="pal-color" :style="{ background: c }"></div>
          <div class="pal-hex mono">{{ c }}</div>
        </div>
      </div>
      <div v-else class="empty">
        <span class="big">🎨</span>
        <span>点「提取调色板」，从原图里抽出主要颜色。</span>
      </div>
    </div>
  </Page>
</template>

<style scoped>
/* 调色板：横向排列，超出换行 */
.pal-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.pal-cell {
  width: 64px;
  text-align: center;
  cursor: pointer;
}
.pal-color {
  height: 54px;
  border-radius: var(--radius-input);
  border: 1px solid var(--border);
  margin-bottom: 3px;
  transition: transform 0.12s;
}
.pal-cell:hover .pal-color {
  transform: translateY(-2px);
}
.pal-hex {
  font-size: 10px;
  color: var(--text-dim);
}
</style>
