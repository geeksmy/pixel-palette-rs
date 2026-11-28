<script setup>
/**
 * Aseprite 指南 —— 纯前端教程页。
 * 五个章节：界面速览 / 基础操作 / 常用快捷键 / 导出设置 / 进阶技巧。
 * 配图放在 ui/public/assets/guide/aseprite/ 下，用相对路径引用。
 */
import { ref } from 'vue'
import Page from '../components/Page.vue'

const chapter = ref('ui')
const CHAPTERS = [
  { id: 'ui', name: '界面速览' },
  { id: 'basic', name: '基础操作' },
  { id: 'keys', name: '常用快捷键' },
  { id: 'export', name: '导出设置' },
  { id: 'pro', name: '进阶技巧' }
]

const UI_PARTS = [
  { name: '菜单栏', desc: '文件 / 编辑 / Sprite / 图层 / 帧 / 选择 / 视图 / 帮助，绝大多数命令都能在这里找到。' },
  { name: '工具栏', desc: '左上角一排图标：铅笔、橡皮、油漆桶、直线、矩形、椭圆、选区和吸管，快捷键都是单字母。' },
  { name: '调色板', desc: '右侧的颜色面板，点色块切换前景色；右键可编辑、排序，也能载入外部 .gpl 调色板。' },
  { name: '时间轴', desc: '底部一条时间轴，行是图层、列是帧，动画的每一帧都在这里管理。' },
  { name: '画布', desc: '中间的工作区，滚轮缩放、空格 + 拖动平移；缩放必须是整数倍才不糊。' },
  { name: '状态栏', desc: '最底下显示光标坐标、当前颜色、画布尺寸与缩放倍率。' }
]

const BASIC_STEPS = [
  '新建文件（Ctrl/⌘ + N）：像素画尺寸一般取 16×16、32×32、64×64，颜色模式选 RGB，背景选透明。',
  '先用铅笔（B）起形：铅笔默认 1 像素，按住 Shift 可以画水平 / 垂直 / 45° 直线。',
  '开启「像素完美」模式（铅笔工具选项里的 Pixel-perfect），避免拐角处出现多余的 2 像素台阶。',
  '分图层画：线稿一层、底色一层、阴影一层、高光一层，方便单独调整不误伤。',
  '用吸管（I）从参考图取色，或者直接在调色板里点；切忌随手在取色器里乱拖。',
  '上色用油漆桶（G）配合容差（Tolerance），容差 0 只填同色区域，不会漏到描边外。',
  '加描边：选中图层后 Sprite → Outline，或用「描边」脚本按外轮廓自动加 1 像素。',
  '做明暗：新建正片叠底（Multiply）图层压暗部，新建叠加（Overlay）图层提亮部。',
  '检查像素完美：放大到 800%，逐条看线是否粗细一致、有没有孤立的单像素。',
  '导出前先 Sprite → Sprite Size 确认尺寸是 2 的幂或游戏需要的规格。',
  '保存 .aseprite 源文件（Ctrl/⌘ + S），导出 PNG 用 Ctrl/⌘ + Alt + S。'
]

const KEYS = [
  { act: '铅笔', win: 'B', mac: 'B' },
  { act: '橡皮', win: 'E', mac: 'E' },
  { act: '油漆桶', win: 'G', mac: 'G' },
  { act: '吸管', win: 'I', mac: 'I' },
  { act: '矩形选框', win: 'M', mac: 'M' },
  { act: '套索', win: 'Q', mac: 'Q' },
  { act: '魔棒', win: 'W', mac: 'W' },
  { act: '移动图层内容', win: 'V', mac: 'V' },
  { act: '放大 / 缩小', win: '+ / -', mac: '+ / -' },
  { act: '实际像素（100%）', win: 'Ctrl + 1', mac: '⌘ + 1' },
  { act: '适应窗口', win: 'Ctrl + 0', mac: '⌘ + 0' },
  { act: '临时平移画布', win: '空格 + 拖动', mac: '空格 + 拖动' },
  { act: '撤销 / 重做', win: 'Ctrl + Z / Ctrl + Y', mac: '⌘ + Z / ⌘ + Shift + Z' },
  { act: '新建帧', win: 'Alt + N', mac: '⌥ + N' },
  { act: '播放动画', win: 'Enter', mac: 'Enter' },
  { act: '洋葱皮开关', win: 'Alt + O', mac: '⌥ + O' },
  { act: '新建图层', win: 'Shift + N', mac: '⇧ + N' },
  { act: '复制帧', win: 'Ctrl + Alt + N', mac: '⌘ + ⌥ + N' },
  { act: '保存', win: 'Ctrl + S', mac: '⌘ + S' },
  { act: '导出 PNG', win: 'Ctrl + Alt + S', mac: '⌘ + ⌥ + S' },
  { act: '切换前景/背景色', win: 'X', mac: 'X' },
  { act: '恢复默认前景背景', win: 'D', mac: 'D' },
  { act: '隐藏 / 显示网格', win: 'Ctrl + \'', mac: '⌘ + \'' }
]

