<script setup>
/**
 * 🎬 素材合成台 —— 精灵图拆帧、横排拼接、合成 GIF。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dataUrl, bareB64, pickSave, uid } from '../lib/util'

const sheet = ref(null)
const cols = ref(4)
const rows = ref(4)
const marginX = ref(0)
const marginY = ref(0)
const spacingX = ref(0)
const spacingY = ref(0)

const frames = ref([]) // [{ id, png, width, height }]
const selected = ref(0)
const merged = ref(null)
const busy = ref(false)
const detected = ref(false)

function setSheet(img) {
  sheet.value = img
  frames.value = []
  merged.value = null
  detected.value = false
}

/** 自动识别行列与间距 */
async function detect() {
  if (!sheet.value) return
  busy.value = true
  try {
    const d = await api.image.spriteDetect(sheet.value.png)
    cols.value = d.cols ?? cols.value
    rows.value = d.rows ?? rows.value
    marginX.value = d.margin_x ?? marginX.value
    marginY.value = d.margin_y ?? marginY.value
    spacingX.value = d.spacing_x ?? spacingX.value
    spacingY.value = d.spacing_y ?? spacingY.value
    detected.value = true
    toast(`识别为 ${cols.value} × ${rows.value}`)
  } catch (e) {
    toast('识别失败：' + e, 3000)
  } finally {
    busy.value = false
  }
}

/** 拆帧 */
async function split() {
  if (!sheet.value) return
  busy.value = true
  try {
    const list = await api.image.spriteFrames(
      sheet.value.png,
      cols.value,
      rows.value,
      marginX.value,
      marginY.value,
      spacingX.value,
      spacingY.value
    )
    frames.value = (list || []).map((f) => ({
      id: uid(),
      png: f.png || f,
      width: f.width,
      height: f.height
    }))
    selected.value = 0
    merged.value = null
    toast(`拆出 ${frames.value.length} 帧`)
  } catch (e) {
    toast('拆帧失败：' + e, 3000)
  } finally {
    busy.value = false
  }
}

/** 横向拼接所有帧 */
async function concat() {
  if (!frames.value.length) return
  busy.value = true
  try {
    merged.value = await api.image.concatHorizontal(frames.value.map((f) => f.png), 0)
    toast('已拼接')
  } catch (e) {
    toast('拼接失败：' + e, 3000)
  } finally {
    busy.value = false
  }
}

async function exportOne() {
  const f = frames.value[selected.value]
  if (!f) return
  const p = await pickSave(`frame_${selected.value + 1}.png`, 'png', 'PNG')
  if (!p) return
  try {
    await api.image.exportImage(f.png, p)
    toast('已保存 ' + p, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3000)
  }
}

async function exportMerged() {
  if (!merged.value) return
  const p = await pickSave('sheet_merged.png', 'png', 'PNG')
  if (!p) return
  try {
    await api.image.exportImage(merged.value.png, p)
    toast('已保存 ' + p, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3000)
  }
}

async function toGif() {
  if (!frames.value.length) return
  const p = await pickSave('from_sheet.gif', 'gif', 'GIF')
  if (!p) return
  try {
    await api.image.gifSave(frames.value.map((f) => f.png), frames.value.map(() => 100), p, -1)
    toast('已导出 ' + p, 2600)
  } catch (e) {
    toast('导出失败：' + e, 3000)
  }
}

const frameCount = computed(() => frames.value.length)
</script>

