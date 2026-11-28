<script setup>
/**
 * 网格分析 —— 对齐 Qt 版 PixelGridAnalyzerTab。
 * 读一次网格体检报告（是否有整数缩放、建议倍率），
 * 再按建议倍率做最近邻放大，最后列出实际用色。
 */
import { ref } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64, copyText } from '../lib/util'

const im = useImage()
const info = ref(null)
const colors = ref([])
const scaled = ref(null)
const busy = ref(false)
const scaleUsed = ref(0)

async function onLoaded(img) {
  im.set(img)
  info.value = null
  colors.value = []
  scaled.value = null
  await analyze()
}

async function analyze() {
  if (!im.hasImage.value) return
  busy.value = true
  try {
    const png = bareB64(im.image.value.png)
    const [g, c] = await Promise.all([api.ops.gridAnalysis(png), api.ops.extractColors(png, 12)])
    info.value = g
    colors.value = Array.isArray(c) ? c : []
  } catch (e) {
    toast('分析失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

/** 按 N 倍做最近邻放大 */
async function scale(n) {
  if (!im.hasImage.value) return
  busy.value = true
  try {
    const r = await api.ops.scaleImage(bareB64(im.image.value.png), n)
    if (r?.png) {
      scaled.value = r
      scaleUsed.value = n
    }
  } catch (e) {
    toast('缩放失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

async function copyHex(c) {
  const ok = await copyText(c)
  toast(ok ? '已复制 ' + c : '复制失败')
}
</script>

<template>
  <Page title="网格分析" sub="判断这张图是不是整数倍缩放出来的，以及该按几倍还原">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🔎 原图</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="onLoaded" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :before-meta="`${im.image.value.width}×${im.image.value.height}`"
            before-label="原图"
          />
          <div class="row" style="margin-top: 10px">
            <button class="btn" :disabled="busy" @click="analyze">重新分析</button>
            <button class="btn btn-ghost" @click="im.clear()">换一张</button>
          </div>
        </template>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">体检报告</div>
          <div v-if="!info" class="empty">
            <span class="big">🔎</span>
            <span>{{ busy ? '分析中…' : '载入图片后自动分析' }}</span>
          </div>
          <template v-else>
            <div class="scale-hero">
              <span class="hero-num">{{ info.suggested_scale }}×</span>
              <span class="muted">建议缩放倍率</span>
            </div>
            <div class="kv"><span>尺寸</span><span class="mono">{{ info.width }} × {{ info.height }}</span></div>
            <div class="kv"><span>颜色数</span><span class="mono">{{ info.colors }}</span></div>
            <div class="kv"><span>总像素</span><span class="mono">{{ info.fills }}</span></div>
            <div class="kv">
              <span>像素完美</span>
              <span>
                <span class="badge" :class="info.is_pixel_perfect ? 'pga-badge-ok' : 'pga-badge-bad'">
                  {{ info.is_pixel_perfect ? '像素完美' : '非整数缩放' }}
                </span>
              </span>
            </div>
            <p class="muted" style="margin: 8px 0 0">{{ info.note }}</p>

            <div class="hsep"></div>
            <div class="muted" style="margin-bottom: 8px">按倍率缩放</div>
            <div class="row-wrap">
              <button
                v-for="n in [1, 2, 3, 4, 6, 8]"
                :key="n"
                class="btn btn-sm"
                :class="{ 'btn-primary': scaleUsed === n }"
                :disabled="busy"
                @click="scale(n)"
              >
                {{ n }}×
              </button>
            </div>
          </template>
        </div>

        <div class="card">
          <div class="card-title">🎨 实际用色</div>
          <div v-if="!colors.length" class="empty">
            <span class="big">🎨</span>
            <span>分析后会列出最多 12 个主色</span>
          </div>
          <div v-else class="row-wrap">
            <Swatch
              v-for="c in colors"
              :key="c"
              :color="c"
              :size="26"
              :title="c"
              show-hex
              @pick="copyHex"
            />
          </div>
        </div>
      </div>
    </div>

    <div v-if="scaled" class="card" style="margin-top: 14px">
      <div class="card-title">
        缩放结果
        <span class="badge" style="margin-left: auto">{{ scaleUsed }}× · {{ scaled.width }}×{{ scaled.height }}</span>
      </div>
      <ImagePane
        :before="im.image.value.png"
        :after="scaled.png"
        :after-meta="`${scaled.width}×${scaled.height}`"
        before-label="原图"
        after-label="放大后"
      />
      <div class="row" style="margin-top: 10px">
        <button class="btn" @click="im.setResult(scaled); im.saveAs('scaled.png')">保存</button>
      </div>
    </div>

    <div v-if="!im.hasImage.value" class="card" style="margin-top: 14px">
      <div class="empty">
        <span class="big">🖼</span>
        <span>拖入一张像素画，自动判断它是不是整数倍缩放的</span>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.scale-hero {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin: 2px 0 10px;
}
.hero-num {
  font-size: 2.2em;
  font-weight: 700;
  color: var(--accent);
  line-height: 1;
}
/* 绿/红语义徽标：浅色/深色主题各给一组，避免写死单一颜色 */
</style>

<style>
/* 语义徽标跨主题配色（与 .btn-danger 同样的处理方式） */
.pga-badge-ok {
  background: #e8f5e9;
  border-color: #66bb6a;
  color: #2e7d32;
}
.pga-badge-bad {
  background: #ffebee;
  border-color: #ef5350;
  color: #c62828;
}
html[data-theme='dark'] .pga-badge-ok {
  background: #1f3a24;
  border-color: #4caf50;
  color: #a5d6a7;
}
html[data-theme='dark'] .pga-badge-bad {
  background: #4a1f24;
  border-color: #e53935;
  color: #ff8a80;
}
</style>
