<script setup>
/**
 * 学习中心 —— 左「参考图库」/ 中「大图对照」/ 右「练习画布」三栏。
 * 画布尺寸 = 参考图 width×height（1:1 像素），CSS 放大 + pixelated 显示；
 * 提交时 canvas.toDataURL() 与参考图（fetch → base64）一起交给 compareDraw 评分。
 */
import { ref, computed, onMounted, watch, nextTick } from 'vue'
import Page from '../components/Page.vue'
import ColorField from '../components/ui/ColorField.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { bareB64, dataUrl, pct, stars as starText, uid, nowIso, pickSave } from '../lib/util'

/* ---------------------------------------------------------------- 数据 */
const refs = ref([])
const skills = ref([])
const loading = ref(true)
const current = ref(null)
const difficulty = ref(0) // 0 = 全部
const skillFilter = ref('')

/* ---------------------------------------------------------------- 画布 */
const canvas = ref(null)
const W = ref(32)
const H = ref(32)
const color = ref('#FF8C00')
const brush = ref(1)
const tool = ref('draw') // draw | pick
const showGhost = ref(true)
const busy = ref(false)
const drawing = ref(false)
const dirty = ref(false)
const history = ref([]) // ImageData 栈，最多 30 步
const MAX_HISTORY = 30

let ctx = null
/** 参考图的离屏副本，取色时读像素 */
let refCanvas = null
/** 当前参考图的显示地址：内置图直接用 url，用户图是文件绝对路径，要转成 data URL */
const viewSrc = ref('')

/* ---------------------------------------------------------------- 评分 */
const result = ref(null)

/* ---------------------------------------------------------------- 列表筛选 */
const skillName = (id) => skills.value.find((s) => s.id === id)?.name || id

const filtered = computed(() =>
  refs.value.filter(
    (r) => (!difficulty.value || Number(r.difficulty) === Number(difficulty.value)) &&
      (!skillFilter.value || r.skill === skillFilter.value)
  )
)

/** 技能下拉：优先用后端技能表的名称，缺失时退回落 id */
const skillOptions = computed(() => {
  const ids = [...new Set(refs.value.map((r) => r.skill).filter(Boolean))]
  return ids.map((id) => ({ id, name: skillName(id) })).sort((a, b) => a.id.localeCompare(b.id))
})

/* ---------------------------------------------------------------- 辅助 */
/** 内置参考图是 web 资源路径，走 fetch → blob → FileReader 拿裸 base64 */
function fetchB64(url) {
  return fetch(url)
    .then((r) => {
      if (!r.ok) throw new Error('HTTP ' + r.status)
      return r.blob()
    })
    .then(
      (blob) =>
        new Promise((resolve, reject) => {
          const fr = new FileReader()
          fr.onload = () => resolve(bareB64(String(fr.result)))
          fr.onerror = () => reject(new Error('读取参考图失败'))
          fr.readAsDataURL(blob)
        })
    )
}

/**
 * 参考图 → 裸 base64 PNG。
 * 内置图是 web 相对路径（assets/...），用 fetch 就够；
 * 用户图是文件系统绝对路径，fetch 多半失败，退回后端 loadImage。
 */
async function toB64(item) {
  const url = item.url || ''
  if (url.startsWith('data:')) return bareB64(url)
  try {
    return await fetchB64(url)
  } catch (e) {
    // 用户参考图是文件系统绝对路径，fetch 拿不到，退回后端读文件
    const im = await api.image.loadImage(url)
    return bareB64(im.png)
  }
}

/** 用户参考图（文件绝对路径）的缩略图缓存：id → data URL */
const thumbCache = ref({})

/** 缩略图地址：内置图直接给 url，用户图优先用缓存 */
function thumbOf(r) {
  return thumbCache.value[r.id] || r.url
}

/** 缩略图加载失败：用户图退回后端读一次，仍失败就显示占位 */
async function onThumbError(e, r) {
  if (r && r.source === 'user' && !thumbCache.value[r.id]) {
    try {
      const im = await api.image.loadImage(r.url)
      thumbCache.value = { ...thumbCache.value, [r.id]: dataUrl(im.png) }
      return
    } catch {
      /* 落到占位 */
    }
  }
  e.target.dataset.bad = '1'
  e.target.src =
    'data:image/svg+xml;utf8,' +
    encodeURIComponent(
      `<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48"><rect width="48" height="48" fill="none" stroke="#999" stroke-dasharray="4 3"/><text x="24" y="28" font-size="9" fill="#999" text-anchor="middle">无图</text></svg>`
    )
}