<template>
  <Page title="素材合成台" sub="把精灵图拆成帧、横向拼接，或直接转成 GIF">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">精灵图</div>
        <ImageDrop v-if="!sheet" label="拖入或点击选择精灵图" @loaded="setSheet" />
        <div v-else>
          <div class="sheet-wrap">
            <img :src="dataUrl(sheet.png)" class="pixelated sheet" />
          </div>
          <div class="row" style="margin-top: 8px">
            <span class="muted">{{ sheet.width }}×{{ sheet.height }} · {{ sheet.colors }} 色</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="setSheet(null)">换图</button>
          </div>
        </div>

        <div class="hsep"></div>
        <div class="grid-fields">
          <label class="f"><span>列</span><input v-model.number="cols" class="input input-sm" type="number" min="1" max="64" /></label>
          <label class="f"><span>行</span><input v-model.number="rows" class="input input-sm" type="number" min="1" max="64" /></label>
          <label class="f"><span>边距X</span><input v-model.number="marginX" class="input input-sm" type="number" min="0" /></label>
          <label class="f"><span>边距Y</span><input v-model.number="marginY" class="input input-sm" type="number" min="0" /></label>
          <label class="f"><span>间距X</span><input v-model.number="spacingX" class="input input-sm" type="number" min="0" /></label>
          <label class="f"><span>间距Y</span><input v-model.number="spacingY" class="input input-sm" type="number" min="0" /></label>
        </div>

        <div class="row-wrap" style="margin-top: 10px">
          <button class="btn btn-sm" :disabled="!sheet || busy" @click="detect">自动识别</button>
          <button class="btn btn-sm btn-primary" :disabled="!sheet || busy" @click="split">拆帧</button>
          <button class="btn btn-sm" :disabled="!frameCount" @click="concat">横向拼接</button>
          <button class="btn btn-sm" :disabled="!frameCount" @click="toGif">合成 GIF</button>
        </div>
        <div v-if="detected" class="muted" style="margin-top: 8px">
          已按自动识别的参数填好，可手动微调后再拆帧。
        </div>
      </div>

      <div class="card">
        <div class="card-title">结果</div>
        <div v-if="!frames.length && !merged" class="empty">载入精灵图并点击「拆帧」</div>
        <template v-else>
          <div v-if="merged" style="margin-bottom: 12px">
            <div class="muted" style="margin-bottom: 4px">拼接图</div>
            <div class="sheet-wrap">
              <img :src="dataUrl(merged.png)" class="pixelated sheet" />
            </div>
            <button class="btn btn-sm" style="margin-top: 6px" @click="exportMerged">保存拼接图</button>
          </div>
          <div v-if="frames.length">
            <div class="row" style="margin-bottom: 6px">
              <span class="muted">共 {{ frameCount }} 帧</span>
              <span class="spacer"></span>
              <button class="btn btn-sm" @click="exportOne">导出选中帧</button>
            </div>
            <div class="frames">
              <div
                v-for="(f, i) in frames"
                :key="f.id"
                class="frame"
                :class="{ active: i === selected }"
                @click="selected = i"
              >
                <img :src="dataUrl(f.png)" class="pixelated" />
                <span class="no">{{ i + 1 }}</span>
              </div>
            </div>
            <div class="muted" style="margin-top: 8px">
              第 {{ selected + 1 }} 帧
              <span v-if="frames[selected]">· {{ frames[selected].width }}×{{ frames[selected].height }}</span>
            </div>
          </div>
        </template>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.sheet-wrap {
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: 8px;
  padding: 8px;
  display: flex;
  justify-content: center;
  overflow: auto;
}
.sheet {
  max-width: 100%;
  max-height: 260px;
  object-fit: contain;
}
.grid-fields {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
}
.f {
  display: flex;
  align-items: center;
  gap: 6px;
}
.f > span {
  font-size: 0.85em;
  color: var(--text-2);
  flex: none;
}
.frames {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  max-height: 300px;
  overflow: auto;
}
.frame {
  position: relative;
  border: 2px solid var(--border);
  border-radius: 6px;
  padding: 3px;
  cursor: pointer;
  background: var(--card-2);
}
.frame.active {
  border-color: var(--accent);
}
.frame img {
  width: 56px;
  height: 56px;
  object-fit: contain;
  display: block;
}
.no {
  position: absolute;
  right: 3px;
  bottom: 2px;
  font-size: 10px;
  color: var(--text-dim);
}
</style>
