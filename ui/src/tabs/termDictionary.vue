<script setup>
/**
 * 术语词典 —— 纯前端数据页。
 * 内置 48 条像素画常用术语，支持「中文 / 英文 / 解释」全文搜索与分类筛选，点击展开详情。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'

/** 分类：基础 / 色彩 / 绘制 / 动画 / 技术 / 透视 */
const TERMS = [
  { term: '抖动', en: 'Dithering', category: '绘制', desc: '用两种颜色的像素交错排列，模拟出中间色或渐变的视觉效果，是限制调色板下做过渡的核心手法。' },
  { term: '抗锯齿', en: 'Antialiasing', category: '基础', desc: '在边缘加入过渡色让线条看起来更平滑。像素画里通常是手动铺几个中间色像素，而不是软件自动插值。' },
  { term: '色带', en: 'Banding', category: '色彩', desc: '渐变过渡处出现一条条可见的色块边界，通常因为色阶太少或明度步进不均，显得廉价。' },
  { term: '明度值', en: 'Value', category: '色彩', desc: '颜色在黑白尺度上的亮度，HSV 里的 V。像素画做体积感主要靠拉开明度差，而不是靠加饱和。' },
  { term: '色相', en: 'Hue', category: '色彩', desc: '颜色在色环上的位置（红橙黄绿青蓝紫），HSV 里的 H，决定"这是什么颜色"。' },
  { term: '饱和度', en: 'Saturation', category: '色彩', desc: '颜色的鲜艳程度，HSV 里的 S。越高越纯，越低越接近灰；画阴影时常降饱和并偏冷。' },
  { term: '像素完美', en: 'Pixel Perfect', category: '基础', desc: '线条不出现粗细跳变、不出现被"吃掉"的拐角像素，每条线视觉粗细一致。Aseprite 有同名铅笔模式。' },
  { term: '精灵', en: 'Sprite', category: '基础', desc: '游戏里可以独立移动的 2D 小图，如角色、道具、子弹。通常尺寸很小，一个文件一张。' },
  { term: '图集', en: 'Sprite Sheet', category: '基础', desc: '把多个精灵或动画帧拼进一张大图，减少游戏引擎的贴图切换次数，也叫精灵表。' },
  { term: '调色板', en: 'Palette', category: '色彩', desc: '一张作品允许使用的全部颜色集合，通常不超过 16~32 色，限制越大风格越统一。' },
  { term: '限制调色板', en: 'Restricted Palette', category: '色彩', desc: '刻意限定只能用 N 种颜色作画，如 NES 的 54 色、Game Boy 的 4 色，是像素画的重要训练方式。' },
  { term: 'Aseprite', en: 'Aseprite', category: '基础', desc: '最主流的像素画与像素动画软件，支持图层、洋葱皮、Tilemap、调色板与 GIF 导出，本工具导出的色板可直接导入。' },
  { term: '索引色', en: 'Indexed Color', category: '技术', desc: '每个像素只存一个调色板索引号而不是 RGB 值，文件极小，PNG-8 与 GIF 都是这种格式。' },
  { term: '半透明', en: 'Alpha', category: '技术', desc: '像素的透明度通道。像素画通常只在阴影、水面、光效上用，大面积半透明会糊掉像素的硬边质感。' },
  { term: '棋盘格', en: 'Checkerboard', category: '技术', desc: '表示透明的灰白格子背景，也指用两色方格拼出的棋盘纹理，常见于地板与旗面。' },
  { term: '描边', en: 'Outline', category: '绘制', desc: '沿图形外缘加一圈像素，让角色从背景中分离出来。常用比主体更深的同色系颜色，而不是纯黑。' },
  { term: '内描边', en: 'Inner Outline', category: '绘制', desc: '描边画在图形内部，不改变外轮廓尺寸，适合小尺寸精灵，能省下一圈宝贵的像素。' },
  { term: '剪影', en: 'Silhouette', category: '绘制', desc: '只保留外形轮廓的纯色块。设计角色时先看剪影是否可辨识，是像素角色设计的第一步检查。' },
  { term: '锚点', en: 'Anchor', category: '技术', desc: '精灵在游戏里定位的参考点，常见底部中心（脚底），决定角色站在地面上的位置。' },
  { term: '九宫格', en: '9-Slice', category: '技术', desc: '把一张图切成九块，四角不变、四边单向拉伸、中间双向拉伸，用来做任意尺寸的 UI 边框与对话框。' },
  { term: '图块', en: 'Tile', category: '基础', desc: '可无缝拼接的方形小图，通常 8/16/32 像素，是 Tilemap 地图的最小单位。' },
  { term: '自动图块', en: 'Autotile', category: '技术', desc: '引擎按相邻图块自动挑选正确的边角变体（草地接水、道路转角），省去手动摆每一块。' },
  { term: '倾斜视角', en: 'Isometric', category: '透视', desc: '等距投影的俗称，用 2:1 的菱形网格表现有高度感的俯视场景，像素画的经典斜 45° 变体。' },
  { term: '透视', en: 'Perspective', category: '透视', desc: '近大远小的空间表现法。像素画受分辨率限制，多用一点/两点透视并刻意弱化细节。' },
  { term: '正交', en: 'Orthographic', category: '透视', desc: '没有近大远小的平行投影，2D 游戏最常用；等距投影也是一种正交投影。' },
  { term: '视差', en: 'Parallax', category: '技术', desc: '让远景滚动得比近景慢，制造纵深感。像素游戏通常用 2~4 层不同速度的背景实现。' },
  { term: '关键帧', en: 'Keyframe', category: '动画', desc: '动画中定义关键姿势的那几帧，中间帧由补间或手绘补齐，决定动作的节奏与力度。' },
  { term: '补间', en: 'Tween', category: '动画', desc: '两张关键帧之间的过渡帧。像素动画因为像素太少，常需要手动修形，自动补间会糊。' },
  { term: '洋葱皮', en: 'Onion Skin', category: '动画', desc: '把前后帧半透明叠在当前帧下面，方便对齐动作。Aseprite 里可设前后帧数量与着色。' },
  { term: '帧率', en: 'FPS', category: '动画', desc: '每秒播放的帧数。像素动画常用 8~12 FPS 做顿感，需要丝滑时再提到 24。' },
  { term: '循环', en: 'Loop', category: '动画', desc: '首尾帧能自然衔接的动画，走路、待机、火焰都靠循环；首尾帧通常不重复绘制同一个姿势。' },
  { term: 'AI 导出', en: 'AI Export', category: '技术', desc: '指把位图矢量化导出为 SVG/AI 格式。像素画矢量化会丢硬边，一般只用于印刷放大。' },
  { term: 'LZW', en: 'LZW', category: '技术', desc: 'GIF 与 PNG 使用的无损压缩算法，对大面积同色区域压缩率极高，所以像素图文件特别小。' },
  { term: 'GIF89a', en: 'GIF89a', category: '技术', desc: '支持动画与透明色的 GIF 版本，可设每帧延迟与循环次数；只有 1 位透明，边缘容易出白边。' },
  { term: '位深', en: 'Bit Depth', category: '技术', desc: '每个像素用多少位存颜色。1 位=黑白两色，4 位=16 色，8 位=256 色，24 位=真彩。' },
  { term: '色深', en: 'Color Depth', category: '技术', desc: '与位深同义，指单个像素可表示的颜色总数。像素画常在 4~8 位区间内刻意限制自己。' },
  { term: '抖动矩阵', en: 'Dither Matrix', category: '绘制', desc: '一组固定排列的阈值，按坐标查表决定该点用前景色还是背景色，是有序抖动的实现方式。' },
  { term: 'Bayer 矩阵', en: 'Bayer Matrix', category: '绘制', desc: '最经典的有序抖动矩阵（2×2、4×4、8×8），产生规则的网点纹理，复古感很强。' },
  { term: '误差扩散', en: 'Error Diffusion', category: '绘制', desc: '把当前像素的量化误差按权重分给邻近像素，比有序抖动更自然但纹理不规则。' },
  { term: 'Floyd-Steinberg', en: 'Floyd-Steinberg', category: '绘制', desc: '最常用的误差扩散算法，按 7/3/5/1 的比例把误差分给右、左下、下、右下四个邻居。' },
  { term: '调色板交换', en: 'Palette Swap', category: '技术', desc: '保持像素图形不变，只替换调色板，就能做出换色敌人、玩家配色、受伤闪红等效果。' },
  { term: '色板循环', en: 'Palette Cycling', category: '动画', desc: '按顺序轮换调色板里的颜色索引，让瀑布、岩浆流动起来，不需要额外的帧。' },
  { term: '像素密度', en: 'Pixel Density', category: '基础', desc: '单位显示面积里包含的逻辑像素数。像素画要保证每个逻辑像素被整数倍放大，否则会糊。' },
  { term: '缩放倍数', en: 'Scale Factor', category: '基础', desc: '显示时的整数放大倍率（2×/3×/4×）。必须整数倍 + 最近邻采样，才能保持像素锐利。' },
  { term: '最近邻', en: 'Nearest Neighbor', category: '技术', desc: '放大时直接复制最近的像素，边缘保持硬朗，是像素画唯一正确的缩放算法。' },
  { term: '双线性', en: 'Bilinear', category: '技术', desc: '放大时对周围像素做线性插值，会模糊边缘。像素画放大要避免，但缩略预览时可用。' },
  { term: '色温', en: 'Color Temperature', category: '色彩', desc: '颜色的冷暖倾向。暖色（红橙黄）有前进感，冷色（蓝紫）有后退感，是拉开空间层次的关键。' },
  { term: '冷暖', en: 'Warm / Cool', category: '色彩', desc: '画面调性的基本对立。像素画常让受光面偏暖、阴影偏冷，一个小小的互补就能让体积立起来。' },
  { term: '互补色', en: 'Complementary', category: '色彩', desc: '色环上相对 180° 的两色，对比最强。像素画里常用来做主色与点缀，注意控制面积比例。' },
  { term: '类比色', en: 'Analogous', category: '色彩', desc: '色环上相邻 30° 左右的颜色，过渡柔和统一，适合表现同一物体的明暗阶梯。' },
  { term: '三角配色', en: 'Triadic', category: '色彩', desc: '色环上间隔 120° 的三色，色彩丰富又平衡，适合角色+背景+特效三者的分配。' },
  { term: '抖动过渡', en: 'Dither Gradient', category: '绘制', desc: '用抖动密度从密到疏表现渐变，是限制色数下做天空、金属反光的常用技巧。' },
  { term: '像素簇', en: 'Cluster', category: '绘制', desc: '相邻同色像素组成的块。像素画讲究"簇"的形状完整，避免出现孤立的单像素噪点。' },
  { term: '孤像素', en: 'Orphan Pixel', category: '绘制', desc: '与主体不相连的单个像素，通常被视为噪点。除非表现高光或火花，否则应删掉。' }
]