const EXPORT_TIPS = [
  'PNG 导出：File → Export → Export As，勾选「Scale」用整数倍放大（如 4×），插值方式一定选 Nearest Neighbor。',
  'GIF 导出：File → Export → Export As，格式选 .gif；帧延迟按 1000/FPS 算，12 FPS ≈ 83ms。',
  'GIF 只支持 1 位透明，半透明边缘会变成白边；需要半透明就用 APNG 或 PNG 序列。',
  'Sprite Sheet 导出：File → Export → Export Sprite Sheet，选「By Rows」或「Packed」，注意留边距（Padding）。',
  '导出 JSON 数据：Sprite Sheet 导出时勾选 JSON，游戏引擎可直接读取每帧的位置与时长。',
  'Aseprite 的九宫格导出（Slices）可配合引擎的 9-slice，做任意尺寸 UI 边框。',
  '导出前确认画布背景是透明的：图层最底下不要有白色填充层，否则 PNG 会带白底。',
  '像素画不要导出 JPG：有损压缩会在硬边周围产生彩色噪点，直接毁掉像素感。',
  '批量导出多尺寸：用 File → Export → Export As 的 Scale 分别导 1×/2×/4×，或用命令行 aseprite -b 批量处理。',
  '色板随文件导出：File → Export → Export Palette，选 .gpl 可导入本工具的调色板页。',
  '导出预览时用 100% 与最终倍率各看一次，避免只在放大状态下好看、缩小后糊成一片。'
]

const PRO_TIPS = [
  '善用 Tilemap 图层（Layer → New Tilemap Layer）：同一块图块改一次，整张地图全部同步更新。',
  '用「参考图层」锁住参考图（图层右侧锁图标），再降低不透明度到 20%，临摹时不会被误画。',
  '自定义笔刷（Edit → New Brush）：把常用的一簇像素存成笔刷，画纹理和草地时效率翻倍。',
  '用「轮廓 + 内发光」代替纯黑描边：把描边色换成主体色的深色版本，画面立刻高级。',
  '抖动是做渐变的利器：先用两种颜色交替铺，再逐步改变交替密度，比直接拉渐变更有像素味。',
  '限制调色板：Sprite → Color Mode → Indexed，强制自己只用 16 色，风格会迅速统一。',
  '洋葱皮（Onion Skin）调成只显示前 1 帧、后 1 帧，避免多帧叠在一起看不清。',
  '循环动画的首尾帧不要重复：8 帧循环，第 9 帧就是第 1 帧，实际只画 8 张。',
  '用「帧标签」（Frame Tag）标记 idle / walk / attack，导出 Sprite Sheet 时会按标签分段。',
  '对称画法：先画一半再用 Edit → Copy Merged + 水平翻转拼回去，人物左右对称时最省事。',
  '善用「颜色量化」：把参考照片先降到 16 色，再照着它的明度关系画，比凭感觉调色准得多。',
  '定期 File → Save As 存版本（v1 / v2），像素画改坏一次可能就回不去了。'
]

const IMGS = {
  ui: 'assets/guide/aseprite/showcase.png',
  theme: 'assets/guide/aseprite/step5_theme.png',
  lang: 'assets/guide/aseprite/step5_lang.png'
}
</script>

