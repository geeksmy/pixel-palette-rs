<script setup>
/**
 * 📤 导出与分享中心 —— 统一出口：图片导出、调色板文本、历史记录。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dataUrl, bareB64, pickSave, dt, fmtBytes, copyText } from '../lib/util'

const img = ref(null)
const colors = ref([])
const paletteName = ref('我的配色')

const fmt = ref('png')
const quality = ref(92)
const scale = ref(1)
const busy = ref(false)
const history = ref([])

const FORMATS = [
  { id: 'png', name: 'PNG', note: '无损，保留透明' },
  { id: 'jpg', name: 'JPG', note: '有损，体积小' },
  { id: 'webp', name: 'WebP', note: '体积更小' },
  { id: 'bmp', name: 'BMP', note: '无压缩' },
]
const SCALES = [1, 2, 3, 4, 6, 8]

const outSize = computed(() =>
  img.value ? `${img.value.width * scale.value} × ${img.value.height * scale.value}` : '—'
)

async function loadHistory() {
  try {
    history.value = await api.store.exportHistory()
  } catch (e) {
    history.value = []
  }
}

onMounted(loadHistory)

function onLoaded(i) {
  img.value = i
  colors.value = (i.palette || []).slice(0, 32)
}

async function doExportImage() {
  if (!img.value) return toast('先载入一张图')
  const path = await pickSave(`export.${fmt.value}`, fmt.value, FORMATS.find((f) => f.id === fmt.value)?.name)
  if (!path) return
  busy.value = true
  try {
    let png = img.value.png
    if (scale.value > 1) {
      const r = await api.ops.scaleImage(png, scale.value)
      png = r.png
    }
    const r = await api.image.exportImage(png, path, quality.value)
    await api.store.exportRecord({
      tool_name: '导出中心',
      description: `${img.value.width}×${img.value.height} → ${fmt.value.toUpperCase()}`,
      kind: 'image',
      file_path: path,
      thumbnail_base64: '',
      data: { format: fmt.value, scale: scale.value, quality: quality.value },
    })
    toast('已导出 ' + path)
    loadHistory()
  } catch (e) {
    toast(String(e))
  } finally {
    busy.value = false
  }
}

async function exportGpl() {
  if (!colors.value.length) return toast('还没有调色板')
  const path = await pickSave(`${paletteName.value}.gpl`, 'gpl', 'GIMP 调色板')
  if (!path) return
  try {
    await api.palette.paletteExportGpl(paletteName.value, colors.value, path)
    await api.store.exportRecord({
      tool_name: '导出中心',
      description: `GPL 调色板 ${colors.value.length} 色`,
      kind: 'palette',
      file_path: path,
      thumbnail_base64: '',
      data: { count: colors.value.length },
    })
    toast('已导出 GPL')
    loadHistory()
  } catch (e) {
    toast(String(e))
  }
}

async function copyAseprite(kind) {
  if (!colors.value.length) return toast('还没有调色板')
  try {
    const text = await api.palette.paletteText(kind, paletteName.value, colors.value)
    await copyText(text)
    toast('已复制 ' + (kind === 'hex' ? 'Aseprite HEX 列表' : 'RGB 列表'))
  } catch (e) {
    toast(String(e))
  }
}

async function clearHistory() {
  await api.store.exportClear()
  history.value = []
  toast('历史已清空')
}

async function removeOne(i) {
  await api.store.exportRemove(i)
  loadHistory()
}

function typeBadge(k) {
  return { image: '图片', report: '报告', palette: '调色板', chart: '图表' }[k] || k
}
</script>

<template>
  <Page title="导出与分享" sub="统一导出图片与调色板、生成分享文本、查看导出历史">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">图片来源</div>
        <ImageDrop v-if="!img" label="拖入或点击选择要导出的图片" @loaded="onLoaded" />
        <template v-else>
          <div class="row">
            <span class="muted">{{ img.width }}×{{ img.height }} · {{ img.colors }} 色</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="img = null">换图</button>
          </div>
          <div class="thumb">
            <img :src="dataUrl(img.png)" class="pixelated" alt="预览" />
          </div>
        </template>

        <div class="hsep"></div>
        <div class="card-title">图片导出</div>
        <div class="segmented" style="margin-bottom: 10px">
          <button
            v-for="f in FORMATS"
            :key="f.id"
            :class="['seg-btn', { on: fmt === f.id }]"
            :title="f.note"
            @click="fmt = f.id"
          >
            {{ f.name }}
          </button>
        </div>
        <label class="field">
          <span>放大</span>
          <select v-model.number="scale" class="input input-sm">
            <option v-for="s in SCALES" :key="s" :value="s">{{ s }}×</option>
          </select>
          <b class="mono">{{ outSize }}</b>
        </label>
        <label v-if="fmt === 'jpg' || fmt === 'webp'" class="field">
          <span>质量</span>
          <input v-model.number="quality" class="slider grow" type="range" min="40" max="100" />
          <b class="mono">{{ quality }}</b>
        </label>
        <button class="btn btn-primary btn-block" :disabled="!img || busy" style="margin-top: 8px" @click="doExportImage">
          导出图片
        </button>
      </div>

      <div class="card">
        <div class="card-title">调色板导出</div>
        <label class="field">
          <span>名称</span>
          <input v-model="paletteName" class="input grow" placeholder="调色板名称" />
        </label>
        <div class="swatches">
          <span v-for="(c, i) in colors" :key="i" class="sw" :style="{ background: c }" :title="c"></span>
          <span v-if="!colors.length" class="muted">载入图片后会自动提取配色</span>
        </div>
        <div class="row" style="margin-top: 10px">
          <button class="btn btn-sm" :disabled="!colors.length" @click="exportGpl">导出 .gpl</button>
          <button class="btn btn-sm" :disabled="!colors.length" @click="copyAseprite('hex')">复制 HEX 列表</button>
          <button class="btn btn-sm" :disabled="!colors.length" @click="copyAseprite('rgb')">复制 RGB 列表</button>
        </div>
        <div class="hint" style="margin-top: 8px">
          GPL 可直接拖进 GIMP/Krita/Aseprite；HEX 列表适合贴到 Aseprite 的 Palette → Load from text。
        </div>

        <div class="hsep"></div>
        <div class="card-title">分享文本</div>
        <div class="share">
          <div class="share-line">
            <b>{{ paletteName }}</b>
            <span class="muted">{{ colors.length }} 色</span>
          </div>
          <div class="share-hex mono">{{ colors.join(', ') || '（无）' }}</div>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 14px">
      <div class="row">
        <div class="card-title" style="margin: 0">导出历史</div>
        <span class="spacer"></span>
        <span class="muted">{{ history.length }} 条</span>
        <button class="btn btn-sm" :disabled="!history.length" @click="clearHistory">清空</button>
      </div>
      <div v-if="!history.length" class="empty">还没有导出记录</div>
      <div v-else class="table" style="margin-top: 8px">
        <div class="tr th">
          <span>时间</span><span>工具</span><span>类型</span><span>说明</span><span>路径</span><span></span>
        </div>
        <div v-for="(h, i) in history" :key="i" class="tr">
          <span class="muted">{{ dt(h.time) }}</span>
          <span>{{ h.tool_name }}</span>
          <span class="badge">{{ typeBadge(h.kind) }}</span>
          <span class="muted ellip" :title="h.description">{{ h.description }}</span>
          <span class="mono ellip" :title="h.file_path">{{ h.file_path }}</span>
          <span><button class="btn btn-sm" @click="removeOne(i)">删</button></span>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}
.field > span:first-child {
  width: 40px;
  flex: none;
  color: var(--text-2);
  font-size: 0.9em;
}
.thumb {
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: 8px;
  padding: 8px;
  display: flex;
  justify-content: center;
  margin-top: 8px;
}
.thumb img {
  max-width: 100%;
  max-height: 200px;
  image-rendering: pixelated;
}
.swatches {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  min-height: 26px;
  align-items: center;
}
.sw {
  width: 22px;
  height: 22px;
  border-radius: 4px;
  border: 1px solid var(--border-soft);
}
.share {
  background: var(--card-2);
  border: 1px solid var(--border-soft);
  border-radius: 8px;
  padding: 10px 12px;
}
.share-line {
  display: flex;
  gap: 10px;
  align-items: baseline;
  margin-bottom: 6px;
}
.share-hex {
  font-size: 0.85em;
  color: var(--text-2);
  word-break: break-all;
  line-height: 1.6;
}
.table .tr {
  display: grid;
  grid-template-columns: 110px 90px 66px 1fr 1fr 40px;
  gap: 8px;
  padding: 6px 4px;
  border-bottom: 1px solid var(--border-soft);
  font-size: 0.88em;
  align-items: center;
}
.table .th {
  color: var(--text-dim);
  font-size: 0.82em;
  border-bottom: 1px solid var(--border);
}
.ellip {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
