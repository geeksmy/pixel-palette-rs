<script setup>
/**
 * 风格迁移 —— 把一张图重映射到另一套调色板（换个配色"气质"）。
 *
 * 流程：原图 --quantize(n)--> 源调色板（同时拿到量化后的图）
 *       源图 --applyPalette(目标色)--> 结果图
 * 目标色板可来自内置色板库，也可手写 hex。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import Swatch from '../components/ui/Swatch.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { useImage } from '../lib/useImage'
import { bareB64 } from '../lib/util'

const im = useImage()

/* ------------------------------------------------------------ 参数 */
const sourceKind = ref('builtin') // builtin / custom
const palettes = ref([])
const paletteId = ref('')
const srcColors = ref(16) // 源图量化色数
const customText = ref('#2B2B3C\n#5A5A78\n#9B9BB4\n#E8E8F0\n#FF8C00')

const busy = ref(false)
const applied = ref(false) // 是否已经跑过一次

/* 源调色板（quantize 得到） */
const sourcePal = ref([])

/* ------------------------------------------------------------ 派生 */
const picked = computed(() => palettes.value.find((p) => p.id === paletteId.value) || null)

/** 解析自定义 hex 文本：支持 3 位 / 6 位，允许逗号、分号、空白分隔 */
function parseHexList(src) {
  const parts = String(src || '')
    .split(/[\s,;，；]+/)
    .map((s) => s.trim())
    .filter(Boolean)
  const out = []
  let bad = 0
  for (const p of parts) {
    let s = p.startsWith('#') ? p : '#' + p
    if (/^#[0-9a-fA-F]{3}$/.test(s)) {
      s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3]
    }
    if (!/^#[0-9a-fA-F]{6}$/.test(s)) {
      bad++
      continue
    }
    out.push(s.toUpperCase())
  }
  return { out, bad }
}

/** 当前生效的目标色板 */
const targetPal = computed(() => {
  if (sourceKind.value === 'builtin') return picked.value?.colors || []
  return parseHexList(customText.value).out
})

const canRun = computed(() => !!im.image.value?.png && targetPal.value.length > 0)

/* ------------------------------------------------------------ 数据 */
async function loadPalettes() {
  try {
    const list = await api.palette.paletteAll()
    palettes.value = list || []
    if (!paletteId.value && palettes.value.length) paletteId.value = palettes.value[0].id
  } catch (e) {
    toast(String(e), 3000)
  }
}

function onLoaded(img) {
  im.set(img)
  applied.value = false
  sourcePal.value = []
}

