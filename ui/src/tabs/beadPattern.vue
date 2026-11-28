<script setup>
/**
 * 🫧 拼豆图纸 —— 把图片量化成有限色数，再按「豆钉格数」放大成带格线的图纸。
 * 后端一次返回预览图 + 每个格子的坐标/颜色，这里再用 CSS grid 复刻一遍，
 * 方便悬停查看每一颗豆的位置与颜色。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import { useImage } from '../lib/useImage'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dataUrl, bareB64, pickSave, pct } from '../lib/util'

const im = useImage()

const colors = ref(16) // 色数 4~32
const peg = ref(32) // 每颗豆占的格数 4~64
const busy = ref(false)
const result = ref(null) // { cols, rows, palette, counts, cells, preview, total }

function onLoaded(img) {
  im.set(img)
  result.value = null
}

/** 生成图纸：参数改动后手动点这里重算，避免滑一下就整页重绘 */
async function generate() {
  if (!im.image.value?.png) {
    toast('请先选择一张图片')
    return
  }
  busy.value = true
  try {
    result.value = await api.ops.makeBeadPattern(
      bareB64(im.image.value.png),
      colors.value,
      peg.value
    )
    toast(`已生成 ${result.value.cols} × ${result.value.rows} 图纸`)
  } catch (e) {
    toast('生成图纸失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

/** 图例：palette 与 counts 一一对应，按颗数降序 */
const legend = computed(() => {
  const r = result.value
  if (!r) return []
  const total = r.total || 1
  return r.palette
    .map((hex, i) => ({
      hex,
      count: r.counts[i] || 0,
      ratio: (r.counts[i] || 0) / total
    }))
    .sort((a, b) => b.count - a.count)
})

const gridStyle = computed(() => {
  const r = result.value
  if (!r) return {}
  // 列宽固定 20px；行也显式声明，避免整行透明时行高塌陷
  return {
    gridTemplateColumns: `repeat(${r.cols}, 20px)`,
    gridTemplateRows: `repeat(${r.rows}, 20px)`
  }
})

async function exportPng() {
  if (!result.value?.preview) return
  const path = await pickSave('bead.png', 'png', 'PNG')
  if (!path) return
  try {
    await api.image.exportImage(bareB64(result.value.preview), path)
    toast('已导出 ' + path, 2600)
  } catch (e) {
    toast('导出失败：' + e, 3500)
  }
}
</script>

<template>
  <Page title="拼豆图纸" sub="量化色数、按豆钉格数放大，生成可直接照着拼的图纸">
    <div class="grid-2">
      <!-- 原图 + 参数 -->
      <div class="card">
        <div class="card-title">原图</div>
        <ImageDrop v-if="!im.hasImage.value" label="拖入或点击选择图片" @loaded="onLoaded" />
        <template v-else>
          <ImagePane
            :before="im.image.value.png"
            :before-meta="`${im.image.value.width}×${im.image.value.height} · ${im.image.value.colors} 色`"
            :max-height="240"
          />
          <div class="row" style="margin-top: 8px">
            <span class="muted">{{ im.image.value.name || '已载入' }}</span>
            <span class="spacer"></span>
            <button class="btn btn-sm" @click="onLoaded(null)">换图</button>
          </div>
        </template>

        <div class="hsep"></div>
        <label class="field">
          <span>色数</span>
          <input v-model.number="colors" class="slider grow" type="range" min="4" max="32" step="1" />
          <b class="value-chip mono">{{ colors }}</b>
        </label>
        <label class="field">
          <span>豆钉格数</span>
          <input v-model.number="peg" class="slider grow" type="range" min="4" max="64" step="1" />
          <b class="value-chip mono">{{ peg }}</b>
        </label>
        <p class="muted hint">
          豆钉格数是一颗豆在图纸上占的像素格，越大图纸越清晰。改完参数点「生成图纸」重算。
        </p>

        <div class="row-wrap" style="margin-top: 10px">
          <button
            class="btn btn-primary"
            :disabled="!im.hasImage.value || busy"
            @click="generate"
          >
            {{ busy ? '生成中…' : '生成图纸' }}
          </button>
          <button class="btn" :disabled="!result" @click="exportPng">导出图纸 PNG</button>
        </div>
      </div>

      <!-- 预览 -->
      <div class="card">
        <div class="card-title">🖼 图纸预览</div>
        <div v-if="!result" class="empty">
          <span class="big">🫧</span>
          载入图片并点击「生成图纸」
        </div>
        <template v-else>
          <div class="preview-box">
            <img :src="dataUrl(result.preview)" class="pixelated preview-img" alt="拼豆图纸预览" />
          </div>
          <div class="row" style="margin-top: 8px">
            <span class="muted">图纸网格 {{ result.cols }} × {{ result.rows }}</span>
            <span class="spacer"></span>
            <span class="muted">{{ result.palette.length }} 色</span>
          </div>
        </template>
      </div>
    </div>

    <!-- 格子表 + 图例 -->
    <template v-if="result">
      <div class="card" style="margin-top: 14px">
        <div class="card-title">
          🧩 格子图
          <span class="muted" style="font-weight: 400">悬停查看每颗豆的颜色与坐标</span>
          <span class="spacer"></span>
          <span class="total">
            <b class="mono">{{ result.total }}</b>
            <span class="muted">颗</span>
          </span>
        </div>
        <div class="grid-scroll">
          <div class="bead-grid" :style="gridStyle">
            <i
              v-for="c in result.cells"
              :key="`${c.x}-${c.y}`"
              class="bead-cell"
              :style="{
                background: c.color,
                gridColumn: c.x + 1,
                gridRow: c.y + 1
              }"
              :title="`${c.color} · (${c.x}, ${c.y})`"
            ></i>
          </div>
        </div>
      </div>

      <div class="card" style="margin-top: 14px">
        <div class="card-title">🎨 色号图例</div>
        <div class="table-wrap">
          <table class="table">
            <thead>
              <tr>
                <th style="width: 60px">色块</th>
                <th>HEX</th>
                <th style="width: 90px">颗数</th>
                <th style="width: 110px">占比</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="row in legend" :key="row.hex">
                <td><span class="chip" :style="{ background: row.hex }"></span></td>
                <td class="mono">{{ row.hex }}</td>
                <td class="mono">{{ row.count }}</td>
                <td class="mono">{{ pct(row.ratio) }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </template>
  </Page>
</template>

<style scoped>
.field {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
}
.field > span:first-child {
  width: 68px;
  flex: none;
  color: var(--text-2);
  font-size: 0.9em;
}
.hint {
  font-size: 0.86em;
  line-height: 1.5;
  margin: 2px 0 0;
}
.preview-box {
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  padding: 8px;
  max-height: 320px;
  overflow: auto;
}
.preview-img {
  max-width: 100%;
  max-height: 300px;
  object-fit: contain;
}
.total {
  display: inline-flex;
  align-items: baseline;
  gap: 4px;
  font-size: 1.5em;
  color: var(--accent);
}
.total .muted {
  font-size: 0.55em;
}
.grid-scroll {
  overflow: auto;
  max-height: 60vh;
  background: var(--preview-bg);
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  padding: 8px;
}
.bead-grid {
  display: grid;
  width: max-content;
  user-select: none;
}
/* 格线是图纸本身的印刷色，属于数据色，允许写死 */
.bead-cell {
  width: 20px;
  height: 20px;
  border: 1px solid #c8c8c8;
}
.chip {
  display: inline-block;
  width: 22px;
  height: 18px;
  border-radius: 4px;
  border: 1px solid var(--border);
  vertical-align: middle;
}
.table-wrap {
  max-height: 320px;
  overflow: auto;
}
</style>
