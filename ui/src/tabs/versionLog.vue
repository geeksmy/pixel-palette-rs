<script setup>
/**
 * 版本记录 —— 纯前端时间线。
 * 最新版本在最上面，左侧一条竖线串起所有节点。
 */
import { computed } from 'vue'
import Page from '../components/Page.vue'

/** 当前版本 */
const CURRENT = 'v1.8.0'
const CURRENT_DATE = '2026-11-02'

/** 版本历史（倒序，最新在最前） */
const LOGS = [
  {
    version: 'v1.8.0',
    date: '2026-11-02',
    title: '学习主线贯通',
    items: [
      '新增「学习中心」：参考图库 + 画布临摹 + 自动评分一条龙',
      '新增「学习路线」技能树，29 个技能按 5 个阶段解锁',
      '新增「颜色基础」「透视与形体」两个交互式教学页',
      '作品集支持记录来源、参考图与技能 ID，可与评分关联',
      '优化 TabHost 冷标签回收，切换页面不再重复加载资源'
    ]
  },
  {
    version: 'v1.7.0',
    date: '2026-09-18',
    title: '调色板与配色工具',
    items: [
      '新增「配色灵感」内置 60+ 套经典调色板',
      '新增「调色板健康度」：重复色、脏色、明度跨度一次体检',
      '「色彩关系」支持 8 种配色规则并给出两两关系解读',
      '调色板导出新增 Aseprite .gpl / Hex / RGB 三种格式',
      '修复深色主题下色块边框几乎不可见的问题'
    ]
  },
  {
    version: 'v1.6.0',
    date: '2026-07-30',
    title: '动画工作台',
    items: [
      '新增「动画工作台」：多帧管理、洋葱皮、循环预览',
      '新增 GIF 导入导出，支持逐帧延迟与循环次数',
      '新增「像素动画学习」教程页，讲清帧率与循环衔接',
      '帧列表支持拖拽排序与复制帧',
      '优化大量帧时的缩略图渲染性能'
    ]
  },
  {
    version: 'v1.5.0',
    date: '2026-06-12',
    title: '造型与透视',
    items: [
      '新增「透视网格」：一点/两点/三点透视辅助线',
      '新增「透视与形体」教学页，含等距投影 2:1 网格',
      '新增「人体比例」参考图与骨架叠图',
      '「像素缩放」支持最近邻整数倍放大与对比预览',
      '修复缩放后导出的图片元数据丢失问题'
    ]
  },
  {
    version: 'v1.4.0',
    date: '2026-04-25',
    title: '光影与材质',
    items: [
      '新增「明暗分阶」：把图片按明度拆成 2~6 阶',
      '新增「环境光模拟」：一键预览不同色温下的画面',
      '新增「配色陷阱」检测：脏色、灰蒙蒙、明度撞车',
      '新增材质模板库：金属、木头、布料、石头',
      '优化直方图计算速度，大图不再卡顿'
    ]
  },
  {
    version: 'v1.3.0',
    date: '2026-03-08',
    title: '像素处理增强',
    items: [
      '新增「抖动图案库」，内置 Bayer / 误差扩散多种图案',
      '新增「批量换色」，支持一次替换多组颜色',
      '量化算法提速约 40%，16 色调色板生成更准',
      '新增「擦除修复」：按掩膜删除背景并补边',
      '修复透明像素在对比图里被当成黑色的 bug'
    ]
  },
  {
    version: 'v1.2.0',
    date: '2026-01-20',
    title: '成长体系',
    items: [
      '新增「学习曲线」「每周复盘」「番茄钟」',
      '练习记录支持按技能、时长、评分统计',
      '新增「每日练习」：按当前技能随机抽参考图',
      '新增「作品集」与「打卡海报」导出',
      '修复跨天练习记录日期错位一天的问题'
    ]
  },
  {
    version: 'v1.1.0',
    date: '2025-12-05',
    title: '界面与主题',
    items: [
      '全面重写界面：侧边栏分组导航 + 可折叠 + 搜索',
      '支持浅色 / 深色 / 跟随系统三种主题',
      '支持小 / 中 / 大三档字号',
      '新增「像素完美」检查与网格分析',
      '修复窗口拖拽时标题栏闪烁的问题'
    ]
  },
  {
    version: 'v1.0.0',
    date: '2025-10-15',
    title: '首个正式版',
    items: [
      '调色板浏览与导出（.gpl / 文本）',
      '图片量化、提取颜色、应用调色板',
      '调色轮、色彩关系、明度读取等基础工具',
      '图片对比与对称性检查',
      '本地数据目录、设置持久化与日志'
    ]
  }
]