/* ---------------------------------------------------------------- 画布初始化 */
function initCanvas(w, h, keep) {
  W.value = Math.max(1, Math.round(w || 32))
  H.value = Math.max(1, Math.round(h || 32))
  const c = canvas.value
  if (!c) return
  c.width = W.value
  c.height = H.value
  ctx = c.getContext('2d')
  ctx.imageSmoothingEnabled = false
  if (!keep) {
    ctx.clearRect(0, 0, W.value, H.value)
    history.value = []
    dirty.value = false
  }
  nextTick(() => {
    if (ctx && keep && history.value.length) ctx.putImageData(history.value[history.value.length - 1], 0, 0)
  })
}

function pushHistory() {
  if (!ctx) return
  history.value.push(ctx.getImageData(0, 0, W.value, H.value))
  if (history.value.length > MAX_HISTORY) history.value.shift()
}

function undo() {
  if (!history.value.length) {
    toast('没有可撤销的操作')
    return
  }
  const prev = history.value.pop()
  ctx.putImageData(prev, 0, 0)
  dirty.value = true
}

function clearCanvas() {
  if (!ctx) return
  pushHistory()
  ctx.clearRect(0, 0, W.value, H.value)
  dirty.value = true
  result.value = null
}

/* ---------------------------------------------------------------- 绘制 */
/** 事件 → 画布网格坐标 */
function cellOf(e) {
  const rect = canvas.value.getBoundingClientRect()
  const x = Math.floor(((e.clientX - rect.left) / rect.width) * W.value)
  const y = Math.floor(((e.clientY - rect.top) / rect.height) * H.value)
  return { x: Math.max(0, Math.min(W.value - 1, x)), y: Math.max(0, Math.min(H.value - 1, y)) }
}

function strokeAt(e) {
  if (!ctx) return
  const { x, y } = cellOf(e)
  ctx.fillStyle = color.value
  const b = Number(brush.value) || 1
  const half = Math.floor(b / 2)
  ctx.fillRect(x - half, y - half, b, b)
  dirty.value = true
}

/** 从参考图取色：把点击点映射回参考图坐标读像素 */
function pickFromRef(e) {
  if (!refCanvas) return
  const rect = e.currentTarget.getBoundingClientRect()
  const x = Math.floor(((e.clientX - rect.left) / rect.width) * refCanvas.width)
  const y = Math.floor(((e.clientY - rect.top) / rect.height) * refCanvas.height)
  const d = refCanvas.getContext('2d').getImageData(
    Math.max(0, Math.min(refCanvas.width - 1, x)),
    Math.max(0, Math.min(refCanvas.height - 1, y)),
    1,
    1
  ).data
  if (!d[3]) {
    toast('这一格是透明像素')
    return
  }
  const hex = '#' + [d[0], d[1], d[2]].map((n) => n.toString(16).padStart(2, '0')).join('').toUpperCase()
  color.value = hex
  toast('已吸取 ' + hex)
  tool.value = 'draw'
}

function onDown(e) {
  if (!current.value) return
  if (tool.value === 'pick') return
  drawing.value = true
  pushHistory()
  strokeAt(e)
  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseup', onUp)
}
function onMove(e) {
  if (drawing.value) strokeAt(e)
}
function onUp() {
  drawing.value = false
  window.removeEventListener('mousemove', onMove)
  window.removeEventListener('mouseup', onUp)
}

/* ---------------------------------------------------------------- 载入参考图 */
/** 用一张已可显示的图重建离屏参考图（取色用） */
function buildRefCanvas(src) {
  refCanvas = null
  const img = new Image()
  img.crossOrigin = 'anonymous'
  img.onload = () => {
    const c = document.createElement('canvas')
    c.width = img.naturalWidth || 1
    c.height = img.naturalHeight || 1
    c.getContext('2d').drawImage(img, 0, 0)
    refCanvas = c
  }
  img.onerror = () => toast('参考图加载失败：' + src, 3000)
  img.src = src
}

