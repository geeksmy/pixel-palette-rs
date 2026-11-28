<script setup>
/**
 * 像素动画学习 —— 术语卡片 + 三个可交互的 canvas 演示。
 *
 * 演示都用 requestAnimationFrame 驱动，可暂停/播放：
 *   · 弹跳：重力与帧率可调，落地瞬间压扁
 *   · 走路循环：4 帧腿部落点循环，速度可调
 *   · 挤压拉伸：刚性球 vs 挤压拉伸球 的对比
 * 纯前端页面，不调用后端命令。
 */
import { ref, reactive, computed, onMounted, onUnmounted, watch, nextTick } from 'vue'
import Page from '../components/Page.vue'

const tab = ref('concept')

/* ------------------------------------------------------------ 术语卡片 */
const TERMS = [
  {
    icon: '⏱',
    name: '帧率（FPS）',
    desc: '每秒播放多少张画面。像素画动画常用 8~12 FPS 做「手绘感」，24 FPS 已经很顺滑。帧率写进 GIF 的延迟字段，播放器不一定严格照做。',
    tip: '同一次动作，帧率越高越顺，但也要画更多帧。'
  },
  {
    icon: '🎞',
    name: '帧数',
    desc: '一个循环里包含多少张画面。走路循环通常 4~8 帧，待机呼吸 4~6 帧。帧数越多，动作越细腻，但工作量线性增长。',
    tip: '先把关键姿势画对，再决定补不补中间帧。'
  },
  {
    icon: '🔁',
    name: '循环（Loop）',
    desc: '首帧与末帧要能接上，否则播起来会「抖一下」。注意末帧不是首帧的复制 —— 循环接缝处首帧只播一次。',
    tip: '检查循环最简单的方法：把首帧复制到末尾再删掉，看接缝是否跳。'
  },
  {
    icon: '🧅',
    name: '洋葱皮（Onion Skin）',
    desc: '把前一帧/后一帧半透明叠在当前帧上，用来对齐动作幅度。像素画里常用不同颜色标记：前一帧偏红、后一帧偏蓝。',
    tip: '只开 1~2 帧就够，开太多会看不清当前帧。'
  },
  {
    icon: '🔑',
    name: '关键帧（Key）',
    desc: '决定动作转折的姿势帧，比如起跳的最低点、腾空的最高点、落地的接触帧。中间帧只是把两个关键帧连起来。',
    tip: '先定关键帧的时间点，再补中间，节奏才准。'
  },
  {
    icon: '💨',
    name: '预备与跟随',
    desc: '动作开始前的反向蓄力（预备），动作结束后的余势（跟随）。起跳前先下蹲，落地后身体还要再沉一点。',
    tip: '少了预备动作，动画会显得很「突然」。'
  },
  {
    icon: '📐',
    name: '挤压与拉伸',
    desc: '物体受力时体积不变但形状变化：落地压扁、高速时拉长。是让像素动画「有重量」的最有效手段。',
    tip: '压扁时横向变宽，同时纵向变矮，面积大致守恒。'
  },
  {
    icon: '⏳',
    name: '时间与间距',
    desc: '同样两个姿势，中间帧的疏密决定快慢。间距大＝快，间距小＝慢。匀速运动在动画里反而显得假，要加缓入缓出。',
    tip: '加速段帧距大，减速段帧距小。'
  }
]

/* -------------------------------------------------------------- 公共 */
let raf = 0
let lastT = 0
const noCanvas = ref(false) // 运行环境不支持 canvas 时给空态

function cssVar(name, fallback) {
  const v = getComputedStyle(document.documentElement).getPropertyValue(name).trim()
  return v || fallback
}
function palette() {
  return {
    bg: cssVar('--card-2', '#f5f5f5'),
    line: cssVar('--border-soft', '#e0e0e0'),
    text: cssVar('--text', '#333'),
    accent: cssVar('--accent', '#ff8c00'),
    ground: cssVar('--border', '#d0d0d0')
  }
}

