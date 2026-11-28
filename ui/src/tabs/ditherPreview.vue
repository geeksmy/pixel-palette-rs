<script setup>
/**
 * 抖动预览 —— 对齐 Qt 版 DitherPreviewTab。
 *
 * 图案预览：直接生成 size×size 的 4×4 Bayer 矩阵抖动图案，放大到 288px 看效果。
 * 图片抖动：拿一张图按同样参数出一张抖动结果，前后对比可保存。
 * 两个模式各自保存状态，来回切换不会丢参数。
 */
import { ref, computed, watch, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import api from '../lib/api'
import { useImage, useAsync } from '../lib/useImage'
import { dataUrl } from '../lib/util'
import { toast } from '../lib/state'

const mode = ref('pattern') // pattern | image

/* ------------------------------------------------------------ 图案预览 */
const p1 = ref('#FF8C00')
const p2 = ref('#1E1E1E')
const pSize = ref(32)
const pRatio = ref(50) // 0..100 → 0..1

const pattern = ref(null) // ImagePayload
const patternJob = useAsync()

const patternSrc = computed(() => (pattern.value ? dataUrl(pattern.value.png) : ''))

async function renderPattern() {
  const r = await patternJob.call(
    () => api.effects.ditherPattern(p1.value, p2.value, pSize.value, pRatio.value / 100),
    '生成抖动图案'
  )
  if (r) pattern.value = r
}

/* ------------------------------------------------------------ 图片抖动 */
const im = useImage()
const c1 = ref('#FF8C00')
const c2 = ref('#1E1E1E')
const iSize = ref(32)
const iRatio = ref(50)

async function runImage() {
  await im.run(
    (png) => api.effects.ditherPreview(png, c1.value, c2.value, iSize.value, iRatio.value / 100),
    '抖动'
  )
}

/* ------------------------------------------------------------ 公共 */
/** 切换模式时按需触发一次，避免进页面就白跑两遍 */
function onModeChange() {
  if (mode.value === 'pattern' && !pattern.value) renderPattern()
  if (mode.value === 'image' && im.hasImage.value && !im.result.value) runImage()
}

watch([p1, p2, pSize, pRatio], renderPattern)

/**
 * 跨页联动：参考图简化页把结果裸 base64 存进 `pp.dither.src`，
 * 进本页时读一次，直接落到「图片抖动」的原图上。
 */
async function consumeIncoming() {
  let b64 = null
  try {
    b64 = sessionStorage.getItem('pp.dither.src')
  } catch {
    return
  }
  if (!b64) return
  sessionStorage.removeItem('pp.dither.src')
  try {
    const r = await api.image.loadImagePng(b64)
    if (r) {
      im.set(r)
      mode.value = 'image'
      toast('已载入参考图简化页发来的图片')
    }
  } catch (e) {
    toast('载入联动图片失败：' + e)
  }
}

/** 抖动图案库发来的双色（pp.dither.c1 / pp.dither.c2），读到就套用到两种模式 */
function consumeColors() {
  try {
    const a = sessionStorage.getItem('pp.dither.c1')
    const b = sessionStorage.getItem('pp.dither.c2')
    if (!a && !b) return false
    sessionStorage.removeItem('pp.dither.c1')
    sessionStorage.removeItem('pp.dither.c2')
    const ok = /^#[0-9A-Fa-f]{6}$/
    if (a && ok.test(a)) {
      p1.value = a.toUpperCase()
      c1.value = a.toUpperCase()
    }
    if (b && ok.test(b)) {
      p2.value = b.toUpperCase()
      c2.value = b.toUpperCase()
    }
    return true
  } catch {
    return false
  }
}

onMounted(() => {
  const carried = consumeColors()
  renderPattern()
  consumeIncoming()
  if (carried) toast('已套用抖动图案库的双色')
})
</script>

<template>
  <Page title="抖动预览" sub="用有序抖动在两色之间做出像素级的过渡">
    <!-- 模式切换 -->
    <div class="row" style="margin-bottom: 14px">
      <div class="segmented">
        <button :class="{ active: mode === 'pattern' }" @click="mode = 'pattern'; onModeChange()">
          图案预览
        </button>
        <button :class="{ active: mode === 'image' }" @click="mode = 'image'; onModeChange()">
          图片抖动
        </button>
      </div>
      <span class="muted">4×4 Bayer 矩阵，颜色 1 占比由「比例」控制</span>
    </div>

    <!-- ============ 图案预览 ============ -->
    <div v-if="mode === 'pattern'" class="grid-2">
      <div class="card">
        <div class="card-title">🎛 参数</div>
        <div class="col">
          <div class="row-wrap">
            <ColorField v-model="p1" label="颜色 1" />
            <ColorField v-model="p2" label="颜色 2" />
          </div>

          <div class="row">
            <span class="muted" style="width: 54px">尺寸</span>
            <input v-model.number="pSize" class="slider grow" type="range" min="8" max="64" step="1" />
            <span class="value-chip mono">{{ pSize }} px</span>
          </div>
          <div class="row">
            <span class="muted" style="width: 54px">比例</span>
            <input v-model.number="pRatio" class="slider grow" type="range" min="0" max="100" step="1" />
            <span class="value-chip mono">{{ pRatio }}%</span>
          </div>

          <button class="btn btn-primary" :disabled="patternJob.busy.value" @click="renderPattern">
            {{ patternJob.busy.value ? '生成中…' : '重新生成' }}
          </button>
        </div>
      </div>

      <div class="card">
        <div class="card-title">
          🔬 图案
          <span v-if="pattern" class="muted" style="font-weight: 400">
            {{ pattern.width }}×{{ pattern.height }} · {{ pattern.colors }} 色
          </span>
        </div>
        <div v-if="patternSrc" class="checker pattern-stage">
          <img :src="patternSrc" class="pixelated pattern-img" alt="抖动图案" />
        </div>
        <div v-else class="empty">
          <span class="big">🔬</span>
          <span>{{ patternJob.busy.value ? '生成中…' : '选两个颜色看看抖动图案' }}</span>
        </div>
      </div>
    </div>

    <!-- ============ 图片抖动 ============ -->
    <div v-else class="col">
      <div class="grid-2">
        <div class="card">
          <div class="card-title">🖼 原图</div>
          <ImageDrop v-if="!im.hasImage.value" @loaded="im.set" />
          <template v-else>
            <ImagePane
              :before="im.image.value.png"
              :before-meta="`${im.image.value.width}×${im.image.value.height} · ${im.image.value.colors} 色`"
              :max-height="240"
            />
            <div class="row" style="margin-top: 10px">
              <button class="btn btn-sm" @click="im.clear()">换一张</button>
            </div>
          </template>
        </div>

        <div class="card">
          <div class="card-title">🎛 参数</div>
          <div class="col">
            <div class="row-wrap">
              <ColorField v-model="c1" label="颜色 1" />
              <ColorField v-model="c2" label="颜色 2" />
            </div>
            <div class="row">
              <span class="muted" style="width: 54px">尺寸</span>
              <input v-model.number="iSize" class="slider grow" type="range" min="8" max="64" step="1" />
              <span class="value-chip mono">{{ iSize }} px</span>
            </div>
            <div class="row">
              <span class="muted" style="width: 54px">比例</span>
              <input v-model.number="iRatio" class="slider grow" type="range" min="0" max="100" step="1" />
              <span class="value-chip mono">{{ iRatio }}%</span>
            </div>
            <button class="btn btn-primary" :disabled="im.busy.value || !im.hasImage.value" @click="runImage">
              {{ im.busy.value ? '处理中…' : '应用抖动' }}
            </button>
            <p class="muted" style="margin: 0">抖动结果按当前参数重新生成，尺寸即矩阵平铺的单位大小。</p>
          </div>
        </div>
      </div>

      <div v-if="im.result.value" class="card">
        <div class="card-title">🔬 对比</div>
        <ImagePane
          :before="im.image.value.png"
          :after="im.result.value.png"
          before-label="原图"
          after-label="抖动结果"
          :before-meta="`${im.image.value.width}×${im.image.value.height}`"
          :after-meta="`${im.result.value.width}×${im.result.value.height}`"
        />
        <div class="row" style="margin-top: 12px">
          <button class="btn" @click="im.saveAs('dither.png')">保存结果</button>
        </div>
      </div>
      <div v-else-if="!im.hasImage.value" class="empty">
        <span class="big">🖼</span>
        <span>先拖入一张图片，再设置两色与尺寸。</span>
      </div>
    </div>
  </Page>
</template>

<style scoped>
/* 图案预览舞台：固定 288px 展示区，内部图片按 pixelated 放大 */
.pattern-stage {
  height: 288px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-card);
  overflow: hidden;
}
.pattern-img {
  width: 288px;
  height: 288px;
  object-fit: contain;
  image-rendering: pixelated;
}
</style>
