# Nuvora UI

`nuvora-ui` 提供与内容和后端无关的 Dioxus 组件。Reader 和 Studio 共用该库。用 `cargo xtask ui` 打开 Gallery 测试键盘、触屏、状态、尺寸和调色。

## 设计令牌

色彩由 `Theme::palette` 和 `Theme::css` 在 Rust 中映射到角色变量。基础 CSS 位于 `crates/ui/assets/tokens.css`，集中保存字体、间距、尺寸、圆角、阴影、动效、透明度、层级与移动断点。CSS 查询中使用与 `--nv-breakpoint-mobile` 同值的 48rem，因为普通自定义变量不能出现在媒体查询条件中。

HCT 基于 `material-colors`。Juniper、Fog、Heather、Clay、Dune 是种子预设。任意六位十六进制种子可选择 Vivid、Tinted、Soft 或 Monochrome。作者可设 Reader 默认的浅色、深色或跟随系统。阅读偏好与 Studio 外观分别本地持久化。静态 CSS 支持系统颜色，极小的初始化脚本在正文解析前应用已保存的偏好。代表性色彩搭配通过 WCAG AA 文本对比单元测试。

## 组件

| 能力 | 组件 |
| --- | --- |
| 操作和排版 | Button、IconButton、Text、Heading、Icon、Badge、Chip、Avatar |
| 表面和容器 | Card、Surface、GlassSurface、Divider、Scaffold、AppBar、Section |
| 表单和反馈 | TextField、TextArea、SearchField、Select、Checkbox、Radio、Switch、Slider、SegmentedControl、Progress、Skeleton、Spinner、Tooltip |
| 导航和列表 | Sidebar、NavigationRail、NavigationDock、TabBar、ListRow、ListGroup、SettingsGroup |
| 弹层和状态 | Dialog、AlertDialog、SnapSheet、BottomSheet、SideSheet、ContextMenu、DropdownMenu、Toast、Snackbar、EmptyState、ErrorState |

Button 的 Variant、Size、disabled 和 loading 控制语义与外观。Checkbox、Radio、TextArea、Select 保留原生键盘和表单行为。对话框通过一个平台适配调用原生 `showModal()`，由浏览器管理焦点和 Escape。支持时采用 `corner-shape: squircle`，旧 WebView 使用 border-radius。

GlassSurface 以 CSS 混色、模糊和高光建立层次。Solid panels、`prefers-reduced-transparency` 和缺少平台支持时使用不透明表面。动效遵循 `prefers-reduced-motion`。CSS 减少透明度的开关与系统设置独立于深浅色。

Reader 使用储存在系统的衬线字体、长文宽度和原生链接。Studio 采用持续可见的导航、就地操作状态及原生 Markdown 编辑控件。分栏布局按视口降为单列。

[参考设计与许可证](REFERENCE-AUDIT.md)