const totalItems = computed(() => LOGS.reduce((n, v) => n + v.items.length, 0))
</script>

<template>
  <Page title="版本记录" sub="每个版本做了什么，一目了然">
    <!-- 当前版本大标题 -->
    <div class="card hero">
      <div class="row" style="align-items: flex-end; gap: 12px">
        <div class="col" style="gap: 2px">
          <span class="muted tiny">当前版本</span>
          <span class="ver-big">{{ CURRENT }}</span>
        </div>
        <div class="col" style="gap: 2px">
          <span class="muted tiny">发布日期</span>
          <span class="mono" style="font-size: 1.05em">{{ CURRENT_DATE }}</span>
        </div>
        <span class="spacer"></span>
        <div class="col" style="gap: 2px; align-items: flex-end">
          <span class="badge badge-accent">稳定版</span>
          <span class="muted tiny">{{ LOGS.length }} 个版本 · {{ totalItems }} 条更新</span>
        </div>
      </div>
    </div>

    <!-- 时间线 -->
    <div class="timeline">
      <div v-for="(v, i) in LOGS" :key="v.version" class="node" :class="{ latest: i === 0 }">
        <div class="axis">
          <span class="dot"></span>
          <span class="line"></span>
        </div>
        <div class="body">
          <div class="node-head">
            <span class="ver">{{ v.version }}</span>
            <span class="node-title">{{ v.title }}</span>
            <span class="spacer"></span>
            <span class="date mono">{{ v.date }}</span>
            <span v-if="i === 0" class="badge badge-accent">最新</span>
          </div>
          <ul class="items">
            <li v-for="(it, j) in v.items" :key="j">{{ it }}</li>
          </ul>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.tiny {
  font-size: 0.85em;
}
.hero {
  background: var(--card);
}
.ver-big {
  font-size: 2em;
  font-weight: 700;
  color: var(--accent);
  line-height: 1.05;
  letter-spacing: -0.5px;
}

.timeline {
  margin-top: 14px;
  display: flex;
  flex-direction: column;
}
.node {
  display: flex;
  gap: 12px;
}
.axis {
  position: relative;
  width: 14px;
  flex: none;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding-top: 6px;
}
.dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  border: 2px solid var(--border);
  background: var(--card);
  flex: none;
  z-index: 1;
}
.node.latest .dot {
  border-color: var(--accent);
  background: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-soft);
}
.line {
  flex: 1;
  width: 2px;
  background: var(--border-soft);
  margin-top: 2px;
}
.node:last-child .line {
  display: none;
}

.body {
  flex: 1;
  min-width: 0;
  padding: 0 0 16px 0;
}
.node-head {
  display: flex;
  align-items: baseline;
  gap: 8px;
  flex-wrap: wrap;
}
.ver {
  font-weight: 700;
  font-family: ui-monospace, Menlo, Consolas, monospace;
  font-size: 1.02em;
}
.node.latest .ver {
  color: var(--accent);
}
.node-title {
  color: var(--text-2);
  font-size: 0.94em;
}
.date {
  font-size: 0.82em;
  color: var(--text-dim);
}
.items {
  margin: 6px 0 0;
  padding-left: 17px;
  color: var(--text-2);
  font-size: 0.92em;
  line-height: 1.7;
}
.items li::marker {
  color: var(--text-dim);
}
</style>
