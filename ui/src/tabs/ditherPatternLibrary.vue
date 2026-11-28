<script setup>
/**
 * 抖动图案库 —— 一次预览多种抖动密度/颗粒的图案。
 *
 * 后端 dither_pattern 用 4×4 Bayer 有序矩阵，按「比例」决定颜色 1 的占比、
 * 按「尺寸」决定矩阵平铺的颗粒大小。这里预置一组常用参数做成卡片墙，
 * 选中某张后在右侧放大看 128px 细节，并说明它适合哪个明度区间。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast, switchTab } from '../lib/state'
import { pickSave, dataUrl, bareB64, copyText } from '../lib/util'

const c1 = ref('#FF8C00')
const c2 = ref('#222222')
const busy = ref(false)
const selected = ref('')

/** 预设：比例 = 颜色 1 占比（0..1），尺寸 = 矩阵平铺单位（px） */
const PRESETS = [
  { id: 'p05', name: '极稀疏', ratio: 0.05, size: 32, note: '零星亮点，做高光碎屑' },
  { id: 'p15', name: '稀疏点阵', ratio: 0.15, size: 32, note: '浅色区过渡，最轻的一档' },
  { id: 'p25', name: '四分之一', ratio: 0.25, size: 32, note: '明度 25% 附近的过渡' },
  { id: 'p50', name: '均衡网点', ratio: 0.5, size: 32, note: '中间调的经典 50% 网点' },
  { id: 'p75', name: '四分之三', ratio: 0.75, size: 32, note: '暗部过渡，往深色收' },
  { id: 'p90', name: '密实', ratio: 0.9, size: 32, note: '只留几个暗点，接近纯色 1' },
  { id: 'c16', name: '粗颗粒', ratio: 0.5, size: 16, note: '颗粒明显，适合低分辨率精灵' },
  { id: 'f64', name: '细颗粒', ratio: 0.5, size: 64, note: '远看几乎是一个中间色，适合大图' },
  { id: 'd30', name: '斜向线感', ratio: 0.3, size: 8, note: '小单位让 Bayer 呈斜向纹理' }
]

const images = ref({}) // id -> ImagePayload

