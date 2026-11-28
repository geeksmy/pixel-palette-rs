<script setup>
/**
 * 💥 蓝屏分析 —— 纯前端知识库，不做实际系统诊断。
 * 内置常见停止代码的原因与排查步骤，可按代码/名称/原因搜索，并按严重程度筛选。
 */
import { ref, computed } from 'vue'
import Page from '../components/Page.vue'

/* 严重程度：致命 = 多半硬件或系统崩溃；严重 = 需尽快处理；一般 = 多为配置/驱动问题 */
const DB = [
  {
    code: 'CRITICAL_PROCESS_DIED',
    name: '关键进程终止',
    severity: '致命',
    cause: '系统关键进程（如 csrss、wininit、services）意外结束，常见于系统文件损坏、驱动冲突或恶意软件破坏。',
    fix: [
      '用安装 U 盘启动进 WinRE，执行 sfc /scannow 与 DISM /Online /Cleanup-Image /RestoreHealth。',
      '安全模式下运行杀毒软件全盘扫描，排除劫持关键进程的恶意程序。',
      '检查最近安装的驱动与更新，逐一回滚到出问题前的时间点。',
      '仍无效则用「系统还原」回到正常还原点，或考虑保留数据重装系统。'
    ]
  },
  {
    code: 'IRQL_NOT_LESS_OR_EQUAL',
    name: 'IRQL 不合法访问',
    severity: '致命',
    cause: '驱动在过高的中断请求级别（IRQL）访问了可分页内存，几乎都是驱动或内存故障引起。',
    fix: [
      '在事件查看器里找崩溃前后的驱动报错，优先卸载最近更新过的网卡/显卡/杀毒驱动。',
      '运行 Windows 内存诊断（mdsched.exe），排查内存条接触不良或颗粒损坏。',
      '关闭内存超频（XMP/EXPO）与 CPU 超频，恢复 BIOS 默认值再观察。',
      '用驱动人生之外的正规渠道重装主板芯片组驱动。'
    ]
  },
  {
    code: 'UNEXPECTED_STORE_EXCEPTION',
    name: '存储异常',
    severity: '严重',
    cause: '内存管理器访问存储（页面文件、SSD 缓存）时失败，多与硬盘健康、页面文件损坏或内存有关。',
    fix: [
      '用 CrystalDiskInfo 查看 SSD/HDD 的 SMART 健康度与通电次数，接近报废就尽快备份换盘。',
      '关闭页面文件后重启，再重新设回「系统管理的大小」，重建 pagefile.sys。',
      '执行 chkdsk C: /f /r 修复文件系统与坏道。',
      '确认内存无故障后，更新主板存储控制器与 NVMe 驱动。'
    ]
  },
  {
    code: 'PAGE_FAULT_IN_NONPAGED_AREA',
    name: '非分页区页面错误',
    severity: '致命',
    cause: '系统访问了不存在的非分页内存地址，通常指向坏内存、驱动 bug 或磁盘上的页面文件损坏。',
    fix: [
      '优先跑内存诊断，并逐条插拔内存条定位故障条。',
      '安全模式下卸载最近安装的驱动或软件（尤其是内核级防护、虚拟光驱）。',
      '执行 chkdsk /f /r 与 sfc /scannow 修复系统文件。',
      '关闭 BIOS 里的内存超频，更新主板 BIOS 到稳定版本。'
    ]
  },
  {
    code: 'SYSTEM_SERVICE_EXCEPTION',
    name: '系统服务异常',
    severity: '严重',
    cause: '从非特权代码切换到内核态时发生异常，常由显卡驱动、杀毒软件或系统文件损坏导致。',
    fix: [
      '用 DDU 干净卸载显卡驱动后重装官方稳定版。',
      '暂时停用第三方杀毒与系统优化工具，观察是否复现。',
      '执行 sfc /scannow 与 DISM 修复组件存储。',
      '卸载最近安装的虚拟化/沙盘类软件。'
    ]
  },
  {
    code: 'DPC_WATCHDOG_VIOLATION',
    name: 'DPC 看门狗超时',
    severity: '严重',
    cause: '某个驱动的延迟过程调用（DPC）执行时间过长，拖垮了系统看门狗，多见于 SSD 固件与网卡驱动。',
    fix: [
      '更新 SSD 固件与主板芯片组驱动，尤其是 NVMe 驱动。',
      '把 SATA 模式确认在 AHCI（不要在 IDE/RAID 间来回切）。',
      '卸载第三方磁盘加密、虚拟光驱与旧版网卡驱动。',
      '若为老平台，尝试在 BIOS 关闭 C-State 节能选项。'
    ]
  },
  {
    code: 'KERNEL_SECURITY_CHECK_FAILURE',
    name: '内核安全检查失败',
    severity: '致命',
    cause: '内核检测到关键数据结构被破坏，常见于驱动越界写入、内存故障或系统文件被篡改。',
    fix: [
      '运行内存诊断，排除内存条问题。',
      '卸载最近更新的驱动与内核级软件，特别是外挂式防护与模拟器。',
      '执行 sfc /scannow，并用 DISM 修复系统映像。',
      '检查是否中了修改内核结构的恶意程序。'
    ]
  },
  {
    code: 'MEMORY_MANAGEMENT',
    name: '内存管理错误',
    severity: '致命',
    cause: '内存管理器发现严重不一致，绝大多数是内存条故障、接触不良或不稳定超频。',
    fix: [
      '拔下内存条用橡皮擦清洁金手指，换插槽重插，逐条测试。',
      '关闭 XMP/EXPO 与手动超频，恢复默认频率。',
      '运行 MemTest86 至少完整一轮，出现报错就换条。',
      '更新主板 BIOS，排除内存兼容性问题。'
    ]
  },
  {
    code: 'NTFS_FILE_SYSTEM',
    name: 'NTFS 文件系统错误',
    severity: '严重',
    cause: 'NTFS 驱动在读写时发现磁盘结构损坏，可能来自坏道、突然断电或数据线松动。',
    fix: [
      '执行 chkdsk C: /f /r 修复文件系统与坏扇区。',
      '检查 SATA/电源线是否插紧，替换数据线排查接触问题。',
      '用 CrystalDiskInfo 查看硬盘健康度，出现重映射扇区就备份换盘。',
      '避免在读写时强制断电或拔盘。'
    ]
  },
  {
    code: 'ATTEMPTED_WRITE_TO_READONLY_MEMORY',
    name: '写入只读内存',
    severity: '致命',
    cause: '驱动或程序试图写入被标记为只读的内存页，通常由驱动 bug 或内存损坏引起。',
    fix: [
      '卸载最近安装或更新的驱动，尤其是显卡、网卡与安全软件驱动。',
      '运行内存诊断排查内存故障。',
      '执行 sfc /scannow 检查系统文件完整性。',
      '更新主板 BIOS 与芯片组驱动。'
    ]
  },
  {
    code: 'BAD_POOL_HEADER',
    name: '内存池头损坏',
    severity: '致命',
    cause: '内核内存池的头部结构被破坏，常见于驱动重复释放内存或越界写。',
    fix: [
      '卸载最近安装的驱动与内核级软件（虚拟光驱、加密盘、旧版杀毒）。',
      '启用驱动验证程序（verifier）定位出问题的驱动。',
      '运行内存诊断与 sfc /scannow。',
      '更新主板芯片组与存储驱动到官方版本。'
    ]
  },
  {
    code: 'DRIVER_IRQL_NOT_LESS_OR_EQUAL',
    name: '驱动 IRQL 访问错误',
    severity: '致命',
    cause: '某个驱动在过高的 IRQL 上访问了可分页内存，错误信息里通常会点名具体 .sys 文件。',
    fix: [
      '记下蓝屏页面上点名的 .sys 文件名，据此定位并卸载对应驱动。',
      '优先更新网卡、无线网卡与显卡驱动。',
      '用驱动验证程序（verifier）复现并确认问题驱动。',
      '排除内存故障后再考虑重装系统。'
    ]
  },
  {
    code: 'INACCESSIBLE_BOOT_DEVICE',
    name: '无法访问启动设备',
    severity: '致命',
    cause: '系统启动时找不到系统盘，常见于 SATA 模式被改、驱动缺失、盘符错乱或硬盘掉线。',
    fix: [
      '进 BIOS 确认系统盘被识别，SATA 模式改回安装系统时的设置（多为 AHCI）。',
      '检查硬盘数据线与电源线，换口重插。',
      '用 WinRE 执行 bootrec /fixmbr、/fixboot、/rebuildbcd 修复引导。',
      '若为 NVMe 新盘，需在安装时加载对应存储驱动。'
    ]
  },
  {
    code: 'WHEA_UNCORRECTABLE_ERROR',
    name: '硬件不可纠正错误',
    severity: '致命',
    cause: 'Windows 硬件错误架构报告了无法纠正的硬件错误，指向 CPU、内存、主板供电或过热。',
    fix: [
      '清理机箱灰尘、重涂硅脂，确认散热器压紧、温度正常。',
      '恢复 BIOS 默认设置，关闭所有超频与降压。',
      '逐条测试内存，检查 CPU 供电与主板电容是否异常。',
      '更新主板 BIOS；若仍复现，考虑送修或更换故障硬件。'
    ]
  },
  {
    code: 'VIDEO_TDR_FAILURE',
    name: '显卡响应超时',
    severity: '严重',
    cause: '显卡驱动在限定时间内没有响应，系统重置了显示驱动，常由显卡过热、供电不足或驱动不稳引起。',
    fix: [
      '用 DDU 彻底卸载显卡驱动后安装官方稳定版。',
      '检查显卡温度与风扇转速，清理积灰、改善机箱风道。',
      '确认电源功率足够，替换 PCIe 供电线排查接触问题。',
      '关闭显卡超频，必要时降低核心/显存频率。'
    ]
  },
  {
    code: 'KMODE_EXCEPTION_NOT_HANDLED',
    name: '内核模式异常未处理',
    severity: '严重',
    cause: '内核模式程序触发了异常却没有处理，多由不兼容驱动或系统服务导致，信息里常带异常代码。',
    fix: [
      '根据蓝屏里的异常代码（如 0x0000001E）与点名文件定位驱动。',
      '卸载最近安装的驱动、外设工具与系统优化软件。',
      '执行 sfc /scannow 与 DISM 修复系统文件。',
      '更新主板芯片组与显卡驱动到官方版本。'
    ]
  },
  {
    code: 'UNMOUNTABLE_BOOT_VOLUME',
    name: '启动卷无法挂载',
    severity: '致命',
    cause: '系统无法挂载启动卷，常见于文件系统损坏、硬盘坏道或引导配置损坏。',
    fix: [
      '用 WinRE 执行 chkdsk C: /f /r 修复启动卷。',
      '执行 bootrec /fixmbr、/fixboot、/rebuildbcd 重建引导。',
      '检查硬盘健康度，出现坏道立即备份并换盘。',
      '确认 BIOS 的 SATA 模式与安装时一致。'
    ]
  },
  {
    code: 'CLOCK_WATCHDOG_TIMEOUT',
    name: '时钟看门狗超时',
    severity: '致命',
    cause: '某个 CPU 核心在规定时间内没有响应时钟中断，常与超频、供电不稳、BIOS 过旧或 CPU 故障有关。',
    fix: [
      '恢复 BIOS 默认设置，关闭超频、降压与节能选项。',
      '更新主板 BIOS 与芯片组驱动，改善 CPU 供电散热。',
      '检查电源是否老化、8pin 供电是否插紧。',
      '若默认频率下仍复现，考虑 CPU 或主板故障送修。'
    ]
  },
  {
    code: 'PFN_LIST_CORRUPT',
    name: '页帧号列表损坏',
    severity: '致命',
    cause: '内存页帧号列表被破坏，几乎都是内存条故障或驱动错误释放内存所致。',
    fix: [
      '优先运行 MemTest86 排查内存，逐条替换测试。',
      '关闭内存超频，恢复默认频率与电压。',
      '卸载最近安装的驱动与内核级软件。',
      '执行 sfc /scannow 排除系统文件损坏。'
    ]
  },
  {
    code: '0xC000021A',
    name: '用户模式子系统故障',
    severity: '致命',
    cause: 'Winlogon 或 CSRSS 等用户模式关键子系统崩溃，常见于系统文件被替换、更新失败或驱动冲突。',
    fix: [
      '用 WinRE 执行 sfc /scannow 与 DISM 修复系统文件。',
      '卸载最近的质量更新，或进入安全模式回滚。',
      '检查是否安装了替换系统文件的第三方主题/美化工具。',
      '仍无法启动则使用系统还原或重置此电脑。'
    ]
  },
  {
    code: '0xC000000F',
    name: '引导配置数据错误',
    severity: '致命',
    cause: 'Windows 启动管理器读不到 BCD 引导配置，常见于引导分区损坏或系统盘被改动。',
    fix: [
      '用安装 U 盘进入 WinRE，执行 bootrec /rebuildbcd。',
      '依次执行 bootrec /fixmbr 与 bootrec /fixboot。',
      '用 diskpart 确认 EFI 分区存在且已分配盘符。',
      '必要时用 bcdboot C:\\Windows /s S: /f UEFI 重建引导文件。'
    ]
  },
  {
    code: 'STOP_0x0000007B',
    name: 'INACCESSIBLE_BOOT_DEVICE 旧编号',
    severity: '致命',
    cause: '经典的 0x7B，启动设备不可访问，多因 SATA/RAID 模式变更或存储驱动缺失。',
    fix: [
      '进 BIOS 把 SATA 模式改回安装系统时的设置（通常 AHCI）。',
      '若从 IDE 改到 AHCI，需先在注册表启用 msahci 服务再改。',
      '检查硬盘线与电源线，确认系统盘被识别。',
      '用 WinRE 修复引导并检查磁盘错误。'
    ]
  },
  {
    code: 'SYSTEM_THREAD_EXCEPTION_NOT_HANDLED',
    name: '系统线程异常未处理',
    severity: '严重',
    cause: '系统线程抛出异常且无人处理，错误码常指向驱动（如 0x1000007E 与显卡/网卡驱动相关）。',
    fix: [
      '记录蓝屏上的异常代码与点名 .sys，据此卸载对应驱动。',
      '用 DDU 重装显卡驱动，更新网卡与芯片组驱动。',
      '执行 sfc /scannow 与 chkdsk 排除系统与磁盘问题。',
      '卸载最近安装的杀毒、虚拟化与系统优化软件。'
    ]
  },
  {
    code: 'HAL_INITIALIZATION_FAILED',
    name: '硬件抽象层初始化失败',
    severity: '致命',
    cause: 'HAL 在启动早期初始化失败，常见于 BIOS 设置错误、CPU/主板不兼容或系统文件损坏。',
    fix: [
      '恢复 BIOS 默认设置，关闭超频与不稳定的节能选项。',
      '确认 CPU 与主板型号兼容，BIOS 版本支持该 CPU。',
      '用 WinRE 执行 sfc /scannow 与启动修复。',
      '检查内存是否插在主板推荐插槽，逐条测试。'
    ]
  },
  {
    code: 'REGISTRY_ERROR',
    name: '注册表错误',
    severity: '致命',
    cause: '注册表配置单元损坏或无法读取，常见于硬盘坏道、突然断电或注册表被错误清理。',
    fix: [
      '用 WinRE 执行 chkdsk /f /r 修复磁盘错误。',
      '尝试从 C:\\Windows\\System32\\config\\RegBack 恢复注册表备份。',
      '停止使用来路不明的注册表清理工具。',
      '检查硬盘 SMART 健康度，坏道严重时备份换盘。'
    ]
  },
  {
    code: 'BOOTMGR_IMAGE_INVALID',
    name: '启动管理器映像无效',
    severity: '严重',
    cause: 'BOOTMGR 或其配置损坏，系统无法进入引导阶段，多由引导分区被改或更新中断导致。',
    fix: [
      '用安装 U 盘进入 WinRE，选择「启动修复」。',
      '手动执行 bootrec /rebuildbcd 与 bcdboot 重建引导。',
      '用 diskpart 检查 EFI/系统保留分区是否完整。',
      '确认 BIOS 启动顺序指向正确的系统盘。'
    ]
  },
  {
    code: 'BAD_SYSTEM_CONFIG_INFO',
    name: '系统配置信息损坏',
    severity: '致命',
    cause: '注册表的 SYSTEM 配置单元损坏或缺失，常因断电、磁盘错误或错误的系统调整导致。',
    fix: [
      '用 WinRE 尝试「启动修复」与系统还原。',
      '从 RegBack 目录恢复 SYSTEM 配置单元。',
      '执行 chkdsk /f /r 排除磁盘坏道。',
      '确认内存无故障后，再考虑重置系统。'
    ]
  },
  {
    code: 'STORAGE_DEVICE_TIMEOUT',
    name: '存储设备超时',
    severity: '严重',
    cause: '存储设备在规定时间内没有响应，常见于硬盘/SSD 掉线、固件 bug 或连接线松动。',
    fix: [
      '检查并更换 SATA 数据线与电源线，换个接口重插。',
      '更新 SSD 固件与主板存储驱动。',
      '查看 SMART 健康度与事件日志里的磁盘超时记录。',
      '避免使用劣质硬盘盒或延长线。'
    ]
  },
  {
    code: 'DRIVER_POWER_STATE_FAILURE',
    name: '驱动电源状态失败',
    severity: '严重',
    cause: '驱动无法完成睡眠/唤醒时的电源状态切换，常见于网卡、显卡与 USB 设备驱动。',
    fix: [
      '在设备管理器里取消网卡与 USB 集线器的「允许计算机关闭此设备以节约电源」。',
      '更新网卡、显卡与芯片组驱动到官方版本。',
      '关闭快速启动与混合睡眠再测试。',
      '拔掉不必要的外接 USB 设备排查冲突。'
    ]
  },
  {
    code: 'KERNEL_DATA_INPAGE_ERROR',
    name: '内核数据换页错误',
    severity: '致命',
    cause: '无法从页面文件读回内核数据，多由硬盘坏道、内存故障或页面文件损坏引起。',
    fix: [
      '执行 chkdsk /f /r 修复磁盘错误与坏道。',
      '运行内存诊断排查内存故障。',
      '重建页面文件（先关闭再交给系统管理）。',
      '查看 SMART 健康度，硬盘老化就尽快备份换盘。'
    ]
  },
  {
    code: 'MACHINE_CHECK_EXCEPTION',
    name: '机器检查异常',
    severity: '致命',
    cause: 'CPU 报告了硬件级错误（缓存、总线、内存控制器），常与超频、供电不稳或硬件老化有关。',
    fix: [
      '恢复 BIOS 默认设置，彻底关闭超频与降压。',
      '检查 CPU 散热与供电，清理灰尘、重涂硅脂。',
      '更新主板 BIOS 与芯片组驱动。',
      '逐条测试内存；若仍复现，考虑 CPU/主板硬件故障。'
    ]
  },
  {
    code: 'QUOTA_UNDERFLOW',
    name: '配额计数下溢',
    severity: '一般',
    cause: 'NTFS 配额管理里某个用户的配额计数出现异常下溢，多与磁盘配额功能或文件系统损坏有关。',
    fix: [
      '执行 chkdsk /f 修复文件系统元数据。',
      '在磁盘属性里暂时关闭配额管理后重启，再重新启用。',
      '检查是否有程序异常大量创建/删除文件。',
      '更新系统补丁，排除已知的配额相关 bug。'
    ]
  }
]