/* ============================================================ 弹跳演示 */
const bounceCanvas = ref(null)
const bounce = reactive({
  playing: true,
  gravity: 1400, // px/s²
  fps: 24, // 物理步进帧率
  y: 0,
  vy: 0,
  r: 10,
  squash: 0, // 0..1，落地压扁强度
  acc: 0
})
const BW = 260
const BH = 170

function resetBounce() {
  bounce.y = 30
  bounce.vy = 0
  bounce.squash = 0
  bounce.acc = 0
  drawBounce()
}

function stepBounce(dtMs) {
  const fixed = 1 / Math.max(1, bounce.fps)
  bounce.acc += dtMs / 1000
  // 限制单帧最多补 4 步，避免切回窗口时球瞬移
  let guard = 0
  while (bounce.acc >= fixed && guard < 4) {
    bounce.acc -= fixed
    guard++
    const ground = BH - 14
    bounce.vy += bounce.gravity * fixed
    bounce.y += bounce.vy * fixed
    if (bounce.y + bounce.r >= ground) {
      bounce.y = ground - bounce.r
      if (Math.abs(bounce.vy) > 40) {
        bounce.squash = Math.min(1, Math.abs(bounce.vy) / 700)
        bounce.vy = -bounce.vy * 0.74
      } else {
        bounce.vy = 0
      }
    }
    if (bounce.y - bounce.r < 0) {
      bounce.y = bounce.r
      bounce.vy = Math.abs(bounce.vy) * 0.5
    }
  }
  bounce.squash = Math.max(0, bounce.squash - (dtMs / 1000) * 6)
  drawBounce()
}

function drawBounce() {
  const c = bounceCanvas.value
  if (!c) return
  const p = palette()
  c.width = BW
  c.height = BH
  const ctx = c.getContext('2d')
  if (!ctx) {
    noCanvas.value = true
    return
  }
  ctx.fillStyle = p.bg
  ctx.fillRect(0, 0, BW, BH)

  // 地面
  ctx.fillStyle = p.ground
  ctx.fillRect(0, BH - 8, BW, 8)
  // 刻度线（每 20px）
  ctx.strokeStyle = p.line
  ctx.lineWidth = 1
  ctx.globalAlpha = 0.5
  for (let y = 20; y < BH - 8; y += 20) {
    ctx.beginPath()
    ctx.moveTo(0, y)
    ctx.lineTo(8, y)
    ctx.stroke()
  }
  ctx.globalAlpha = 1

  // 球：落地时横宽纵矮
  const sq = bounce.squash
  const stretch = bounce.vy > 500 ? Math.min(0.35, bounce.vy / 3000) : 0
  const rx = bounce.r * (1 + sq * 0.55 - stretch * 0.35)
  const ry = bounce.r * (1 - sq * 0.45 + stretch * 0.5)
  const cx = BW / 2
  const cy = bounce.y

  ctx.fillStyle = p.accent
  ctx.beginPath()
  ctx.ellipse(cx, cy + (bounce.r - ry), rx, ry, 0, 0, Math.PI * 2)
  ctx.fill()

  // 运动轨迹虚线
  ctx.strokeStyle = p.line
  ctx.setLineDash([3, 4])
  ctx.beginPath()
  ctx.moveTo(cx + 34, 0)
  ctx.lineTo(cx + 34, BH - 8)
  ctx.stroke()
  ctx.setLineDash([])

  // 速度读数
  ctx.fillStyle = p.text
  ctx.font = '10px monospace'
  ctx.fillText('vy ' + Math.round(bounce.vy), 8, 14)
}

/* ========================================================== 走路循环 */
const walkCanvas = ref(null)
const walk = reactive({
  playing: true,
  speed: 8, // 帧/秒
  frame: 0,
  acc: 0
})
const WW = 200
const WH = 170

/** 4 帧腿部姿势：髋角、膝角（度，0 表示竖直向下） */
const WALK_POSES = [
  { thighL: 32, shinL: -8, thighR: -30, shinR: 22, armL: -26, armR: 26, bob: 0 },
  { thighL: 8, shinL: -4, thighR: -6, shinR: 6, armL: -8, armR: 8, bob: -3 },
  { thighL: -30, shinL: 22, thighR: 32, shinR: -8, armL: 26, armR: -26, bob: 0 },
  { thighL: -6, shinL: 6, thighR: 8, shinR: -4, armL: 8, armR: -8, bob: -3 }
]

