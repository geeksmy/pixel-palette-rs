<script setup>
/**
 * 像素缩放 —— 整数倍放大（保持像素锐利）+ 自定义尺寸。
 * 后端 scaleImage 用最近邻整数放大，resizeImage 则是普通重采样。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'

const im = useImage()

const factor = ref(4)
const FACTORS = [2, 3, 4, 6, 8, 10]

/* 自定义尺寸：载入图片时同步填成原尺寸 */
const customW = ref(0)
const customH = ref(0)
const keepRatio = ref(true)

function onLoaded(img) {
  im.set(img)
  customW.value = img.width
  customH.value = img.height
}

/** 勾着保持比例时，改宽自动算高（反之亦然） */
function syncH() {
  if (!keepRatio.value || !im.image.value) return
  const w = Number(customW.value)
  if (!w) return
  customH.value = Math.max(1, Math.round((w * im.image.value.height) / im.image.value.width))
}
function syncW() {
  if (!keepRatio.value || !im.image.value) return
  const h = Number(customH.value)
  if (!h) return
  customW.value = Math.max(1, Math.round((h * im.image.value.width) / im.image.value.height))
}

async function doScale() {
  await im.run((png) => api.ops.scaleImage(png, factor.value), '缩放')
}

async function doResize() {
  const w = Math.max(1, Math.round(Number(customW.value) || 0))
  const h = Math.max(1, Math.round(Number(customH.value) || 0))
  if (!w || !h) {
    toast('请输入有效的宽高')
    return
  }
  await im.run((png) => api.ops.resizeImage(png, w, h), '缩放')
}

const sizeText = computed(() => {
  const a = im.image.value
  const b = im.result.value
  if (!a) return ''
  if (!b) return `${a.width} × ${a.height}`
  return `${a.width} × ${a.height} → ${b.width} × ${b.height}`
})

/** 预览用：结果图最大显示 400px，避免大图撑破布局 */
const previewSrc = computed(() => im.outSrc.value || im.src.value)
</script>

<template>
  <Page title="像素缩放" sub="整数倍放大保持硬边；自定义尺寸走重采样">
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
          <div class="row" style="margin-top: 10px">
            <button class="btn btn-ghost btn-sm" @click="im.clear()">重新选择</button>
            <div class="spacer"></div>
            <span class="badge">{{ im.image.value.colors }} 色</span>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">🔍 整数倍缩放</div>
        <div class="segmented">
          <button
            v-for="f in FACTORS"
            :key="f"
            :class="{ active: f === factor }"
            @click="factor = f"
          >
            {{ f }}×
          </button>
        </div>
        <div class="row" style="margin-top: 12px">
          <button class="btn btn-primary" :disabled="!im.hasImage.value || im.busy.value" @click="doScale">
            {{ im.busy.value ? '处理中…' : '整数倍缩放' }}
          </button>
          <span class="muted">最近邻，不产生中间色</span>
        </div>

        <div class="hsep"></div>

        <div class="card-title">📏 自定义尺寸</div>
        <div class="row">
          <span class="muted" style="width: 2.4em">宽</span>
          <input v-model.number="customW" class="input input-sm num" type="number" min="1" @input="syncH" />
          <span class="muted" style="width: 2.4em">高</span>
          <input v-model.number="customH" class="input input-sm num" type="number" min="1" @input="syncW" />
        </div>
        <label class="check" style="margin-top: 10px">
          <input v-model="keepRatio" type="checkbox" />
          锁定原始宽高比
        </label>
        <div class="row" style="margin-top: 12px">
          <button class="btn" :disabled="!im.hasImage.value || im.busy.value" @click="doResize">
            缩放到该尺寸
          </button>
        </div>

        <div class="hsep"></div>
        <div class="kv">
          <span>尺寸</span><span class="mono">{{ sizeText || '—' }}</span>
        </div>
        <div class="kv">
          <span>放大倍数</span>
          <span class="mono">
            {{ im.result.value && im.image.value ? (im.result.value.width / im.image.value.width).toFixed(2) + '×' : '—' }}
          </span>
        </div>
        <div class="row" style="margin-top: 12px">
          <button class="btn btn-primary" :disabled="!im.result.value" @click="im.saveAs('scaled.png')">
            保存结果
          </button>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="card-title">👀 预览</div>
      <div v-if="im.hasImage.value" class="big-preview checker">
        <img :src="previewSrc" class="pixelated" alt="" />
      </div>
      <div v-else class="empty">
        <div class="big">🔍</div>
        <div>先拖入一张待放大的像素图</div>
      </div>
    </div>

    <div v-if="im.result.value" class="card" style="margin-top: 14px">
      <div class="card-title">🔍 前后对比</div>
      <ImagePane
        :before="im.image.value.png"
        :after="im.result.value.png"
        before-label="原图"
        after-label="放大后"
        :before-meta="`${im.image.value.width}×${im.image.value.height}`"
        :after-meta="`${im.result.value.width}×${im.result.value.height}`"
        :max-height="360"
      />
    </div>
  </Page>
</template>

<style scoped>
.big-preview {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 400px;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background: var(--preview-bg);
  padding: 8px;
}
.big-preview img {
  max-width: 100%;
  max-height: 400px;
  object-fit: contain;
}
.num {
  width: 5.5em;
  flex: none;
}
.segmented {
  flex-wrap: wrap;
}
</style>