async function selectRef(r) {
  current.value = r
  result.value = null
  refCanvas = null
  viewSrc.value = ''
  try {
    if (r.source === 'user') {
      // 用户图是文件系统绝对路径，webview 里 <img> 取不到，先让后端读成 base64
      const im = await api.image.loadImage(r.url)
      viewSrc.value = dataUrl(im.png)
      buildRefCanvas(viewSrc.value)
    } else {
      viewSrc.value = r.url
      buildRefCanvas(r.url)
    }
  } catch (e) {
    toast('参考图读取失败：' + e, 3000)
    return
  }
  try {
    api.learn.refsUse(r.id).catch(() => {})
  } catch {
    /* 记录使用次数失败不影响主流程 */
  }
}

/** 「用它练习」：按参考图尺寸重置画布 */
async function useRef() {
  if (!current.value) return
  initCanvas(current.value.width, current.value.height, false)
  toast('画布已设为 ' + current.value.width + '×' + current.value.height)
}

/* ---------------------------------------------------------------- 评分 */
function countColors() {
  if (!ctx) return 0
  const d = ctx.getImageData(0, 0, W.value, H.value).data
  const set = new Set()
  for (let i = 0; i < d.length; i += 4) {
    if (d[i + 3] === 0) continue
    set.add((d[i] << 16) | (d[i + 1] << 8) | d[i + 2])
  }
  return set.size
}

async function submit() {
  if (!current.value) {
    toast('先选一张参考图')
    return
  }
  if (!dirty.value) {
    toast('画布还是空的，先画点东西')
    return
  }
  busy.value = true
  try {
    const userPng = bareB64(canvas.value.toDataURL('image/png'))
    const refPng = await toB64(current.value)
    result.value = await api.ops.compareDraw(userPng, refPng, 30, 10)
    // 顺手把成绩写回技能进度，失败不阻塞
    if (current.value.skill) {
      api.store.skillUpdate(current.value.skill, result.value.accuracy).catch(() => {})
    }
    toast('评分完成：' + pct(result.value.accuracy, 0))
  } catch (e) {
    toast('评分失败：' + e, 3000)
  } finally {
    busy.value = false
  }
}

/* ---------------------------------------------------------------- 保存作品 */
async function saveArtwork() {
  if (!current.value || !result.value) {
    toast('先评分再保存')
    return
  }
  try {
    const png = bareB64(canvas.value.toDataURL('image/png'))
    let imagePath = ''
    const p = await pickSave(`${current.value.name || '练习'}.png`, 'png', 'PNG 图片')
    if (p) imagePath = await api.app.savePngB64(png, p)
    await api.store.artworkAdd({
      id: uid(),
      time: nowIso(),
      image_path: imagePath,
      thumbnail_path: imagePath,
      title: current.value.name || '练习作品',
      note: '',
      width: W.value,
      height: H.value,
      color_count: countColors(),
      source: 'correction',
      reference_id: current.value.id || '',
      skill_id: current.value.skill || '',
      accuracy: result.value.accuracy,
      stage_index: 0
    })
    toast('已保存到作品集' + (imagePath ? '' : '（未存文件）'))
  } catch (e) {
    toast('保存失败：' + e, 3000)
  }
}

/* ---------------------------------------------------------------- 生命周期 */
onMounted(async () => {
  try {
    const [list, sk] = await Promise.all([api.learn.refsAll(), api.store.skills().catch(() => [])])
    refs.value = list || []
    // skills() 返回的是 serde(flatten) 后的平铺对象，id/name 直接在顶层
    skills.value = sk || []
    // 跨页联动：每日练习把本轮参考图 id 存进 pp.practice.ref，优先选中它
    let target = refs.value[0]
    try {
      const want = sessionStorage.getItem('pp.practice.ref')
      if (want) {
        sessionStorage.removeItem('pp.practice.ref')
        const hit = refs.value.find((r) => r.id === want)
        if (hit) target = hit
      }
    } catch {
      /* 忽略：退回第一张 */
    }
    if (target) {
      await selectRef(target)
      await nextTick()
      initCanvas(target.width, target.height, false)
    }
  } catch (e) {
    toast('读取参考图库失败：' + e, 3000)
  } finally {
    loading.value = false
  }
})

// 笔刷范围夹到 1~4（防止外部改值时越界）
watch(brush, (v) => {
  const n = Math.max(1, Math.min(4, Math.round(Number(v) || 1)))
  if (n !== v) brush.value = n
})

const diffText = (d) => ({ 1: '简单', 2: '普通', 3: '困难' }[Number(d)] || '难度 ' + d)
</script>