function stepWalk(dtMs) {
  walk.acc += dtMs / 1000
  const step = 1 / Math.max(1, walk.speed)
  while (walk.acc >= step) {
    walk.acc -= step
    walk.frame = (walk.frame + 1) % WALK_POSES.length
  }
  drawWalk()
}

/** 从髋关节画一段肢体 */
function limb(ctx, x, y, angleDeg, len, width, color) {
  // 0° = 竖直向下，正值向左摆
  const a = ((angleDeg + 90) * Math.PI) / 180
  const nx = x + Math.cos(a) * len
  const ny = y + Math.sin(a) * len
  ctx.strokeStyle = color
  ctx.lineWidth = width
  ctx.lineCap = 'round'
  ctx.beginPath()
  ctx.moveTo(x, y)
  ctx.lineTo(nx, ny)
  ctx.stroke()
  return [nx, ny]
}

function drawWalk() {
  const c = walkCanvas.value
  if (!c) return
  const p = palette()
  c.width = WW
  c.height = WH
  const ctx = c.getContext('2d')
  if (!ctx) {
    noCanvas.value = true
    return
  }
  ctx.fillStyle = p.bg
  ctx.fillRect(0, 0, WW, WH)

  // 地面
  ctx.fillStyle = p.ground
  ctx.fillRect(0, WH - 10, WW, 10)

  const pose = WALK_POSES[walk.frame]
  const cx = WW / 2
  const hipY = WH - 10 - 34 + pose.bob
  const ink = p.text
  const accent = p.accent

  // 左腿
  const [kx1, ky1] = limb(ctx, cx - 3, hipY, pose.thighL, 20, 6, ink)
  limb(ctx, kx1, ky1, pose.thighL + pose.shinL, 20, 5, ink)
  // 右腿（略微浅一点表示在后面）
  ctx.globalAlpha = 0.55
  const [kx2, ky2] = limb(ctx, cx + 3, hipY, pose.thighR, 20, 6, ink)
  limb(ctx, kx2, ky2, pose.thighR + pose.shinR, 20, 5, ink)
  ctx.globalAlpha = 1

  // 躯干
  ctx.fillStyle = accent
  ctx.fillRect(cx - 8, hipY - 30, 16, 32)
  // 头
  ctx.beginPath()
  ctx.arc(cx, hipY - 40, 9, 0, Math.PI * 2)
  ctx.fill()

  // 手臂
  limb(ctx, cx - 7, hipY - 24, pose.armL, 18, 4, ink)
  ctx.globalAlpha = 0.55
  limb(ctx, cx + 7, hipY - 24, pose.armR, 18, 4, ink)
  ctx.globalAlpha = 1

  // 帧号
  ctx.fillStyle = p.text
  ctx.font = '10px monospace'
  ctx.fillText('frame ' + (walk.frame + 1) + '/4', 8, 14)
}

/* ========================================================== 挤压拉伸 */
const squashCanvas = ref(null)
const squash = reactive({
  playing: true,
  y: 26,
  vy: 0,
  r: 12,
  squash: 0
})
const SW = 300
const SH = 180

function resetSquash() {
  squash.y = 26
  squash.vy = 0
  squash.squash = 0
  drawSquash()
}

function stepSquash(dtMs) {
  const dt = Math.min(0.05, dtMs / 1000)
  const ground = SH - 12
  squash.vy += 1500 * dt
  squash.y += squash.vy * dt
  if (squash.y + squash.r >= ground) {
    squash.y = ground - squash.r
    if (Math.abs(squash.vy) > 40) {
      squash.squash = Math.min(1, Math.abs(squash.vy) / 750)
      squash.vy = -squash.vy * 0.76
    } else {
      squash.vy = 0
    }
  }
  squash.squash = Math.max(0, squash.squash - dt * 6)
  drawSquash()
}

