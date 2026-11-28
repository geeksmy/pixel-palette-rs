<script setup>
/**
 * 形状生成 —— 对齐 Qt 版 PixelShapeTab。
 * 生成基础几何形（像素风，无抗锯齿），直接当图标底或练习素材用。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dataUrl, bareB64, pickSave, copyText } from '../lib/util'

const KINDS = [
  { id: 'circle', name: '圆形' },
  { id: 'square', name: '方形' },
  { id: 'triangle', name: '三角' },
  { id: 'diamond', name: '菱形' },
  { id: 'line', name: '线条' },
  { id: 'ring', name: '圆环' }
]
const SIZES = [8, 16, 32, 48, 64]

const kind = ref('circle')
const size = ref(32)
const color = ref('#FF8C00')
const filled = ref(true)

const result = ref(null)
const busy = ref(false)

const src = computed(() => (result.value ? dataUrl(result.value.png) : ''))
/** 预览放大倍数：小图放大到约 256px，最多 8 倍 */
const zoom = computed(() => {
  const s = result.value?.width || size.value
  return Math.max(1, Math.min(8, Math.floor(256 / s) || 1))
})

async function generate() {
  busy.value = true
  try {
    result.value = await api.ops.generateShape(kind.value, size.value, color.value, filled.value)
  } catch (e) {
    toast('生成失败：' + e, 3500)
  } finally {
    busy.value = false
  }
}

function useSize(n) {
  size.value = n
  generate()
}

async function save() {
  if (!result.value) return
  const p = await pickSave(`shape-${kind.value}-${size.value}.png`)
  if (!p) return
  try {
    await api.image.exportImage(bareB64(result.value.png), p)
    toast('已保存到 ' + p, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3500)
  }
}

async function copyB64() {
  if (!result.value) return
  const ok = await copyText(bareB64(result.value.png))
  toast(ok ? '已复制 base64（' + result.value.png.length + ' 字符）' : '复制失败')
}

onMounted(generate)
</script>

<template>
  <Page title="形状生成" sub="生成干净的像素几何形，做图标底、练习素材都合适">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">⬤ 形状</div>
        <div class="segmented kind-seg">
          <button
            v-for="k in KINDS"
            :key="k.id"
            :class="{ active: kind === k.id }"
            @click="kind = k.id; generate()"
          >
            {{ k.name }}
          </button>
        </div>

        <div class="row" style="margin-top: 16px">
          <span class="muted" style="width: 42px">尺寸</span>
          <input v-model.number="size" class="slider grow" type="range" min="8" max="64" step="1" />
          <span class="value-chip mono">{{ size }}px</span>
        </div>

        <div class="row" style="margin-top: 12px">
          <span class="muted" style="width: 42px">快捷</span>
          <div class="row-wrap">
            <button
              v-for="n in SIZES"
              :key="n"
              class="btn btn-sm"
              :class="{ 'btn-primary': size === n }"
              @click="useSize(n)"
            >
              {{ n }}
            </button>
          </div>
        </div>

        <div class="row" style="margin-top: 16px">
          <label class="check">
            <input v-model="filled" type="checkbox" @change="generate" />
            实心填充
          </label>
          <span class="spacer"></span>
          <ColorField v-model="color" label="颜色" />
        </div>

        <button class="btn btn-primary btn-block" style="margin-top: 16px" :disabled="busy" @click="generate">
          {{ busy ? '生成中…' : '生成' }}
        </button>
      </div>

      <div class="card">
        <div class="card-title">
          预览
          <span v-if="result" class="badge" style="margin-left: auto">{{ zoom }}× 放大</span>
        </div>
        <div v-if="!result" class="empty">
          <span class="big">⬤</span>
          <span>选择形状与尺寸后点「生成」</span>
        </div>
        <template v-else>
          <div class="checker shape-box">
            <img :src="src" class="pixelated" :style="{ width: result.width * zoom + 'px' }" alt="" />
          </div>
          <div class="kv" style="margin-top: 10px">
            <span>尺寸</span>
            <span class="mono">{{ result.width }} × {{ result.height }} px</span>
          </div>
          <div class="kv">
            <span>像素数</span>
            <span class="mono">{{ result.width * result.height }}</span>
          </div>
          <div class="kv">
            <span>颜色数</span>
            <span class="mono">{{ result.colors }}</span>
          </div>
          <div class="kv">
            <span>透明背景</span>
            <span>{{ result.hasAlpha ? '是' : '否' }}</span>
          </div>
          <div class="row" style="margin-top: 12px">
            <button class="btn" @click="save">保存 PNG</button>
            <button class="btn" @click="copyB64">复制 base64</button>
          </div>
        </template>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.kind-seg {
  display: flex;
  flex-wrap: wrap;
}
.kind-seg button {
  flex: 1 0 auto;
}
.shape-box {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 240px;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  padding: 10px;
  overflow: auto;
}
.shape-box img {
  display: block;
  max-width: none;
}
</style>
