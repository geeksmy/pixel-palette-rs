/**
 * Tab 注册表 —— 对齐 Qt 版 `ui/TabIndex.h` 的 71 个常量与
 * `ui/mainwindow.cpp` 的 `metas[]` 顺序（emoji + 名称）。
 *
 * `component` 用动态 import，实现和 Qt 版 `registerTabFactories()` 一样的懒加载：
 * 只有第一次切到该 Tab 时才把对应 chunk 拉下来。
 */

export const TABS = [
  { id: 0, key: 'home', title: '🏠 首页', group: '常驻' },
  { id: 1, key: 'colorWheel', title: '🎨 调色轮', group: '光影' },
  { id: 2, key: 'colorRelation', title: '🗺 色彩关系', group: '光影' },
  { id: 3, key: 'valueCheck', title: '🔍 明度检查', group: '光影' },
  { id: 4, key: 'shadingRamp', title: '📊 色阶生成', group: '光影' },
  { id: 5, key: 'ditherPreview', title: '🔬 抖动预览', group: '光影' },
  { id: 6, key: 'colorBlind', title: '👁 色盲模拟', group: '光影' },
  { id: 7, key: 'imageQuantize', title: '🖼 参考图简化', group: '光影' },
  { id: 8, key: 'antiAlias', title: '✨ 抗锯齿', group: '光影' },
  { id: 9, key: 'paletteCompare', title: '⚖ 调色板对比', group: '光影' },
  { id: 10, key: 'valueGrayscale', title: '⚫ 明暗重构', group: '光影' },
  { id: 11, key: 'outlineExtractor', title: '🖊 轮廓提取', group: '造型' },
  { id: 12, key: 'silhouetteTest', title: '👤 剪影测试', group: '造型' },
  { id: 13, key: 'pixelShape', title: '⬤ 形状生成', group: '造型' },
  { id: 14, key: 'symmetryCheck', title: '🪞 对称检查', group: '造型' },
  { id: 15, key: 'proportionGrid', title: '📐 比例网格', group: '造型' },
  { id: 16, key: 'pixelGridAnalyzer', title: '🔎 网格分析', group: '认知' },
  { id: 17, key: 'resolutionCompare', title: '🔍 分辨率对照', group: '认知' },
  { id: 18, key: 'pixelDensityHeatmap', title: '🔥 密度热力图', group: '认知' },
  { id: 19, key: 'lightSourceSim', title: '💡 光源方向', group: '光影' },
  { id: 20, key: 'valueDistribution', title: '📊 明暗分阶', group: '光影' },
  { id: 21, key: 'ambientLightSim', title: '🌅 环境光', group: '光影' },
  { id: 22, key: 'colorTrapDetector', title: '🚨 配色陷阱', group: '光影' },
  { id: 23, key: 'materialTexture', title: '🧱 材质模板', group: '认知' },
  { id: 24, key: 'textureTilePreview', title: '🧩 纹理平铺', group: '认知' },
  { id: 25, key: 'workCompare', title: '📸 作品对比', group: '成长' },
  { id: 26, key: 'learningCurve', title: '📈 学习曲线', group: '成长' },
  { id: 27, key: 'weeklyReview', title: '📊 每周复盘', group: '成长' },
  { id: 28, key: 'dailyChallenge', title: '🎲 每日练习', group: '成长' },
  { id: 29, key: 'randomPixelGenerator', title: '🎰 随机生成', group: '成长' },
  { id: 30, key: 'styleTransfer', title: '🎨 风格迁移', group: '成长' },
  { id: 31, key: 'checkinPoster', title: '📸 打卡海报', group: '分享' },
  { id: 32, key: 'progressCompare', title: '📈 前后对比', group: '成长' },
  { id: 33, key: 'portfolioExport', title: '🗂 作品集', group: '分享' },
  { id: 34, key: 'learningPath', title: '🗺 学习路线', group: '学习' },
  { id: 35, key: 'workScorer', title: '⭐ 作品评分', group: '成长' },
  { id: 36, key: 'animationWorkbench', title: '🎬 动画工作台', group: '动画' },
  { id: 37, key: 'paletteLibrary', title: '🎨 配色灵感', group: '光影' },
  { id: 38, key: 'pixelGifTutorial', title: '📖 教程浏览', group: '学习' },
  { id: 39, key: 'versionLog', title: '📋 版本记录', group: '学习' },
  { id: 40, key: 'ditherPatternLibrary', title: '🔬 抖动图案库', group: '光影' },
  { id: 41, key: 'termDictionary', title: '📖 术语词典', group: '学习' },
  { id: 42, key: 'pomodoroTimer', title: '🍅 番茄钟', group: '成长' },
  { id: 43, key: 'perspectiveGrid', title: '📐 透视网格', group: '造型' },
  { id: 44, key: 'pixelDimCalculator', title: '📏 尺寸计算器', group: '造型' },
  { id: 45, key: 'paletteChallenge', title: '🎯 调色板挑战', group: '光影' },
  { id: 46, key: 'bodyProportion', title: '🧍 人体比例', group: '造型' },
  { id: 47, key: 'pixelDiff', title: '🔍 像素画对比', group: '成长' },
  { id: 48, key: 'paletteHealth', title: '🎯 调色板健康度', group: '光影' },
  { id: 49, key: 'colorLearner', title: '🎨 颜色基础', group: '学习' },
  { id: 50, key: 'textureLearner', title: '🎨 材质质感', group: '学习' },
  { id: 51, key: 'perspectiveBasics', title: '📐 透视与形体', group: '学习' },
  { id: 52, key: 'drawingProcess', title: '🎨 作画流程', group: '学习' },
  { id: 53, key: 'exportCenter', title: '📤 导出与分享', group: '分享' },
  { id: 54, key: 'animationLearner', title: '🎬 像素动画学习', group: '学习' },
  { id: 55, key: 'beadPattern', title: '🫧 拼豆图纸', group: '造型' },
  { id: 56, key: 'settings', title: '⚙ 设置', group: '系统' },
  { id: 57, key: 'pixelScale', title: '🔍 像素缩放', group: '造型' },
  { id: 58, key: 'batchReplace', title: '🎨 批量换色', group: '光影' },
  { id: 59, key: 'asepriteGuide', title: '🎨 Aseprite 指南', group: '学习' },
  { id: 60, key: 'learningCenter', title: '🎓 学习中心', group: '学习' },
  { id: 61, key: 'learningResources', title: '🔗 学习资源', group: '学习' },
  { id: 62, key: 'gridOverlay', title: '🔲 像素查看器', group: '认知' },
  { id: 63, key: 'myPalette', title: '🗂 我的调色板', group: '光影' },
  { id: 64, key: 'colorTemperature', title: '🌡 冷暖颜色学习', group: '光影' },
  { id: 65, key: 'lightShadow', title: '💡 光影推演', group: '光影' },
  { id: 66, key: 'diskCleaner', title: '🧹 C盘瘦身', group: '系统' },
  { id: 67, key: 'startupManager', title: '🚀 启动项管理', group: '系统' },
  { id: 68, key: 'blueScreenAnalyzer', title: '💥 蓝屏分析', group: '系统' },
  { id: 69, key: 'spriteEffect', title: '🎬 素材合成台', group: '动画' },
  { id: 70, key: 'eraseFill', title: '🧽 擦除修复', group: '造型' }
]