function drawSquash() {
  const c = squashCanvas.value
  if (!c) return
  const p = palette()
  c.width = SW
  c.height = SH
  const ctx = c.getContext('2d')
  if (!ctx) {
    noCanvas.value = true
    return
  }
  ctx.fillStyle = p.bg
  ctx.fillRect(0, 0, SW, SH)
  ctx.fillStyle = p.ground
  ctx.fillRect(0, SH - 10, SW, 10)

  const stretch = squash.vy > 500 ? Math.min(0.32, squash.vy / 3200) : 0
  const sq = squash.squash

  // 左：刚性球（不变形）—— 参考对照
  const lx = SW * 0.28
  const ly = SH - 10 - squash.r + 0.5
  ctx.fillStyle = p.line
  ctx.beginPath()
  ctx.arc(lx, ly, squash.r, 0, Math.PI * 2)
  ctx.fill()
  ctx.fillStyle = p.text
  ctx.font = '10.5px sans-serif'
  ctx.textAlign = 'center'
  ctx.fillText('刚性：无重量感', lx, SH - 18)
  ctx.textAlign = 'left'

  // 右：挤压拉伸球
  const rx0 = SW * 0.72
  const cx = rx0
  const cy = squash.y
  const rx = squash.r * (1 + sq * 0.62 - stretch * 0.4)
  const ry = squash.r * (1 - sq * 0.5 + stretch * 0.55)
  ctx.fillStyle = p.accent
  ctx.beginPath()
  ctx.ellipse(cx, cy + (squash.r - ry), rx, ry, 0, 0, Math.PI * 2)
  ctx.fill()
  ctx.fillStyle = p.text
  ctx.textAlign = 'center'
  ctx.fillText('挤压拉伸：有重量', cx, SH - 18)
  ctx.textAlign = 'left'

  // 中间分隔虚线
  ctx.strokeStyle = p.line
  ctx.setLineDash([4, 5])
  ctx.beginPath()
  ctx.moveTo(SW / 2, 8)
  ctx.lineTo(SW / 2, SH - 14)
  ctx.stroke()
  ctx.setLineDash([])
}

/* ------------------------------------------------------------ 主循环 */
function tick(t) {
  const dt = lastT ? Math.min(64, t - lastT) : 16
  lastT = t
  if (tab.value === 'bounce' && bounce.playing) stepBounce(dt)
  if (tab.value === 'walk' && walk.playing) stepWalk(dt)
  if (tab.value === 'squash' && squash.playing) stepSquash(dt)
  raf = requestAnimationFrame(tick)
}

/** 切到某个演示时先画一帧静态画面，避免空白 */
function redrawActive() {
  nextTick(() => {
    lastT = 0
    if (tab.value === 'bounce') drawBounce()
    else if (tab.value === 'walk') drawWalk()
    else if (tab.value === 'squash') drawSquash()
  })
}

watch(tab, redrawActive)

onMounted(() => {
  resetBounce()
  resetSquash()
  drawWalk()
  raf = requestAnimationFrame(tick)
})
onUnmounted(() => cancelAnimationFrame(raf))

/* 帧率/重力调整后立即重绘，滑块反馈更跟手 */
watch(() => bounce.fps, drawBounce)

const bounceRate = computed(() => `${bounce.fps} FPS`)
</script>