<template>
  <Page title="Aseprite 指南" sub="从界面到导出，一份能直接照着做的像素画软件速查">
    <div class="card">
      <div class="tabs" style="margin-bottom: 0">
        <button v-for="c in CHAPTERS" :key="c.id" :class="{ active: chapter === c.id }" @click="chapter = c.id">
          {{ c.name }}
        </button>
      </div>
    </div>

    <!-- ------------------------------------------------ 界面速览 -->
    <div v-if="chapter === 'ui'" class="card" style="margin-top: 12px">
      <div class="card-title">🖥 界面速览</div>
      <p class="lead">
        Aseprite 的界面是典型的「菜单 + 工具栏 + 画布 + 右侧面板 + 底部时间轴」结构，
        第一次打开先认这六块区域就够了。
      </p>

      <div class="shot">
        <img :src="IMGS.ui" alt="Aseprite 偏好设置界面" />
        <div class="cap">设置窗口：外观、主题、语言都在这里改（Edit → Preferences）</div>
      </div>

      <ol class="steps">
        <li v-for="(p, i) in UI_PARTS" :key="i">
          <b>{{ p.name }}</b> —— {{ p.desc }}
        </li>
      </ol>

      <div class="grid-2" style="margin-top: 12px">
        <div class="mini">
          <div class="mini-title">主题（Theme）</div>
          <img :src="IMGS.theme" alt="Aseprite 主题设置" />
        </div>
        <div class="mini">
          <div class="mini-title">语言（Language）</div>
          <img :src="IMGS.lang" alt="Aseprite 语言设置" />
        </div>
      </div>
      <p class="note">
        想用简体中文：Edit → Preferences → General → Language 里选「简体中文 (zh_Hans)」，
        喜欢更贴近像素风的可以选 Boutique Bitmap 主题。
      </p>
    </div>

    <!-- ------------------------------------------------ 基础操作 -->
    <div v-else-if="chapter === 'basic'" class="card" style="margin-top: 12px">
      <div class="card-title">✏️ 基础操作：画完第一张像素画</div>
      <p class="lead">按顺序走一遍，基本就掌握了一个完整的作画流程。</p>
      <ol class="steps">
        <li v-for="(s, i) in BASIC_STEPS" :key="i">{{ s }}</li>
      </ol>
      <div class="tip">
        💡 新手最容易犯的错：一上来就画 512×512。像素画从 32×32 开始，画满 20 张再涨尺寸。
      </div>
    </div>

    <!-- ------------------------------------------------ 快捷键 -->
    <div v-else-if="chapter === 'keys'" class="card" style="margin-top: 12px">
      <div class="card-title">⌨️ 常用快捷键</div>
      <p class="lead">macOS 上多数 Ctrl 换成 ⌘、Alt 换成 ⌥；工具键两种平台一致。</p>
      <table class="table">
        <thead>
          <tr><th>操作</th><th>Windows</th><th>macOS</th></tr>
        </thead>
        <tbody>
          <tr v-for="k in KEYS" :key="k.act">
            <td>{{ k.act }}</td>
            <td><kbd>{{ k.win }}</kbd></td>
            <td><kbd>{{ k.mac }}</kbd></td>
          </tr>
        </tbody>
      </table>
      <div class="tip">💡 快捷键可以在 Edit → Keyboard Shortcuts 里改，建议先把不顺手的那几个换掉。</div>
    </div>

    <!-- ------------------------------------------------ 导出设置 -->
    <div v-else-if="chapter === 'export'" class="card" style="margin-top: 12px">
      <div class="card-title">📤 导出设置</div>
      <p class="lead">像素画的导出只有一条铁律：<b>整数倍放大 + 最近邻插值</b>，其它都是细节。</p>
      <ol class="steps">
        <li v-for="(t, i) in EXPORT_TIPS" :key="i">{{ t }}</li>
      </ol>
      <div class="tip">💡 导出后一定用系统看图工具按 100% 再看一眼，确认没有被缩放糊掉。</div>
    </div>

    <!-- ------------------------------------------------ 进阶技巧 -->
    <div v-else class="card" style="margin-top: 12px">
      <div class="card-title">🚀 进阶技巧</div>
      <p class="lead">这些技巧能让你的效率和成品质感同时上一个台阶。</p>
      <ol class="steps">
        <li v-for="(t, i) in PRO_TIPS" :key="i">{{ t }}</li>
      </ol>
      <div class="tip">💡 想更进一步，就去看 Aseprite 官方的 script API，很多重复劳动可以写脚本一键完成。</div>
    </div>
  </Page>
</template>

<style scoped>
.lead {
  margin: 0 0 10px;
  color: var(--text-2);
  line-height: 1.7;
}
.steps {
  margin: 0;
  padding-left: 20px;
  line-height: 1.85;
  color: var(--text-2);
}
.steps li {
  margin-bottom: 4px;
}
.steps li::marker {
  color: var(--accent);
  font-weight: 600;
}
.steps b {
  color: var(--text);
}
.tip {
  margin-top: 12px;
  padding: 8px 11px;
  border-left: 3px solid var(--accent);
  background: var(--accent-soft);
  border-radius: 0 6px 6px 0;
  color: var(--text-2);
  font-size: 0.92em;
  line-height: 1.65;
}
.shot {
  margin: 8px 0 12px;
  text-align: center;
}
.shot img {
  max-width: 100%;
  max-height: 300px;
  border: 1px solid var(--border-soft);
  border-radius: 8px;
}
.cap {
  margin-top: 5px;
  font-size: 0.82em;
  color: var(--text-dim);
}
.mini img {
  width: 100%;
  border: 1px solid var(--border-soft);
  border-radius: 6px;
}
.mini-title {
  font-size: 0.88em;
  color: var(--text-2);
  margin-bottom: 4px;
}
.note {
  margin: 10px 0 0;
  color: var(--text-dim);
  font-size: 0.9em;
  line-height: 1.65;
}
kbd {
  display: inline-block;
  padding: 1px 6px;
  border: 1px solid var(--border);
  border-bottom-width: 2px;
  border-radius: 4px;
  background: var(--bg-alt);
  font-family: ui-monospace, Menlo, Consolas, monospace;
  font-size: 0.85em;
  color: var(--text);
  white-space: nowrap;
}
</style>