/* ------------------------------------------------------------ 执行 */
async function run() {
  if (!canRun.value || busy.value) return
  const colors = targetPal.value
  if (colors.length < 2) {
    toast('目标调色板至少要有 2 个颜色', 2500)
    return
  }
  busy.value = true
  try {
    const png = bareB64(im.image.value.png)
    // 1. 量化拿源调色板（顺便看原图的配色构成）
    const q = await api.ops.quantize(png, Math.max(2, Math.min(32, Number(srcColors.value) || 16)))
    sourcePal.value = q?.palette || []
    // 2. 用源图直接套目标色板
    const out = await api.ops.applyPalette(png, colors)
    im.setResult(out)
    applied.value = true
    toast(`已套用 ${colors.length} 色`, 2000)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

async function save() {
  await im.saveAs('style-transfer.png')
}

function reset() {
  im.clear()
  sourcePal.value = []
  applied.value = false
}

onMounted(loadPalettes)
</script>

<template>
  <Page title="风格迁移" sub="把作品的配色换成另一套调色板">
    <div class="grid-2" style="align-items: start; gap: 14px">
      <!-- 左：载图 + 参数 -->
      <div class="col" style="gap: 14px">
        <div class="card">
          <div class="card-title">1️⃣ 选择图片</div>
          <ImageDrop label="把图片拖到这里，或点击选择" :height="170" @loaded="onLoaded" />
          <div v-if="im.image.value" class="row-wrap" style="margin-top: 8px">
            <span class="badge">{{ im.image.value.width }} × {{ im.image.value.height }}</span>
            <span class="spacer"></span>
            <button class="btn btn-sm btn-ghost" @click="reset">清除</button>
          </div>
        </div>

        <div class="card">
          <div class="card-title">2️⃣ 目标调色板</div>

          <div class="segmented" style="margin-bottom: 12px">
            <button :class="{ active: sourceKind === 'builtin' }" @click="sourceKind = 'builtin'">
              内置色板
            </button>
            <button :class="{ active: sourceKind === 'custom' }" @click="sourceKind = 'custom'">
              自定义颜色
            </button>
          </div>

          <template v-if="sourceKind === 'builtin'">
            <select v-model="paletteId" class="input">
              <option v-for="p in palettes" :key="p.id" :value="p.id">
                {{ p.name }}（{{ p.colors?.length || 0 }} 色 · {{ p.category }}）
              </option>
            </select>
            <div v-if="picked?.desc" class="muted desc">{{ picked.desc }}</div>
          </template>

          <template v-else>
            <textarea
              v-model="customText"
              class="textarea mono"
              rows="6"
              placeholder="每行一个 #RRGGBB"
            ></textarea>
            <div class="muted desc">每行一个 hex，支持 #RGB 简写；逗号分隔也行。</div>
          </template>

          <div class="hsep"></div>

          <div class="field">
            <span class="muted">源色数</span>
            <input v-model.number="srcColors" class="slider" type="range" min="2" max="32" step="1" />
            <span class="mono val">{{ srcColors }}</span>
          </div>

          <div class="row-wrap" style="margin-top: 14px">
            <button class="btn btn-primary" :disabled="!canRun || busy" @click="run">
              {{ busy ? '处理中…' : '🎨 套用调色板' }}
            </button>
            <button class="btn" :disabled="!im.result.value" @click="save">保存</button>
          </div>
        </div>
      </div>

      <!-- 右：预览 + 色板对照 -->
      <div class="col" style="gap: 14px">
        <div class="card">
          <div class="card-title">🖼 前后对比</div>
          <div v-if="!im.image.value" class="empty">
            <div class="big">🎨</div>
            <div>先载入一张图片，再选一套目标色板</div>
          </div>
          <ImagePane
            v-else
            :before="im.image.value.png"
            :after="im.result.value?.png || ''"
            before-label="原图"
            after-label="迁移后"
            :max-height="300"
          />
        </div>

        <div class="card">
          <div class="card-title">🎨 色板对照</div>
          <div v-if="!im.image.value" class="muted">载入图片后显示</div>
          <template v-else>
            <div class="pal-block">
              <div class="pal-head">
                <span class="muted">源色板</span>
                <span class="muted mono">{{ sourcePal.length }} 色</span>
              </div>
              <div v-if="sourcePal.length" class="pal">
                <Swatch v-for="(c, i) in sourcePal" :key="'s' + i + c" :color="c" :size="26" />
              </div>
              <div v-else class="muted small">点「套用调色板」后显示量化结果</div>
            </div>

            <div class="hsep"></div>

            <div class="pal-block">
              <div class="pal-head">
                <span class="muted">目标色板</span>
                <span class="muted mono">{{ targetPal.length }} 色</span>
              </div>
              <div v-if="targetPal.length" class="pal">
                <Swatch v-for="(c, i) in targetPal" :key="'t' + i + c" :color="c" :size="26" />
              </div>
              <div v-else class="muted small">还没有可用的目标颜色</div>
            </div>
          </template>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 9px 0;
}
.field > .muted:first-child {
  width: 4.2em;
  flex: none;
  font-size: 0.92em;
}
.field .slider {
  flex: 1;
}
.val {
  width: 2.6em;
  text-align: right;
  font-size: 0.9em;
  color: var(--text-2);
}
.desc {
  margin-top: 6px;
  font-size: 0.86em;
  line-height: 1.5;
}
.small {
  font-size: 0.86em;
}
.pal-block {
  margin: 4px 0;
}
.pal-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 7px;
  font-size: 0.9em;
}
.pal {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
}
</style>