const CATS = ['全部', '基础', '色彩', '绘制', '动画', '技术', '透视']

const keyword = ref('')
const cat = ref('全部')
const openKey = ref('')

const filtered = computed(() => {
  const k = keyword.value.trim().toLowerCase()
  return TERMS.filter((t) => {
    if (cat.value !== '全部' && t.category !== cat.value) return false
    if (!k) return true
    return (
      t.term.toLowerCase().includes(k) ||
      t.en.toLowerCase().includes(k) ||
      t.desc.toLowerCase().includes(k)
    )
  })
})

const countOf = (c) => (c === '全部' ? TERMS.length : TERMS.filter((t) => t.category === c).length)

function toggle(t) {
  const k = t.en
  openKey.value = openKey.value === k ? '' : k
}
</script>

<template>
  <Page title="术语词典" sub="像素画里的行话，看不懂就回来查一下">
    <div class="card">
      <div class="row-wrap">
        <input v-model="keyword" class="input" style="max-width: 280px" placeholder="搜索术语 / English / 解释…" />
        <div class="segmented">
          <button v-for="c in CATS" :key="c" :class="{ active: cat === c }" @click="cat = c">
            {{ c }}<span class="cnt">{{ countOf(c) }}</span>
          </button>
        </div>
      </div>
    </div>

    <div class="muted tiny" style="margin: 12px 0 6px">
      共 {{ filtered.length }} 条{{ keyword ? '（已按关键词过滤）' : '' }}，点卡片看完整解释。
    </div>

    <div v-if="!filtered.length" class="empty">
      <span class="big">🔍</span>
      <span>没找到「{{ keyword }}」，换个词试试。</span>
    </div>

    <div v-else class="terms">
      <div
        v-for="t in filtered"
        :key="t.en"
        class="term"
        :class="{ open: openKey === t.en }"
        @click="toggle(t)"
      >
        <div class="term-head">
          <span class="term-cn">{{ t.term }}</span>
          <span class="term-en mono">{{ t.en }}</span>
          <span class="spacer"></span>
          <span class="badge">{{ t.category }}</span>
        </div>
        <p class="term-desc">{{ t.desc }}</p>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.tiny {
  font-size: 0.85em;
}
.cnt {
  margin-left: 5px;
  font-size: 0.8em;
  opacity: 0.65;
}
.terms {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 8px;
}
.term {
  border: 1px solid var(--border-soft);
  border-radius: 8px;
  background: var(--card);
  padding: 9px 12px;
  cursor: pointer;
  transition: border-color 0.12s, background 0.12s;
}
.term:hover {
  border-color: var(--accent);
  background: var(--hover-bg);
}
.term.open {
  border-color: var(--accent);
  background: var(--accent-soft);
}
.term-head {
  display: flex;
  align-items: baseline;
  gap: 7px;
}
.term-cn {
  font-weight: 600;
}
.term-en {
  font-size: 0.82em;
  color: var(--text-dim);
}
.term-desc {
  margin: 6px 0 0;
  color: var(--text-2);
  font-size: 0.9em;
  line-height: 1.6;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.term.open .term-desc {
  display: block;
  -webkit-line-clamp: unset;
  overflow: visible;
}
</style>