const SEVERITIES = ['全部', '致命', '严重', '一般']

const keyword = ref('')
const severity = ref('全部')
const openCode = ref('') // 当前展开的卡片（按 code 唯一）

/** 搜索：匹配 code / name / cause，忽略大小写 */
const filtered = computed(() => {
  const kw = keyword.value.trim().toLowerCase()
  return DB.filter((item) => {
    if (severity.value !== '全部' && item.severity !== severity.value) return false
    if (!kw) return true
    return (
      item.code.toLowerCase().includes(kw) ||
      item.name.toLowerCase().includes(kw) ||
      item.cause.toLowerCase().includes(kw)
    )
  })
})

const fatalCount = computed(() => DB.filter((d) => d.severity === '致命').length)

function toggle(code) {
  openCode.value = openCode.value === code ? '' : code
}

/** 严重程度 → 徽标配色：致命用危险色，严重用主题橙，一般保持默认 */
function badgeStyle(sev) {
  if (sev === '致命') {
    return { color: 'var(--danger, #E53935)', borderColor: 'var(--danger, #E53935)' }
  }
  if (sev === '严重') {
    return { color: 'var(--accent)', borderColor: 'var(--accent)' }
  }
  return {}
}

const TIPS = [
  {
    title: '停止代码写在哪',
    text: '蓝屏页面最下方会有一行「STOP CODE:」或「停止代码」，例如 IRQL_NOT_LESS_OR_EQUAL，括号里通常还带参数（0x…）。拍下整屏再查更准。'
  },
  {
    title: 'QR 码是干什么的',
    text: '蓝屏右下角的二维码只是微软官方的故障排查入口，扫码会跳到通用帮助页，不包含你这台机器的具体原因，别指望它直接给出答案。'
  },
  {
    title: 'dump 文件放在哪',
    text: '小型内存转储默认在 C:\\Windows\\Minidump（扩展名 .dmp），完整转储在 C:\\Windows\\MEMORY.DMP。用 BlueScreenView 或 WinDbg 打开能看到出问题的驱动名。'
  },
  {
    title: '怎么查最近装的驱动',
    text: '设备管理器里按「驱动程序日期」排序，或运行 msinfo32 看「已安装的驱动程序」；也可以用 pnputil /enum-drivers 列出全部第三方驱动包。'
  },
  {
    title: '什么时候该怀疑硬件',
    text: '同一代码反复出现、伴随花屏/断电/异响，或 WHEA_UNCORRECTABLE_ERROR、MACHINE_CHECK_EXCEPTION 这类硬件错误码出现时，优先查内存、硬盘、电源与散热。'
  }
]
</script>