<template>
  <Page title="学习中心" sub="挑一张参考图，在右侧照着画，提交后看准确度与差异">
    <div class="lc">
      <!-- ------------------------------------------------ 左：参考图库 -->
      <aside class="card col-pick">
        <div class="card-title">📚 参考图库</div>
        <div class="col" style="gap: 6px">
          <select v-model="skillFilter" class="input input-sm">
            <option value="">全部技能</option>
            <option v-for="s in skillOptions" :key="s.id" :value="s.id">{{ s.name }}</option>
          </select>
          <div class="segmented">
            <button :class="{ active: difficulty === 0 }" @click="difficulty = 0">全部</button>
            <button :class="{ active: difficulty === 1 }" @click="difficulty = 1">1</button>
            <button :class="{ active: difficulty === 2 }" @click="difficulty = 2">2</button>
            <button :class="{ active: difficulty === 3 }" @click="difficulty = 3">3</button>
          </div>
        </div>

        <div v-if="loading" class="muted" style="margin-top: 10px">读取中…</div>
        <div v-else-if="!filtered.length" class="empty" style="margin-top: 10px">
          <span class="big">🖼</span>
          <span>这个筛选下没有参考图</span>
        </div>

        <div v-else class="ref-list">
          <div
            v-for="r in filtered"
            :key="r.id"
            class="ref-item"
            :class="{ active: current && current.id === r.id }"
            @click="selectRef(r)"
          >
            <img class="ref-thumb checker pixelated" :src="thumbOf(r)" :alt="r.name" @error="onThumbError($event, r)" />
            <div class="ref-meta">
              <div class="ref-name">{{ r.name }}</div>
              <div class="muted tiny">{{ r.width }}×{{ r.height }} · {{ diffText(r.difficulty) }}</div>
              <div class="muted tiny">{{ skillName(r.skill) }}</div>
            </div>
          </div>
        </div>
      </aside>

      <!-- ------------------------------------------------ 中：大图 -->
      <section class="card col-view">
        <div class="card-title">
          参考图
          <span v-if="current" class="badge badge-accent" style="margin-left: auto">{{ current.name }}</span>
        </div>

        <div v-if="!current" class="empty">
          <span class="big">👈</span>
          <span>先在左边选一张参考图</span>
        </div>

        <template v-else>
          <div class="ref-big checker">
            <img
              class="pixelated"
              :src="viewSrc"
              :alt="current.name"
              :title="tool === 'pick' ? '点一下取色' : ''"
              @click="tool === 'pick' && pickFromRef($event)"
            />
          </div>
          <div class="kv" style="margin-top: 8px">
            <span>尺寸</span><span class="mono">{{ current.width }} × {{ current.height }}</span>
          </div>
          <div class="kv"><span>来源</span><span class="mono">{{ current.source === 'built_in' ? '内置' : '用户' }}</span></div>
          <div class="kv"><span>难度</span><span class="mono">{{ diffText(current.difficulty) }}</span></div>
          <div class="row" style="margin-top: 10px">
            <button class="btn btn-primary" @click="useRef">用它练习</button>
            <button class="btn" :class="{ 'btn-primary': tool === 'pick' }" @click="tool = tool === 'pick' ? 'draw' : 'pick'">
              {{ tool === 'pick' ? '取色中…' : '🎯 取色' }}
            </button>
          </div>
        </template>
      </section>

      <!-- ------------------------------------------------ 右：练习画布 -->
      <section class="card col-draw">
        <div class="card-title">✏️ 练习画布</div>

        <div class="row" style="gap: 6px; flex-wrap: wrap">
          <ColorField v-model="color" />
          <span class="muted tiny">笔刷</span>
          <input v-model.number="brush" class="slider" style="width: 80px" type="range" min="1" max="4" step="1" />
          <span class="value-chip mono">{{ brush }}</span>
        </div>

        <div class="row" style="gap: 6px; margin-top: 8px; flex-wrap: wrap">
          <button class="btn btn-sm" @click="undo">↶ 撤销</button>
          <button class="btn btn-sm" @click="clearCanvas">清空</button>
          <label class="check tiny">
            <input v-model="showGhost" type="checkbox" />显示底稿
          </label>
        </div>

        <div class="canvas-wrap checker">
          <img v-if="current && showGhost && viewSrc" class="ghost pixelated" :src="viewSrc" alt="底稿" />
          <canvas
            ref="canvas"
            class="pix pixelated"
            :style="{ aspectRatio: W + ' / ' + H }"
            @mousedown.prevent="onDown"
          ></canvas>
        </div>
        <div class="muted tiny" style="margin-top: 4px">
          {{ W }} × {{ H }} · 按住拖动画点{{ tool === 'pick' ? ' · 当前为取色模式，点中间大图取色' : '' }}
        </div>

        <div class="row" style="margin-top: 10px; gap: 8px">
          <button class="btn btn-primary" :disabled="busy" @click="submit">
            {{ busy ? '评分中…' : '提交评分' }}
          </button>
          <button class="btn" :disabled="!result" @click="saveArtwork">保存到作品集</button>
        </div>

        <!-- 评分结果 -->
        <div v-if="result" class="result">
          <div class="row" style="gap: 10px; align-items: baseline">
            <span class="acc">{{ pct(result.accuracy, 0) }}</span>
            <span class="stars">{{ starText(result.stars) }}</span>
          </div>
          <div class="progress" style="margin-top: 6px">
            <i :style="{ width: (result.accuracy * 100).toFixed(1) + '%' }"></i>
          </div>
          <div class="row-wrap" style="gap: 10px; margin-top: 8px">
            <span class="badge">相同 {{ result.same }}</span>
            <span class="badge">多画 {{ result.extra }}</span>
            <span class="badge">漏画 {{ result.missing }}</span>
            <span class="badge">色偏 {{ result.color_off }}</span>
          </div>
          <ul v-if="result.suggestions?.length" class="suggest">
            <li v-for="(s, i) in result.suggestions" :key="i">{{ s }}</li>
          </ul>
          <div v-if="result.diff_image" class="diff">
            <div class="muted tiny" style="margin-bottom: 4px">差异图（红=多画 / 蓝=漏画）</div>
            <img class="pixelated checker" :src="dataUrl(result.diff_image)" alt="差异图" />
          </div>
        </div>
        <div v-else class="muted tiny" style="margin-top: 10px">画完点「提交评分」，这里会显示准确度、星级和改进建议。</div>
      </section>
    </div>
  </Page>
