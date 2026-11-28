<script setup>
/**
 * 📖 教程浏览 —— 像素动画教程合集（纯静态内容，可搜索、按难度筛选）。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'

const TUTORIALS = [
  {
    id: 'walk4',
    title: '从零做一个 4 帧走路循环',
    level: '入门',
    minutes: 15,
    tags: ['循环', '角色'],
    sections: [
      {
        heading: '为什么是 4 帧',
        body: '像素画里的角色很小，走路循环不需要真实地还原每一步，4 帧（接触、下沉、接触、下沉）就足以读出"在走"这个动作。帧数越多越平滑，但工作量也翻倍。',
        bullets: ['4 帧适合 16~24px 的角色', '6 帧或 8 帧适合 32px 以上', '帧延迟一般 100~150ms']
      },
      {
        heading: '先定关键姿态',
        body: '第 1 帧是左脚在前、右手在前的接触姿态；第 3 帧是右脚在前的镜像。第 2、4 帧是下沉姿态，身体最低、双腿交叠。先只画这 4 个剪影，不要急着加细节。',
        bullets: ['接触帧：腿分开且伸直', '下沉帧：身体下降 1px、腿弯曲']
      },
      {
        heading: '加位移与摆动',
        body: '上半身要有 1px 的上下浮动，手臂与对侧腿同向摆动。注意头发或围巾这类附件滞后一帧，读起来就有重量感。',
        bullets: ['身体上下浮动 1px，不要超过 2px', '手臂摆动幅度与腿相反', '不要移动整体位置，位移交给游戏逻辑']
      },
      {
        heading: '检查循环接缝',
        body: '把第 4 帧和第 1 帧连起来看，姿态必须能接上。如果第 1 帧是左脚在前，那第 4 帧结束时身体应该回到准备迈左脚的状态。',
        bullets: ['用洋葱皮同时看首末帧', '导出 GIF 循环播放检查']
      }
    ]
  },
  {
    id: 'bounce',
    title: '弹跳球的挤压与拉伸',
    level: '入门',
    minutes: 10,
    tags: ['物理', '原理'],
    sections: [
      {
        heading: '三个关键帧',
        body: '一个 3 帧的弹跳只需要：最高点的圆球、下落中被拉长成椭圆的球、落地时压扁的球。这一组"拉伸—压扁"就足以表达弹性和重量。',
        bullets: ['拉伸方向永远沿运动方向', '压扁时面积不变，只是变宽变矮']
      },
      {
        heading: '速度是灵魂',
        body: '最高点附近帧间隔长（慢），接近地面帧间隔短（快）。像素动画里可以用帧延迟表达：上升 120ms、下落 80ms、落地 60ms。',
        bullets: ['不要匀速，匀速像气球', '落地那一帧停留 1 帧再弹起']
      },
      {
        heading: '别做过头',
        body: '像素画空间小，拉伸 1.5 倍、压扁到 0.6 倍已经是极限，再夸张就看不出是球了。',
        bullets: ['拉伸 1.2~1.5 倍', '压扁 0.5~0.7 倍']
      }
    ]
  },
  {
    id: 'fire',
    title: '火焰动画的 3 帧循环',
    level: '中级',
    minutes: 20,
    tags: ['特效', '循环'],
    sections: [
      {
        heading: '分层思维',
        body: '火焰不是一整块在动，而是"内焰、中焰、外焰"三层以不同速度向上消散。先画三层的静态形状，再让每层的缺口位置逐帧上移。',
        bullets: ['内焰最亮最稳定', '外焰最暗、缺口最多', '缺口每帧上移 1~2px']
      },
      {
        heading: '色板只有 3~4 色',
        body: '经典火焰色板：深红、橙、黄、近白。像素画里不需要渐变，靠形状与色阶切换就能读出温度。',
        bullets: ['从下到上：黄→橙→红→暗红', '不要把最亮的黄放在顶部']
      },
      {
        heading: '3 帧足够',
        body: '火焰是高频循环，3 帧配 60~80ms 的延迟就有跳动的感觉。帧数多了反而显得规律。',
        bullets: ['3 帧 / 70ms 是常用组合', '每帧随机微调 1px 更自然']
      }
    ]
  },
  {
    id: 'water',
    title: '水面波纹循环',
    level: '中级',
    minutes: 18,
    tags: ['特效', '循环'],
    sections: [
      {
        heading: '横向条纹的错位',
        body: '水面的核心是几条水平高光条，让它们逐帧左右错开 1px，就能产生流动感。不要真的去画波浪曲线。',
        bullets: ['高光条 1~2px 高', '每帧左移或右移 1px', '相邻条方向相反更像涟漪']
      },
      {
        heading: '颜色只用两档',
        body: '基础水色 + 一档更亮的反光色即可。若要有深度感，底部加一条更暗的色带。',
        bullets: ['基础色 + 高光色 + 可选暗部色', '高光不要用纯白，略带蓝']
      },
      {
        heading: '循环长度',
        body: '错位总位移要能整除，否则循环会跳。4 帧每帧移 1px，条纹宽 4px 就刚好闭合。',
        bullets: ['总位移 = 条纹宽度', '帧数 × 每帧位移 = 条纹宽度']
      }
    ]
  },
  {
    id: 'attack',
    title: '攻击动作的预判与收招',
    level: '中级',
    minutes: 25,
    tags: ['动作', '角色'],
    sections: [
      {
        heading: '三段时间',
        body: '任何有力量感的攻击都分三拍：预判（向后蓄力）、打击（极快的一帧）、收招（回位）。预判帧要停留久一点，打击帧只停 1 帧，对比就出来了。',
        bullets: ['预判 2~3 帧', '打击 1 帧（最关键）', '收招 2 帧']
      },
      {
        heading: '夸张打击帧',
        body: '打击帧要把武器和身体拉到极限，加上 2~3 条速度线或拖影。这一帧是整段动画里最"贵"的一帧，值得单独精修。',
        bullets: ['武器拉伸或拖影', '身体前倾到失去平衡']
      },
      {
        heading: '收招留余韵',
        body: '收招不要直接回到站立，先略微过冲再回位，动作才不生硬。',
        bullets: ['回位时过冲 1px', '最后 1 帧可稍长（150ms）']
      }
    ]
  },
  {
    id: 'onion',
    title: '用洋葱皮对位',
    level: '入门',
    minutes: 8,
    tags: ['工具', '流程'],
    sections: [
      {
        heading: '洋葱皮是什么',
        body: '编辑动画时把上一帧以半透明叠在当前帧上，方便对齐位置。Aseprite 里叫 Onion Skin，在时间轴右侧的洋葱图标开启。',
        bullets: ['可以只显示前一帧或前后各一帧', '透明度建议 30%~50%']
      },
      {
        heading: '对位技巧',
        body: '对位时盯住"不动的参照物"——比如角色的脚底、地面线、武器握点。只要这些点重合，中间帧就不会抖。',
        bullets: ['先对齐脚底再画身体', '用十字参考线标记锚点']
      }
    ]
  },
  {
    id: 'gifexport',
    title: '导出 GIF 的参数怎么选',
    level: '入门',
    minutes: 6,
    tags: ['导出'],
    sections: [
      {
        heading: '三个参数',
        body: '尺寸、帧延迟、循环次数。像素画小尺寸 GIF 反而更好——放大交给观看端，能保住锐利边缘。',
        bullets: ['尺寸用原始像素 ×2 或 ×4', '帧延迟 60~150ms', '游戏循环用无限循环']
      },
      {
        heading: '避免色阶断裂',
        body: 'GIF 每帧最多 256 色。像素画通常远低于这个数，所以基本无损；但如果做了渐变或半透明，就会被量化出硬边。',
        bullets: ['避免大面积渐变', '半透明改用抖动']
      }
    ]
  },
  {
    id: 'sheet',
    title: '精灵图集 sprite sheet 的组织',
    level: '高级',
    minutes: 20,
    tags: ['工程', '导出'],
    sections: [
      {
        heading: '网格要规整',
        body: '所有帧尺寸相同、间距为 0，按行优先排列。这样引擎里用 index 就能算出坐标，不用额外的元数据文件。',
        bullets: ['帧尺寸统一', '按行优先排列', '留 0 间距最省空间']
      },
      {
        heading: '分组与命名',
        body: '一个角色一个图集，动作分段（idle、walk、attack）之间可以留空行方便人工查看。如果引擎需要元数据，再导出 JSON。',
        bullets: ['一个角色一个图集', '动作之间可留空行', '需要时导出 JSON 元数据']
      },
      {
        heading: '留白与裁剪',
        body: '每帧都按最大包围盒裁剪，避免各帧尺寸不一导致播放时抖动。这一点在像素动画里尤其重要——1px 的尺寸差会被玩家看到。',
        bullets: ['统一包围盒', '不要逐帧自动裁剪']
      }
    ]
  }
]

const keyword = ref('')
const level = ref('全部')
const activeId = ref(TUTORIALS[0].id)

const levels = ['全部', '入门', '中级', '高级']

const filtered = computed(() => {
  const k = keyword.value.trim().toLowerCase()
  return TUTORIALS.filter((t) => {
    if (level.value !== '全部' && t.level !== level.value) return false
    if (!k) return true
    return (
      t.title.toLowerCase().includes(k) ||
      t.tags.some((g) => g.toLowerCase().includes(k)) ||
      t.sections.some((s) => s.heading.toLowerCase().includes(k) || s.body.toLowerCase().includes(k))
    )
  })
})

const active = computed(() => TUTORIALS.find((t) => t.id === activeId.value) || filtered.value[0] || null)
</script>

<template>
  <Page title="教程浏览" sub="像素动画的实操教程，按难度和主题筛选">
    <div class="layout">
      <aside class="card side">
        <input v-model="keyword" class="input" placeholder="搜索教程…" />
        <div class="segmented" style="margin: 10px 0">
          <button
            v-for="l in levels"
            :key="l"
            :class="{ active: level === l }"
            @click="level = l"
          >
            {{ l }}
          </button>
        </div>
        <div class="list">
          <button
            v-for="t in filtered"
            :key="t.id"
            class="item"
            :class="{ active: active && active.id === t.id }"
            @click="activeId = t.id"
          >
            <span class="it-title">{{ t.title }}</span>
            <span class="it-meta">{{ t.level }} · {{ t.minutes }} 分钟</span>
          </button>
          <div v-if="filtered.length === 0" class="empty">没有匹配的教程</div>
        </div>
      </aside>

      <section v-if="active" class="card body">
        <h2 class="t-title">{{ active.title }}</h2>
        <div class="row-wrap t-meta">
          <span class="badge badge-accent">{{ active.level }}</span>
          <span class="muted">{{ active.minutes }} 分钟</span>
          <span v-for="g in active.tags" :key="g" class="badge">{{ g }}</span>
        </div>
        <div v-for="(s, i) in active.sections" :key="i" class="sec">
          <h3 class="s-title">{{ i + 1 }}. {{ s.heading }}</h3>
          <p class="s-body">{{ s.body }}</p>
          <ul class="s-list">
            <li v-for="(b, j) in s.bullets" :key="j">{{ b }}</li>
          </ul>
        </div>
      </section>
      <section v-else class="card body">
        <div class="empty">左侧选择一篇教程</div>
      </section>
    </div>
  </Page>
</template>

<style scoped>
.layout {
  display: grid;
  grid-template-columns: 260px 1fr;
  gap: 14px;
  align-items: start;
}
.side {
  position: sticky;
  top: 8px;
}
.list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  max-height: 60vh;
  overflow: auto;
}
.item {
  text-align: left;
  border: 1px solid transparent;
  background: transparent;
  border-radius: 6px;
  padding: 7px 9px;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.item:hover {
  background: var(--hover-bg);
}
.item.active {
  border-color: var(--accent);
  background: var(--accent-soft);
}
.it-title {
  font-size: 0.95em;
  color: var(--text);
}
.it-meta {
  font-size: 0.78em;
  color: var(--text-dim);
}
.t-title {
  margin: 0 0 8px;
  font-size: 1.15em;
  color: var(--text);
}
.t-meta {
  gap: 8px;
  align-items: center;
  margin-bottom: 14px;
}
.sec {
  margin-bottom: 16px;
}
.s-title {
  margin: 0 0 6px;
  font-size: 1em;
  color: var(--text);
}
.s-body {
  margin: 0 0 8px;
  color: var(--text-2);
  line-height: 1.75;
}
.s-list {
  margin: 0;
  padding-left: 20px;
  color: var(--text-2);
  line-height: 1.8;
}
@media (max-width: 900px) {
  .layout {
    grid-template-columns: 1fr;
  }
  .side {
    position: static;
  }
}
</style>
