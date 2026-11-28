<script setup>
/**
 * 分辨率对照 —— 对齐 Qt 版 ResolutionCompareTab。
 * 同一张图分别缩到几个候选边长，排成一排直接比：
 * 哪个尺寸下细节还留得住、哪个已经开始糊。
 */
import { ref, computed, watch } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { dataUrl, bareB64 } from '../lib/util'

const CANDS = [16, 24, 32, 48, 64, 96, 128]
const im = useImage()

const picked = ref([16, 32, 64, 128])
const items = ref([]) // [{ size, png, width, height, busy }]
const busy = ref(false)

const hasPick = computed(() => picked.value.length > 0)

function toggle(n) {
  const i = picked.value.indexOf(n)
  if (i >= 0) picked.value.splice(i, 1)
  else picked.value = [...picked.value, n].sort((a, b) => a - b)
}

async function run() {
  if (!im.hasImage.value) {
    toast('请先选择一张图片')
    return
  }
  if (!hasPick.value) {
    toast('至少勾选一个目标尺寸')
    return
  }
  busy.value = true
  // 先占位，逐张填，网格不会跳
  items.value = picked.value.map((size) => ({ size, png: '', width: size, height: size, busy: true }))
  try {
    const png = bareB64(im.image.value.png)
    for (const it of items.value) {
      try {
        const r = await api.ops.resizeImage(png, it.size, it.size)
        if (r?.png) {
          it.png = r.png
          it.width = r.width
          it.height = r.height
        }
      } catch (e) {
        console.warn('缩放 ' + it.size + ' 失败', e)
      } finally {
        it.busy = false
      }
    }
  } finally {
    busy.value = false
  }
}

/** 采用某格尺寸：把裸 base64 存进 sessionStorage，供尺寸计算器读取 */
async function adopt(it) {
  if (!it.png) return
  try {
    sessionStorage.setItem('pp.resize.pick', it.png)
  } catch (e) {
    toast('写入失败：' + e, 3000)
    return
  }
  let ok = false
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(String(it.size))
      ok = true
    }
  } catch {
    ok = false
  }
  toast(`已采用 ${it.size}×${it.size}${ok ? '，边长已复制' : ''}`)
}

// 换图后清掉上一张的对照结果
watch(
  () => im.image.value,
  () => {
    items.value = []
  }
)

/** 每格的预览倍率：统一放到约 128px 大小，小图看得清、大图不爆 */
function previewStyle(it) {
  const k = Math.max(1, Math.min(6, Math.round(128 / it.size)))
  return { width: it.size * k + 'px', height: it.size * k + 'px' }
}
</script>

<template>
  <Page title="分辨率对照" sub="同一张图缩到不同边长，看哪个尺寸既省像素又保得住细节">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">🔍 原图</div>
        <ImageDrop v-if="!im.hasImage.value" @loaded="im.set" />
        <template v-else>
          <div class="checker drop-box">
            <img :src="dataUrl(im.image.value.png)" class="pixelated" alt="" />
          </div>
          <div class="row" style="margin-top: 10px">
            <span class="muted mono">{{ im.image.value.width }} × {{ im.image.value.height }}</span>
            <span class="spacer"></span>
            <button class="btn btn-sm btn-ghost" @click="im.clear()">换一张</button>
          </div>
        </template>
      </div>

      <div class="card">
        <div class="card-title">目标边长</div>
        <div class="row-wrap">
          <label v-for="n in CANDS" :key="n" class="check">
            <input type="checkbox" :checked="picked.includes(n)" @change="toggle(n)" />
            {{ n }}
          </label>
        </div>
        <div class="row" style="margin-top: 10px">
          <button class="btn btn-sm" @click="picked = [16, 32, 64, 128]">默认</button>
          <button class="btn btn-sm" @click="picked = [...CANDS]">全选</button>
          <button class="btn btn-sm" @click="picked = []">清空</button>
        </div>

        <div class="hsep"></div>
        <div class="row">
          <button class="btn btn-primary grow" :disabled="busy || !im.hasImage.value || !hasPick" @click="run">
            {{ busy ? '生成中…' : `生成 ${picked.length} 个尺寸` }}
          </button>
        </div>
        <p class="muted" style="margin: 10px 0 0">
          点击任意一格即可「采用此尺寸」，边长会写入剪贴板，图会存到
          <span class="mono">pp.resize.pick</span>。
        </p>
      </div>
    </div>

    <div v-if="items.length" class="card" style="margin-top: 14px">
      <div class="card-title">对照结果</div>
      <div class="res-grid">
        <div v-for="it in items" :key="it.size" class="res-cell" :class="{ ready: !!it.png }" @click="adopt(it)">
          <div class="res-stage checker">
            <img v-if="it.png" :src="dataUrl(it.png)" class="pixelated" :style="previewStyle(it)" alt="" />
            <span v-else class="muted">{{ it.busy ? '生成中…' : '失败' }}</span>
          </div>
          <div class="res-label">
            <span class="mono">{{ it.size }} × {{ it.size }}</span>
            <span class="muted">{{ it.width }}×{{ it.height }}</span>
          </div>
        </div>
      </div>
    </div>

    <div v-else class="card" style="margin-top: 14px">
      <div class="empty">
        <span class="big">🔍</span>
        <span>勾选几个目标边长，然后点「生成」开始对照</span>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.drop-box {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 220px;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  padding: 8px;
  overflow: hidden;
}
.drop-box img {
  max-width: 100%;
  max-height: 300px;
  object-fit: contain;
  display: block;
}
.res-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 12px;
}
.res-cell {
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
  padding: 8px;
  background: var(--bg-alt);
  transition: border-color 0.12s, background 0.12s;
}
.res-cell.ready {
  cursor: pointer;
}
.res-cell.ready:hover {
  border-color: var(--accent);
  background: var(--hover-bg);
}
.res-stage {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 148px;
  border-radius: var(--radius-input);
  border: 1px solid var(--border-soft);
  overflow: hidden;
}
.res-stage img {
  image-rendering: pixelated;
  display: block;
  max-width: 100%;
  max-height: 100%;
}
.res-label {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  margin-top: 6px;
  font-size: 11.5px;
}
</style>