</template>

<style scoped>
.lc {
  display: grid;
  grid-template-columns: 240px minmax(240px, 1fr) minmax(300px, 1.15fr);
  gap: 12px;
  align-items: start;
}
@media (max-width: 1100px) {
  .lc {
    grid-template-columns: 1fr;
  }
}
.tiny {
  font-size: 0.85em;
}

/* 左列 */
.ref-list {
  margin-top: 10px;
  max-height: 62vh;
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding-right: 2px;
}
.ref-item {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 5px 6px;
  border: 1px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}
.ref-item:hover {
  background: var(--hover-bg);
}
.ref-item.active {
  border-color: var(--accent);
  background: var(--accent-soft);
}
.ref-thumb {
  width: 40px;
  height: 40px;
  object-fit: contain;
  border-radius: 4px;
  border: 1px solid var(--border-soft);
  flex: none;
}
.ref-meta {
  min-width: 0;
}
.ref-name {
  font-size: 0.95em;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* 中列 */
.ref-big {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 10px;
  border-radius: 8px;
  border: 1px solid var(--border-soft);
  min-height: 220px;
}
.ref-big img {
  max-width: 100%;
  max-height: 46vh;
  cursor: copy;
}

/* 右列 */
.canvas-wrap {
  position: relative;
  margin-top: 10px;
  border: 1px solid var(--border);
  border-radius: 6px;
  overflow: hidden;
  line-height: 0;
}
.canvas-wrap .ghost {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: contain;
  opacity: 0.22;
  pointer-events: none;
}
.pix {
  position: relative;
  display: block;
  width: 100%;
  height: auto;
  cursor: crosshair;
  touch-action: none;
}

.result {
  margin-top: 12px;
  padding-top: 10px;
  border-top: 1px dashed var(--border-soft);
}
.acc {
  font-size: 1.6em;
  font-weight: 700;
  color: var(--accent);
}
.stars {
  color: var(--accent);
  letter-spacing: 2px;
}
.suggest {
  margin: 8px 0 0;
  padding-left: 18px;
  color: var(--text-2);
  font-size: 0.92em;
  line-height: 1.6;
}
.diff img {
  max-width: 100%;
  max-height: 180px;
  border-radius: 6px;
  border: 1px solid var(--border-soft);
}
</style>
