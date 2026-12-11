# Android 隔离 AVD 生命周期与资料保真

唯一职责：防止平台验收关闭/重启 AVD 时把旧虚拟机快照当当前业务资料。业务、加密、恢复及主设备门禁仍归完整总控与父级契约。

## 启动及资源切换

复用现有 AVD 前先核对真实进程参数、命名、serial、ini、userdata及磁盘映射；只看同名 ini 不证明本次实际启动状态一致。保存必要字段的小收据，不输出凭据或读取整份会话日志；聊天工具响应先计数并提取相关命令。

本项目手机验收默认沿原无快照启动策略：同一 `NanfengZhitou_Fold_API35` / `emulator-5580` / `D:/CodexBuildCache/nanfeng-zhitou-avd`，显式 `-no-snapshot-load -no-snapshot-save`，不得省略后回到默认 Quick Boot。若平台或命名改变，先从实际交接核对；本条不授权新建、wipe、目录迁移或更换系统镜像。

资源不足时允许锁定并正常关闭本人独占、已核对的隔离 AVD，释放提交余量；先确认没有未决确认/系统文件操作或未单独保管的恢复材料，保留完整业务/偏好/普通资料/AI引用的实际基线。只关闭该 AVD，不宽匹配 kill，不停止别人的应用；不得通过增大分页或降低未经测量的门槛启动构建。

重启后正常系统 PIN 解锁；以 RUNNING_UNLOCKED 与已解析的实际 Launcher 为依据，随后只启动一次。确认本 App PID/socket准备好后再正常 UI 输入。CE锁定时Activity不可解析、sdcard不可用和刚启动socket未就绪分别属于平台/夹具状态，不能靠重复安装、重启、PIN或金融命令消除。

## macOS 单轮测试自动退出

新启动的自动化验收使用 [android_qa_session.py](../scripts/android_qa_session.py) 在同一个会话内运行启动、同步测试和退出。该入口沿用 macOS 只读启动模式，单轮测试产生的模拟器改动在退出后舍弃，原 AVD 磁盘保持原状。启动时禁用旧快照读写，并等待验收命令结束后退出本轮启动的模拟器。测试失败、启动超时及收到中断信号时也执行清理。已被占用的端口直接退出，原会话继续运行。需要跨批次共用同一台模拟器时，把各批次放到同一个同步脚本，等待子任务全部返回后再退出。

```sh
python3 scripts/android_qa_session.py --avd NanfengZhitouNavQA_20261101 --port 5600 -- \
  sh -c '"$NANFENG_QA_ADB" -s "$ANDROID_SERIAL" shell getprop sys.boot_completed'
```

实际验收把例子中的只读检查换成测试脚本，ADB 命令统一显式使用本轮的 `ANDROID_SERIAL`。依赖真实用户确认或分多轮人工操作的已启动模拟器，需要等本轮操作和取证完成，由所有者确认 AVD 名称、目标序列号及进程归属后正常退出。

## 资料和恢复点

重开后核实际包/完整身份user-device-key-root及各独立owner状态。金融、普通公开资料、身份偏好、AI设置、系统凭据与WebView localStorage分开；金融查询投影的允许差异不能覆盖其他owner真实变化，不能用新零状态替换旧基线。

Quick Boot 的RAM、纹理、snapshot元数据与各磁盘内部snapshot可能具有不同时间；console列出的一个时间不能证明完整可恢复状态。禁止默认加载旧snapshot，不以“同userdata/no wipe”冒称数据保持。已有故障镜像只做只读检查，若文件锁拒绝先停止探测；必要时正常锁定/关闭本人AVD再读元数据。不得强解锁、修复、转换、commit/amend或apply快照；跨级救援止于有证据的可审阅方案。

恢复优先受保护的原始材料→新隔离目录→版本/身份/内容/Raw/冻结审计→只读审阅。不得直接改当前DB、重发旧问题/观察/金融confirm、重建revision来补绿；不复制活SQLite/WAL或整套缓存。缺完整恢复点只阻相应状态层，安全代码/合同工作可继续，完整总控保持。

## 验收

保留构建输入、实际包、操作前后、原始失败和保真差异；成功启动或单测不代表资料保真。2026-10-07实际旧快照回退现场和收据只维护在当前手机交接，不在此重复动态结果。本策略回滚依Git或本次保留的AGENTS小快照，不能回滚业务数据来回滚文档。