/** 首页快捷入口（对应 Qt 版 HomeTab 的推荐位） */
export const HOME_SHORTCUTS = [
  { id: 1, emoji: '🎨', name: '调色轮', desc: '取色、看色相环' },
  { id: 37, emoji: '🎨', name: '配色灵感', desc: '64 套经典配色' },
  { id: 7, emoji: '🖼', name: '参考图简化', desc: '照片转像素色块' },
  { id: 60, emoji: '🎓', name: '学习中心', desc: '跟练 + 自动评分' },
  { id: 36, emoji: '🎬', name: '动画工作台', desc: '逐帧编辑与预览' },
  { id: 55, emoji: '🫧', name: '拼豆图纸', desc: '导出可打印图纸' }
]

/** 导航栏分组（相同 group 的 Tab 归在一起） */
export const TAB_GROUPS = ['常驻', '光影', '造型', '认知', '成长', '学习', '动画', '分享', '系统']

const modules = {}
for (const t of TABS) {
  // Vite 静态分析需要字面量目录，用 glob 一次性收集全部 Tab 组件
  void t
}

const tabModules = import.meta.glob('../tabs/*.vue')

/** 懒加载：返回组件的异步工厂 */
export function loadTab(key) {
  const path = `../tabs/${key}.vue`
  const loader = tabModules[path]
  if (!loader) return null
  return loader
}

export function tabById(id) {
  return TABS.find((t) => t.id === id) || null
}

export function tabByKey(key) {
  return TABS.find((t) => t.key === key) || null
}
