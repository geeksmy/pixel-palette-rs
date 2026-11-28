<script setup>
/**
 * 比例网格 —— 对齐 Qt 版 ProportionGridTab。
 * 在图上压一层等分网格，用来核对主体所占的格数与比例；
 * 右侧顺带跑一次网格分析，给出建议倍率。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64 } from '../lib/util'

const im = useImage()
const cols = ref(8)
const rows = ref(8)
const color = ref('#FF4081')
const alpha = ref(50) // 0~100，回传时换算成 0~255
const analysis = ref(null)
const busy = ref(false)

const meta = computed(() => {
  const r = im.result.value
  return r ? `${r.width}×${r.height} · ${cols.value}×${rows.value} 格` : ''
})

/** 一格的像素尺寸 */
const cell = computed(() => {
  const r = im.result.value
  if (!r) return null
  return { w: (r.width / cols.value).toFixed(1), h: (r.height / rows.value).toFixed(1) }
})

async function run() {
  if (!im.hasImage.value) {
    toast('请先选择一张图片')
    return
  }
  busy.value = true
  try {
    const r = await api.ops.gridOverlay(
      bareB64(im.image.value.png),
      cols.value,
      rows.value,
      color.value,
      Math.round((alpha.value / 100) * 255)
    )
    if (r?.png) im.setResult(r)
  } catch (e) {
    toast('画网格失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

async function analyze() {
  if (!im.hasImage.value) return
  try {
    analysis.value = await api.ops.gridAnalysis(bareB64(im.image.value.png))
  } catch (e) {
    analysis.value = null
    toast('分析失败：' + e, 3500)
  }
}

/** 换一张：清空图与分析结果 */
function reset() {
  im.clear()
  analysis.value = null
}

async function onLoaded(img) {
  im.set(img)
  analysis.value = null
  await analyze()
}
</script>

<template>
  <Page title="比例网格" sub="把画面等分，数格子就能看出主体占了多少比例">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">📐 网格预览</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <ImagePane
          v-else
          :before="im.image.value.png"
          :after="im.result.value ? im.result.value.png : ''"
          :before-meta="`${im.image.value.width}×${im.image.value.height}`"
          :after-meta="meta"
          before-label="原图"
          after-label="网格"
        />
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">参数</div>
          <div class="row">
            <span class="muted" style="width: 42px">列数</span>
            <input v-model.number="cols" class="slider grow" type="range" min="2" max="32" step="1" />
            <span class="value-chip mono">{{ cols }}</span>
          </div>
          <div class="row" style="margin-top: 10px">
            <span class="muted" style="width: 42px">行数</span>
            <input v-model.number="rows" class="slider grow" type="range" min="2" max="32" step="1" />
            <span class="value-chip mono">{{ rows }}</span>
          </div>
          <div class="row" style="margin-top: 10px">
            <span class="muted" style="width: 42px">透明</span>
            <input v-model.number="alpha" class="slider grow" type="range" min="0" max="100" step="1" />
            <span class="value-chip mono">{{ alpha }}</span>
          </div>
          <div class="row" style="margin-top: 12px">
            <ColorField v-model="color" label="线色" />
            <span v-if="cell" class="muted">每格 {{ cell.w }} × {{ cell.h }} px</span>
          </div>
          <div class="row" style="margin-top: 14px">
            <button class="btn btn-primary" :disabled="busy || !im.hasImage.value" @click="run">
              {{ busy ? '绘制中…' : '画网格' }}
            </button>
            <button class="btn" :disabled="!im.result.value" @click="im.saveAs('grid.png')">导出</button>
            <button class="btn" :disabled="!im.hasImage.value" @click="analyze">重新分析</button>
            <button class="btn btn-ghost" @click="reset">换一张</button>
          </div>
        </div>

        <div class="card">
          <div class="card-title">🔎 网格分析</div>
          <div v-if="!analysis" class="empty">
            <span class="big">📐</span>
            <span>载入图片后自动分析</span>
          </div>
          <template v-else>
            <div class="kv"><span>尺寸</span><span class="mono">{{ analysis.width }} × {{ analysis.height }}</span></div>
            <div class="kv"><span>颜色数</span><span class="mono">{{ analysis.colors }}</span></div>
            <div class="kv"><span>总像素（fills）</span><span class="mono">{{ analysis.fills }}</span></div>
            <div class="kv"><span>建议倍率</span><span class="mono">{{ analysis.suggested_scale }}×</span></div>
            <div class="kv">
              <span>像素完美</span>
              <span>
                <span class="badge" :class="{ 'badge-accent': analysis.is_pixel_perfect }">
                  {{ analysis.is_pixel_perfect ? '是' : '否' }}
                </span>
              </span>
            </div>
            <p class="muted" style="margin: 8px 0 0">{{ analysis.note }}</p>
          </template>
        </div>
      </div>
    </div>

    <div v-if="!im.hasImage.value" class="card" style="margin-top: 14px">
      <div class="empty">
        <span class="big">🖼</span>
        <span>拖入一张图，设定列数/行数后点「画网格」</span>
      </div>
    </div>
  </Page>
</template>
