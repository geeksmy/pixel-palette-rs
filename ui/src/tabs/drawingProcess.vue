<script setup>
/**
 * 作画流程 —— 把一张像素画拆成 5 个阶段来教学。
 *
 * 每个阶段：目标一句话 + 步骤 + 常见坑 + 一张 canvas 示意（简单几何图形），
 * 底部是「流程检查清单」，勾完全部给鼓励文案。纯前端，不调后端。
 */
import { ref, computed, onMounted, nextTick } from 'vue'
import Page from '../components/Page.vue'

const STAGES = [
  {
    id: 'setup',
    title: '定尺寸与构图',
    goal: '在落第一个像素之前，先决定画布多大、主体放在哪。',
    steps: [
      '按最终用途定画布尺寸：头像 32×32、角色 64×64、场景 128×128 起。',
      '用三分法或留白把主体压在视觉中心附近，别贴边。',
      '先想好留白空间，像素画小，留白比塞满更好看。',
      '确定光源方向，写下来，后面所有阶段都遵守它。'
    ],
    pitfalls: [
      '尺寸定得太大，单个像素的信息量跟不上，画面发空。',
      '主体正好卡在画布边缘，动一下就出界。'
    ]
  },
  {
    id: 'silhouette',
    title: '剪影与大形',
    goal: '只用纯色块把形状说清楚，让人一眼认出是什么。',
    steps: [
      '用单一深色把主体整个涂满，先不管内部细节。',
      '反复调整外轮廓，直到缩小到 25% 仍能认出形状。',
      '检查各部件比例（头身比、四肢粗细）。',
      '把最主要的动势用轮廓的倾斜表达出来。'
    ],
    pitfalls: [
      '过早画内部细节，剪影反而糊成一团。',
      '轮廓太碎（全是 1 像素凸起），看起来毛毛躁躁。'
    ]
  },
  {
    id: 'value',
    title: '明暗分阶',
    goal: '用 2~3 个明度阶把体积和光源关系建立起来。',
    steps: [
      '按光源方向把主体分成受光面、背光面两区。',
      '在转折处加入中间调，让明暗过渡有台阶。',
      '把最暗的一阶压在最深的凹陷与投影处。',
      '眯眼检查：即使去掉颜色，体积是否依然成立。'
    ],
    pitfalls: [
      '明度阶数太多（5 阶以上），小尺寸下互相吃掉。',
      '暗部不用同色相压暗，随手加黑导致发灰发脏。'
    ]
  },
  {
    id: 'color',
    title: '上色',
    goal: '在已经成立的明暗结构上铺颜色，而不是重新画一遍。',
    steps: [
      '给每个明度阶分配一个色相，保持同一色系。',
      '让亮部往暖偏、暗部往冷偏，颜色立刻有空气感。',
      '控制整张图的颜色数量，通常 8~16 色足够。',
      '用邻近色做小面积点缀，避免全图同一饱和度。'
    ],
    pitfalls: [
      '每个部件换一个完全不同的色相，画面散架。',
      '所有颜色饱和度拉满，像素画会刺眼。'
    ]
  },
  {
    id: 'polish',
    title: '细节与清理',
    goal: '补少量高价值细节，然后删掉一切不承重的像素。',
    steps: [
      '只在视觉焦点（脸、手、武器）加 1~2 处高光或细节。',
      '清理孤立的杂色像素（noise pixel）。',
      '检查轮廓是否需要选择性描边：受光侧可以断开。',
      '镜像翻转画布自查，歪掉的地方立刻会跳出来。'
    ],
    pitfalls: [
      '细节铺满全图，主次不分。',
      '忘记清理抖动残留，画面有脏点。'
    ]
  }
]

const active = ref(STAGES[0].id)
const stage = computed(() => STAGES.find((s) => s.id === active.value))
const canvas = ref(null)

const SIZE = 128
const SCALE = 2

/** 画布上按阶段画不同的示意画面 */
const noCanvas = ref(false) // 环境不支持 canvas 时给空态