async function genAll() {
  busy.value = true
  try {
    const pairs = await Promise.all(
      PRESETS.map(async (p) => {
        const img = await api.effects.ditherPattern(c1.value, c2.value, p.size, p.ratio)
        return [p.id, img]
      })
    )
    images.value = Object.fromEntries(pairs)
    if (!selected.value || !images.value[selected.value]) selected.value = PRESETS[0].id
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

const current = computed(() => PRESETS.find((p) => p.id === selected.value) || null)
const currentImg = computed(() => images.value[selected.value] || null)

/** 用比例估一个「适用明度区间」的说明 */
function bandOf(ratio) {
  if (ratio <= 0.15) return '明度 85%–100%（高光 / 亮面）'
  if (ratio <= 0.3) return '明度 65%–85%（受光面）'
  if (ratio <= 0.55) return '明度 40%–65%（中间调）'
  if (ratio <= 0.8) return '明度 20%–40%（背光面）'
  return '明度 0%–20%（暗部 / 投影）'
}

async function copyB64(id) {
  const img = images.value[id]
  if (!img) return
  if (await copyText(img.png)) toast('已复制 base64（' + Math.round(img.png.length / 1024) + ' KB）', 2600)
  else toast('复制失败')
}

async function savePng(id) {
  const img = images.value[id]
  if (!img) return
  try {
    const p = PRESETS.find((x) => x.id === id)
    const path = await pickSave(`dither-${p?.name || id}.png`, 'png', 'PNG 图片')
    if (!path) return
    await api.app.savePngB64(bareB64(img.png), path)
    toast('已保存到 ' + path, 2600)
  } catch (e) {
    toast(String(e), 3000)
  }
}

/** 选中图案后送到抖动预览页继续调 */
function openInPreview() {
  sessionStorage.setItem('pp.dither.c1', c1.value)
  sessionStorage.setItem('pp.dither.c2', c2.value)
  switchTab(5)
}

onMounted(genAll)
</script>

<template>
  <Page title="抖动图案库" sub="用有序抖动在两色之间造出有限的中间调，先挑一张再细看">
    <div class="card">
      <div class="row-wrap">
        <ColorField v-model="c1" label="主色" />
        <ColorField v-model="c2" label="背景色" />
        <button class="btn btn-primary" :disabled="busy" @click="genAll">
          {{ busy ? '生成中…' : '重新生成全部' }}
        </button>
        <span class="muted">所有卡片共用这两个颜色；后端是 4×4 Bayer 矩阵，比例控制主色占比。</span>
      </div>
    </div>

    <div class="lib">
      <div class="col">
        <div class="cards">
          <div
            v-for="p in PRESETS"
            :key="p.id"
            class="dp-card"
            :class="{ active: p.id === selected }"
            @click="selected = p.id"
          >
            <div class="dp-stage checker">
              <img
                v-if="images[p.id]"
                :src="dataUrl(images[p.id].png)"
                class="pixelated dp-img"
                :alt="p.name"
              />
              <span v-else class="muted">…</span>
            </div>
            <div class="dp-body">
              <div class="dp-name">{{ p.name }}</div>
              <div class="dp-param mono">
                {{ Math.round(p.ratio * 100) }}% · {{ p.size }}px
              </div>
              <div class="dp-actions">
                <button class="btn btn-sm" @click.stop="copyB64(p.id)">复制 base64</button>
                <button class="btn btn-sm" @click.stop="savePng(p.id)">保存 PNG</button>
              </div>
            </div>
          </div>
        </div>
        <div v-if="!Object.keys(images).length" class="empty">
          <span class="big">🔬</span>
          <span>{{ busy ? '正在生成图案…' : '还没有图案，点「重新生成全部」。' }}</span>
        </div>
      </div>

      <!-- 右侧：放大细节 -->
      <aside class="card detail">
        <div class="card-title">🔍 图案细节</div>
        <template v-if="current">
          <div class="zoom checker">
            <img
              v-if="currentImg"
              :src="dataUrl(currentImg.png)"
              class="pixelated zoom-img"
              alt="放大图案"
            />
          </div>
          <div class="kv"><span>名称</span><span>{{ current.name }}</span></div>
          <div class="kv"><span>主色占比</span><span class="mono">{{ Math.round(current.ratio * 100) }}%</span></div>
          <div class="kv"><span>颗粒单位</span><span class="mono">{{ current.size }} px</span></div>
          <div class="kv"><span>色数</span><span class="mono">{{ currentImg?.colors ?? '—' }}</span></div>
          <div class="kv"><span>适用明度</span><span class="mono">{{ bandOf(current.ratio) }}</span></div>

          <p class="muted tip">{{ current.note }}</p>
          <p class="muted tip">
            抖动（dithering）是像素画在色数有限时模拟中间色的办法：把两种颜色按固定矩阵交错排列，
            眼睛在远处会把它们混成一个中间调。比例越高，画面里主色越多、整体越亮。
          </p>

          <div class="row-wrap" style="margin-top: 8px">
            <button class="btn btn-sm" @click="openInPreview">去抖动预览调参数</button>
          </div>
        </template>
        <div v-else class="empty">
          <span class="big">👈</span>
          <span>点左边任意一张卡片看放大细节。</span>
        </div>
      </aside>
    </div>
  </Page>
</template>

<style scoped>
.lib {
  display: grid;
  grid-template-columns: 1fr 268px;
  gap: 14px;
  align-items: start;
  margin-top: 14px;
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 12px;
}
.dp-card {
  background: var(--card);
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  overflow: hidden;
  cursor: pointer;
  transition: border-color 0.12s, transform 0.12s;
}
.dp-card:hover {
  border-color: var(--accent);
  transform: translateY(-2px);
}
.dp-card.active {
  border-color: var(--accent);
  box-shadow: 0 0 0 1px var(--accent);
}
.dp-stage {
  height: 108px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-bottom: 1px solid var(--border-soft);
  overflow: hidden;
}
.dp-img {
  width: 108px;
  height: 108px;
  object-fit: contain;
}
.dp-body {
  padding: 8px 9px 9px;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.dp-name {
  font-weight: 600;
  font-size: 12.5px;
  color: var(--text);
}
.dp-param {
  font-size: 10.5px;
  color: var(--text-dim);
}
.dp-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 4px;
}
.detail {
  position: sticky;
  top: 0;
}
.zoom {
  height: 148px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  overflow: hidden;
  margin-bottom: 10px;
}
.zoom-img {
  width: 128px;
  height: 128px;
  object-fit: contain;
}
.tip {
  margin: 8px 0 0;
  line-height: 1.6;
}
</style>