<template>
  <Page title="像素动画学习" icon="🎬" sub="术语打底，再用三个可交互演示理解弹跳、走路循环与挤压拉伸">
    <div class="tabs">
      <button :class="{ active: tab === 'concept' }" @click="tab = 'concept'">基础概念</button>
      <button :class="{ active: tab === 'bounce' }" @click="tab = 'bounce'">弹跳</button>
      <button :class="{ active: tab === 'walk' }" @click="tab = 'walk'">走路循环</button>
      <button :class="{ active: tab === 'squash' }" @click="tab = 'squash'">挤压拉伸</button>
    </div>

    <!-- ------------------------------------------------------ 基础概念 -->
    <div v-if="tab === 'concept'">
      <div class="term-grid">
        <div v-for="t in TERMS" :key="t.name" class="card term">
          <div class="term-head">
            <span class="term-icon">{{ t.icon }}</span>
            <span class="term-name">{{ t.name }}</span>
          </div>
          <p class="term-desc">{{ t.desc }}</p>
          <p class="term-tip"><b>要点</b> {{ t.tip }}</p>
        </div>
      </div>
      <div class="card" style="margin-top: 14px">
        <div class="card-title">🧭 建议的学习顺序</div>
        <ol class="steps">
          <li>先做 2 帧的「挤压—拉伸」，理解形状变化比位移更有表现力。</li>
          <li>再做 4 帧弹跳，练习落地压扁与腾空拉长。</li>
          <li>然后做 4 帧走路，重点是循环接缝不能跳。</li>
          <li>最后加预备与跟随，让动作有情绪。</li>
        </ol>
      </div>
    </div>

    <!-- ---------------------------------------------------------- 弹跳 -->
    <div v-else-if="tab === 'bounce'" class="grid-2">
      <div class="card">
        <div class="card-title">🏀 弹跳</div>
        <div v-if="noCanvas" class="empty">
          <div class="big">🖼</div>
          <div>当前环境不支持 canvas</div>
          <div class="muted">演示无法播放，右侧要点仍可阅读</div>
        </div>
        <div v-else class="demo-wrap checker">
          <canvas ref="bounceCanvas" class="demo pixelated" :style="{ width: BW + 'px', height: BH + 'px' }"></canvas>
        </div>
        <p class="note">
          球下落到接触地面的瞬间压扁（横宽纵矮），离开地面时拉长 ——
          这就是「挤压拉伸」在弹跳里的用法；速度越快拉伸越明显。
        </p>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">🎛 参数</div>
          <div class="row" style="margin-bottom: 10px">
            <button class="btn btn-primary" @click="bounce.playing = !bounce.playing">
              {{ bounce.playing ? '⏸ 暂停' : '▶ 播放' }}
            </button>
            <button class="btn" @click="resetBounce">↺ 重置</button>
            <span class="spacer"></span>
            <span class="value-chip mono">{{ bounceRate }}</span>
          </div>
          <div class="row" style="margin-bottom: 8px">
            <span class="muted" style="width: 46px">重力</span>
            <input v-model.number="bounce.gravity" class="slider grow" type="range" min="300" max="3200" step="50" />
            <span class="value-chip mono">{{ bounce.gravity }}</span>
          </div>
          <div class="row">
            <span class="muted" style="width: 46px">帧率</span>
            <input v-model.number="bounce.fps" class="slider grow" type="range" min="4" max="60" step="2" />
            <span class="value-chip mono">{{ bounce.fps }}</span>
          </div>
          <p class="muted" style="margin: 10px 0 0; line-height: 1.6">
            把帧率降到 8 FPS，会看到明显的「一顿一顿」—— 这就是低帧率像素动画的手感。
          </p>
        </div>

        <div class="card">
          <div class="card-title">📌 要点</div>
          <ul class="steps">
            <li>落地帧是「接触帧」，必须是最扁的一帧。</li>
            <li>腾空最高点速度最慢，可以停 1 帧做滞空。</li>
            <li>每次弹跳衰减（这里 0.74），高度逐次降低才真实。</li>
          </ul>
        </div>
      </div>
    </div>

    <!-- ------------------------------------------------------ 走路循环 -->
    <div v-else-if="tab === 'walk'" class="grid-2">
      <div class="card">
        <div class="card-title">🚶 走路循环（4 帧）</div>
        <div v-if="noCanvas" class="empty">
          <div class="big">🖼</div>
          <div>当前环境不支持 canvas</div>
          <div class="muted">演示无法播放，右侧要点仍可阅读</div>
        </div>
        <div v-else class="demo-wrap checker">
          <canvas ref="walkCanvas" class="demo pixelated" :style="{ width: WW + 'px', height: WH + 'px' }"></canvas>
        </div>
        <p class="note">
          4 帧分别是「左腿前伸 → 过渡 → 右腿前伸 → 过渡」。注意过渡帧身体最低（bob），
          落地帧最高，这个上下起伏是走路有重量的关键。
        </p>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">🎛 播放</div>
          <div class="row" style="margin-bottom: 10px">
            <button class="btn btn-primary" @click="walk.playing = !walk.playing">
              {{ walk.playing ? '⏸ 暂停' : '▶ 播放' }}
            </button>
            <button class="btn" @click="walk.frame = 0">↺ 回到首帧</button>
          </div>
          <div class="row">
            <span class="muted" style="width: 46px">速度</span>
            <input v-model.number="walk.speed" class="slider grow" type="range" min="1" max="24" step="1" />
            <span class="value-chip mono">{{ walk.speed }} 帧/秒</span>
          </div>
        </div>

        <div class="card">
          <div class="card-title">📌 要点</div>
          <ul class="steps">
            <li>首帧与末帧的姿势必须能接上，否则循环会跳。</li>
            <li>同一时间只有一条腿承重，另一条腿要有「抬起」的感觉。</li>
            <li>手臂摆动方向与腿相反，幅度小一半。</li>
            <li>速度调快时若显得飘，说明帧距太均匀，需要加重落地帧。</li>
          </ul>
        </div>
      </div>
    </div>

    <!-- ------------------------------------------------------ 挤压拉伸 -->
    <div v-else class="grid-2">
      <div class="card">
        <div class="card-title">🫧 挤压 &amp; 拉伸 对比</div>
        <div v-if="noCanvas" class="empty">
          <div class="big">🖼</div>
          <div>当前环境不支持 canvas</div>
          <div class="muted">演示无法播放，右侧要点仍可阅读</div>
        </div>
        <div v-else class="demo-wrap checker">
          <canvas ref="squashCanvas" class="demo pixelated" :style="{ width: SW + 'px', height: SH + 'px' }"></canvas>
        </div>
        <p class="note">
          左边是刚性球：形状永远不变，落地像贴纸。右边落地时压扁、下落时拉长，
          同样的下落高度却「重」了很多 —— 观众读的是形状变化，不是物理精度。
        </p>
      </div>

      <div class="col">
        <div class="card">
          <div class="card-title">🎛 播放</div>
          <div class="row">
            <button class="btn btn-primary" @click="squash.playing = !squash.playing">
              {{ squash.playing ? '⏸ 暂停' : '▶ 播放' }}
            </button>
            <button class="btn" @click="resetSquash">↺ 重置</button>
          </div>
        </div>

        <div class="card">
          <div class="card-title">📌 要点</div>
          <ul class="steps">
            <li>压扁不是「变小」：横向变宽的同时纵向变矮，视觉体积守恒。</li>
            <li>拉伸只出现在高速段，静止时不要拉。</li>
            <li>像素画里压扁常常只差 1~2 像素，但效果已经足够。</li>
            <li>受力方向决定形变方向：向下落地就压扁，向上弹起就拉长。</li>
          </ul>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.term-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(268px, 1fr));
  gap: 12px;
}
.term {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.term-head {
  display: flex;
  align-items: center;
  gap: 8px;
}
.term-icon {
  font-size: 1.15em;
}
.term-name {
  font-weight: 600;
  color: var(--text);
}
.term-desc {
  margin: 0;
  font-size: 12.6px;
  line-height: 1.7;
  color: var(--text-2);
}
.term-tip {
  margin: 0;
  font-size: 12px;
  line-height: 1.6;
  color: var(--text-dim);
  border-top: 1px dashed var(--border-soft);
  padding-top: 6px;
}
.term-tip b {
  color: var(--accent);
  font-weight: 600;
  margin-right: 4px;
}
.demo-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 10px;
  border-radius: 8px;
  overflow: auto;
}
.demo {
  display: block;
  border-radius: 4px;
  border: 1px solid var(--border);
  image-rendering: pixelated;
  max-width: 100%;
}
.note {
  margin: 10px 0 0;
  font-size: 12.4px;
  line-height: 1.7;
  color: var(--text-dim);
}
.steps {
  margin: 0;
  padding-left: 20px;
  line-height: 1.85;
  color: var(--text-2);
  font-size: 12.8px;
}
</style>