function draw() {
  const c = canvas.value
  if (!c) return
  const S = SIZE
  c.width = S
  c.height = S
  const ctx = c.getContext('2d')
  if (!ctx) {
    noCanvas.value = true
    return
  }
  ctx.clearRect(0, 0, S, S)

  // 统一用一张「杯子 + 台面」的构图演示各阶段
  const bg = getComputedStyle(document.documentElement)
  const cardBg = bg.getPropertyValue('--card-2').trim() || '#f5f5f5'
  const borderCol = bg.getPropertyValue('--border-soft').trim() || '#e0e0e0'
  ctx.fillStyle = cardBg
  ctx.fillRect(0, 0, S, S)

  const id = active.value

  // 构图辅助线（只在阶段①显示）
  if (id === 'setup') {
    ctx.strokeStyle = borderCol
    ctx.lineWidth = 1
    ctx.setLineDash([3, 3])
    for (let i = 1; i < 3; i++) {
      ctx.beginPath()
      ctx.moveTo((S / 3) * i, 0)
      ctx.lineTo((S / 3) * i, S)
      ctx.stroke()
      ctx.beginPath()
      ctx.moveTo(0, (S / 3) * i)
      ctx.lineTo(S, (S / 3) * i)
      ctx.stroke()
    }
    ctx.setLineDash([])
  }

  // 主体轮廓：一个杯子 + 一个球
  const cup = () => {
    ctx.beginPath()
    ctx.moveTo(34, 46)
    ctx.lineTo(38, 96)
    ctx.lineTo(80, 96)
    ctx.lineTo(84, 46)
    ctx.closePath()
  }
  const handle = () => {
    ctx.beginPath()
    ctx.arc(88, 68, 13, -Math.PI / 2, Math.PI / 2)
    ctx.lineWidth = 6
    ctx.stroke()
  }
  const ball = () => {
    ctx.beginPath()
    ctx.arc(100, 100, 14, 0, Math.PI * 2)
  }

  if (id === 'setup') {
    // 阶段①：只有淡淡的位置占位框
    ctx.strokeStyle = borderCol
    ctx.lineWidth = 2
    ctx.strokeRect(30, 42, 60, 58)
    ctx.strokeRect(84, 84, 34, 34)
  } else if (id === 'silhouette') {
    // 阶段②：纯色剪影
    ctx.fillStyle = '#2b2b2b'
    cup()
    ctx.fill()
    ctx.strokeStyle = '#2b2b2b'
    handle()
    ball()
    ctx.fill()
  } else {
    // 阶段③④⑤：先画剪影轮廓，再叠明暗 / 颜色
    const litColor = id === 'value' ? '#8f8f8f' : '#e0a060'
    const midColor = id === 'value' ? '#5f5f5f' : '#c07a3c'
    const darkColor = id === 'value' ? '#2f2f2f' : '#7a4520'

    // 主体底色（中间调）
    ctx.fillStyle = midColor
    cup()
    ctx.fill()
    ctx.strokeStyle = midColor
    handle()
    ball()
    ctx.fill()

    // 受光面（左侧亮）
    ctx.save()
    cup()
    ctx.clip()
    ctx.fillStyle = litColor
    ctx.fillRect(34, 46, 22, 52)
    ctx.restore()
    ctx.save()
    ball()
    ctx.clip()
    ctx.fillStyle = litColor
    ctx.beginPath()
    ctx.arc(95, 95, 11, 0, Math.PI * 2)
    ctx.fill()
    ctx.restore()

    // 背光面（右侧暗）
    ctx.save()
    cup()
    ctx.clip()
    ctx.fillStyle = darkColor
    ctx.fillRect(70, 46, 16, 52)
    ctx.restore()
    ctx.save()
    ball()
    ctx.clip()
    ctx.fillStyle = darkColor
    ctx.beginPath()
    ctx.arc(108, 106, 14, 0, Math.PI * 2)
    ctx.fill()
    ctx.restore()

    // 阶段⑤：补高光与投影像素
    if (id === 'polish') {
      ctx.fillStyle = '#ffffff'
      ctx.fillRect(40, 56, 3, 3)
      ctx.fillRect(44, 62, 2, 2)
      ctx.fillRect(92, 94, 2, 2)
      // 投影
      ctx.fillStyle = 'rgba(0,0,0,0.18)'
      ctx.beginPath()
      ctx.ellipse(62, 104, 34, 6, 0, 0, Math.PI * 2)
      ctx.fill()
      // 选择性描边：受光侧断开
      ctx.strokeStyle = '#3a2a1a'
      ctx.lineWidth = 1
      ctx.beginPath()
      ctx.moveTo(84, 46)
      ctx.lineTo(80, 96)
      ctx.lineTo(38, 96)
      ctx.stroke()
    }
  }

  // 光源箭头（阶段③之后显示）
  if (id === 'value' || id === 'color' || id === 'polish') {
    ctx.strokeStyle = '#ff8c00'
    ctx.fillStyle = '#ff8c00'
    ctx.lineWidth = 2
    ctx.beginPath()
    ctx.moveTo(14, 14)
    ctx.lineTo(28, 28)
    ctx.stroke()
    ctx.beginPath()
    ctx.moveTo(30, 30)
    ctx.lineTo(23, 26)
    ctx.lineTo(27, 22)
    ctx.closePath()
    ctx.fill()
  }
}

function select(id) {
  active.value = id
  nextTick(draw)
}

/** 顺序切换阶段，到头就停 */
function selectPrev() {
  const i = STAGES.findIndex((s) => s.id === active.value)
  if (i > 0) select(STAGES[i - 1].id)
}
function selectNext() {
  const i = STAGES.findIndex((s) => s.id === active.value)
  if (i < STAGES.length - 1) select(STAGES[i + 1].id)
}

/* ------------------------------------------------------------ 检查清单 */
const CHECKS = [
  '画布尺寸符合最终用途，主体没有贴边',
  '缩小到 25% 仍能认出剪影',
  '眯眼看去，明暗体积依然成立',
  '整张图的色相数量控制在 16 色以内',
  '亮部偏暖、暗部偏冷',
  '孤立杂色像素已清理',
  '镜像翻转自查过一遍'
]