<template>
  <Page title="蓝屏分析" sub="常见停止代码速查：原因、修复步骤与读蓝屏的方法">
    <div class="card">
      <div class="row-wrap">
        <input
          v-model="keyword"
          class="input grow"
          type="search"
          placeholder="输入停止代码、名称或原因关键词，如 IRQL / 内存 / 显卡"
        />
        <div class="segmented">
          <button
            v-for="s in SEVERITIES"
            :key="s"
            :class="{ active: s === severity }"
            @click="severity = s"
          >
            {{ s }}
          </button>
        </div>
      </div>
      <div class="row" style="margin-top: 8px">
        <span class="muted">
          共 {{ DB.length }} 条知识，其中致命 {{ fatalCount }} 条；当前筛选出 {{ filtered.length }} 条
        </span>
        <span class="spacer"></span>
        <button v-if="keyword || severity !== '全部'" class="btn btn-sm" @click="keyword = ''; severity = '全部'">
          清除筛选
        </button>
      </div>
    </div>

    <!-- 结果列表 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">📚 停止代码速查</div>
      <div v-if="!filtered.length" class="empty">
        <span class="big">🔍</span>
        没有匹配的停止代码，换个关键词或把严重程度切回「全部」
      </div>
      <div v-else class="bs-list">
        <div
          v-for="item in filtered"
          :key="item.code"
          class="bs-item"
          :class="{ open: openCode === item.code }"
        >
          <button class="bs-head" @click="toggle(item.code)">
            <span class="bs-code mono">{{ item.code }}</span>
            <span class="bs-name">{{ item.name }}</span>
            <span class="badge" :style="badgeStyle(item.severity)">{{ item.severity }}</span>
            <span class="spacer"></span>
            <span class="bs-arrow">{{ openCode === item.code ? '▾' : '▸' }}</span>
          </button>
          <div v-if="openCode === item.code" class="bs-body">
            <div class="bs-cause">
              <span class="bs-label">可能原因</span>
              <p>{{ item.cause }}</p>
            </div>
            <div class="bs-fix">
              <span class="bs-label">修复步骤</span>
              <ol>
                <li v-for="(step, i) in item.fix" :key="i">{{ step }}</li>
              </ol>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 教学卡片 -->
    <div class="card" style="margin-top: 14px">
      <div class="card-title">🧭 读蓝屏的 5 个要点</div>
      <div class="tips-grid">
        <div v-for="(t, i) in TIPS" :key="t.title" class="tip">
          <div class="tip-no mono">{{ i + 1 }}</div>
          <div class="tip-title">{{ t.title }}</div>
          <p class="tip-text muted">{{ t.text }}</p>
        </div>
      </div>
    </div>

    <p class="foot muted">
      本页是离线知识库参考，只帮助理解停止代码的含义与常见排查方向，不做实际系统诊断。
      反复蓝屏且涉及硬件错误码时，请及时备份数据并找专业维修检测。
    </p>
  </Page>
