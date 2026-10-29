# Android原本地诊断链

2026-10-06；MC-00/09/10/12/13/14/15/16/18。原LocalDiagnosticsPanel在正常About已提供检查和本人确认导出，但Android invoke_handler未注册两命令，实际App点击返回“本地自检未完成，请确认桌面运行环境后重试”。这是当前包正常入口红灯，不以组件替代。

唯一所有者保持local_diagnostics：共用有界白名单Journal、typed Report、临时目录探测/RAII清理、原子persist_noclobber输出，不另建日志库、外部服务或导出协议。Android探测仅复用android_identity原/health通道和实际已注册NativeTransport；Windows继续原本机服务探测和捆绑资源检查。platform是Report新增固定白名单字段；旧未带platform回执按Windows兼容，未知平台拒绝。

Android“身份原生通道齐备”不等于身份服务可达、本人认证或财务完整；Offline与未检查私人数据库保持。目标路径只在页面和本机导出回执出现，不进入文件正文。文件不含请求/响应、身份/账户/金额、源文件/数据库路径、凭据或原始错误，且不代表完整操作历史。无用户路径或自由正文输入；不自动导出、不上传。诊断不授权金融或后台动作。

实际源码层：正常Android首红灯、平台标签UI红灯；UI3（字段剥离/错误脱敏/本人导出确认/Offline/Android标签），原Native2（闭合代码有界Journal/临时文件清理），TypeScript与aarch64 Offline CheckOnly通过。当前最终APK/保数据覆盖/正常检查、取消0/明确导出1、内外屏/冷重开/实际文件字节及保真另按diagnostics收据验收。为同步功能审阅目录，首编译包先保留为候选，最终包沿固定缓存重新打包；不把首包当最终源码证据。

回滚仅本增量的平台适配与原入口说明；不改金融存储、身份授权、原件或旧诊断文件。平台实际事件只有已record的白名单，不能把未记录Android身份动作虚报为完整诊断覆盖。全部设置与完整总控剩余项保持。