const checked = ref(CHECKS.map(() => false))
const doneCount = computed(() => checked.value.filter(Boolean).length)
const allDone = computed(() => doneCount.value === CHECKS.length)

function toggle(i) {
  checked.value[i] = !checked.value[i]
}
function reset() {
  checked.value = CHECKS.map(() => false)
}

onMounted(draw)
</script>

<template>
  <Page title="作画流程" icon="🎨" sub="把一张像素画拆成 5 个阶段，按顺序推进，每一步都有明确的验收点">
    <div class="tabs">
      <button
        v-for="(s, i) in STAGES"
        :key="s.id"
        :class="{ active: s.id === active }"
        @click="select(s.id)"
      >
        {{ '①②③④⑤'[i] }} {{ s.title }}
      </button>
    </div>

    <div class="grid-2">
      <div class="col">
        <div class="card">
          <div class="card-title">🎯 本阶段目标</div>
          <p class="goal">{{ stage.goal }}</p>
        </div>

        <div class="card">
          <div class="card-title">🖌 步骤</div>
          <ol class="steps">
            <li v-for="(s, i) in stage.steps" :key="i">{{ s }}</li>
          </ol>
        </div>

        <div class="card">
          <div class="card-title">⚠️ 常见坑</div>
          <ul class="pitfalls">
            <li v-for="(p, i) in stage.pitfalls" :key="i">{{ p }}</li>
          </ul>
        </div>
      </div>

      <div class="card">
        <div class="card-title">🖼 阶段示意</div>
        <div v-if="noCanvas" class="empty">
          <div class="big">🖼</div>
          <div>当前环境不支持 canvas</div>
          <div class="muted">阶段示意图无法绘制，可按左侧步骤与坑位自查</div>
        </div>
        <div v-else class="stage-wrap checker">
          <canvas
            ref="canvas"
            class="stage-canvas pixelated"
            :style="{ width: SIZE * SCALE + 'px', height: SIZE * SCALE + 'px' }"
          ></canvas>
        </div>
        <div class="stage-legend">
          <span class="badge badge-accent">{{ stage.title }}</span>
          <span class="muted">同一构图在各阶段应呈现的画面状态</span>
        </div>
        <div class="row" style="margin-top: 10px">
          <button class="btn btn-sm" :disabled="active === STAGES[0].id" @click="selectPrev">← 上一阶段</button>
          <button class="btn btn-sm btn-primary" :disabled="active === STAGES[4].id" @click="selectNext">下一阶段 →</button>
        </div>
      </div>
    </div>

    <!-- 检查清单 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">
        ✅ 流程检查清单
        <span class="value-chip mono">{{ doneCount }}/{{ CHECKS.length }}</span>
        <span class="spacer"></span>
        <button class="btn btn-sm btn-ghost" @click="reset">清空</button>
      </div>
      <div class="check-list">
        <label v-for="(c, i) in CHECKS" :key="i" class="check" :class="{ done: checked[i] }">
          <input type="checkbox" :checked="checked[i]" @change="toggle(i)" />
          <span>{{ c }}</span>
        </label>
      </div>
      <div class="progress" style="margin-top: 12px">
        <i :style="{ width: (doneCount / CHECKS.length) * 100 + '%' }"></i>
      </div>
      <div v-if="allDone" class="praise">
        🎉 全部通过！这张画的结构、明暗、颜色和细节都立住了，可以存进作品集了。
      </div>
      <div v-else class="muted" style="margin-top: 8px">
        还有 {{ CHECKS.length - doneCount }} 项没勾，逐条对照再收尾。
      </div>
    </div>
  </Page>
</template>

<style scoped>
.goal {
  margin: 0;
  line-height: 1.75;
  color: var(--text);
  font-size: 13.2px;
  padding: 10px 12px;
  border-left: 3px solid var(--accent);
  background: var(--bg-alt);
  border-radius: 0 var(--radius-card) var(--radius-card) 0;
}
.steps,
.pitfalls {
  margin: 0;
  padding-left: 20px;
  line-height: 1.85;
  color: var(--text-2);
  font-size: 12.8px;
}
.pitfalls {
  list-style: '✕ ';
  padding-left: 18px;
}
.pitfalls li {
  padding-left: 4px;
}
.stage-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 12px;
  border-radius: 8px;
}
.stage-canvas {
  display: block;
  border-radius: 4px;
  border: 1px solid var(--border);
  image-rendering: pixelated;
}
.stage-legend {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
}
.check-list {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px 18px;
}
@media (max-width: 900px) {
  .check-list {
    grid-template-columns: 1fr;
  }
}
.check.done span {
  color: var(--text-dim);
  text-decoration: line-through;
}
.praise {
  margin-top: 12px;
  padding: 10px 14px;
  border-radius: var(--radius-card);
  background: var(--accent-soft);
  border: 1px solid var(--accent);
  color: var(--accent-ink);
  font-weight: 500;
  line-height: 1.6;
}
html[data-theme='dark'] .praise {
  background: var(--hover-bg);
  color: var(--accent);
}
</style>