</template>

<style scoped>
.bs-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.bs-item {
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
  background: var(--card-2);
  overflow: hidden;
}
.bs-item.open {
  border-color: var(--accent);
}
.bs-head {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 9px 12px;
  border: none;
  background: transparent;
  text-align: left;
  cursor: pointer;
  color: var(--text);
  font-size: inherit;
}
.bs-head:hover {
  background: var(--hover-bg);
}
.bs-code {
  color: var(--accent);
  font-weight: 600;
  font-size: 0.95em;
  word-break: break-all;
}
.bs-name {
  color: var(--text-2);
  font-size: 0.9em;
}
.bs-arrow {
  color: var(--text-dim);
  font-size: 0.9em;
}
.bs-body {
  padding: 2px 12px 12px;
  border-top: 1px dashed var(--border-soft);
}
.bs-label {
  display: block;
  font-size: 0.82em;
  color: var(--text-dim);
  margin: 10px 0 4px;
  letter-spacing: 0.04em;
}
.bs-cause p {
  margin: 0;
  line-height: 1.6;
  color: var(--text-2);
}
.bs-fix ol {
  margin: 0;
  padding-left: 20px;
  line-height: 1.75;
  color: var(--text-2);
}
.bs-fix li::marker {
  color: var(--accent);
  font-weight: 600;
}
.tips-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  gap: 10px;
}
.tip {
  position: relative;
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-input);
  background: var(--bg-alt);
  padding: 12px 12px 12px 14px;
}
.tip-no {
  position: absolute;
  top: 10px;
  right: 12px;
  font-size: 1.4em;
  font-weight: 700;
  color: var(--accent);
  opacity: 0.35;
}
.tip-title {
  font-weight: 600;
  margin-bottom: 6px;
  padding-right: 26px;
}
.tip-text {
  margin: 0;
  font-size: 0.88em;
  line-height: 1.65;
}
.foot {
  font-size: 0.85em;
  line-height: 1.6;
  margin: 14px 2px 0;
}
</style>
