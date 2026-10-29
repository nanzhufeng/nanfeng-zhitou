# G04 会议版本与原期间归档闭环

2026-10-01，唯一接续01a0f30b，MC-00/03/04/12/13，Journal负责。原主线01a08ba0、上一接续01a0f2e7、本聊天实际模型均只读SQLite回核为gpt-6.1-sol/medium。同checkout保留原667项WIP，单主代理、源码apply_patch。受保护Release129372保持响应，不关闭或覆盖。

## 修复与定向证据

会议取消原历史核对只校验父状态与理由，恢复按原令牌取首条记录；新红灯证实错误计划/根链、多条同令牌记录和已知保存ID被替代会误解锁。现在取消核对原计划ID与原根链，恢复要求唯一原令牌且匹配已知保存ID。已获ID但历史暂缺继续保留输入并锁定，不以一次空读当作未写入；仅未获得ID且完整历史未见原令牌时保留输入返回重新预览。

`g04-meeting-lifecycle-receipt-red.log`最初因合成复盘夹具缺actions字段失败；修正夹具后的red2为3/7，四项业务红灯保留。`g04-meeting-known-id-missing-red.log`为已知ID暂缺的独立红灯。`g04-meeting-lifecycle-receipt-complete.log`最终11/11，覆盖正常修订/取消、错误原计划/根链/父状态、多匹配、ID替代、ID暂缺、无ID且未见记录保留输入重新预览，以及原恢复和公共四表单生命周期。Node2048MiB、串行；stderr空。

TypeScript `g04-meeting-lifecycle-ts.log` exit0。完整Debug `g04-meeting-lifecycle-debug-build.log` exit0，固定D缓存，SHA `362343ED96FDDAF2545819298C728D32D0AF90469E5882D8E49C5A4F8C888765`；构建前C/D约101.2/476.9GiB。既有链接器警告保留。后续功能审阅与卖后保护已进入完整Debug257C1419，见[G04卖后收据](G04_SELL_REPORT_VERSION_LIFECYCLE_20261001.md)；会议GUI事实保持绑定实际362343ED，当前产物已替换，不运行旧SHA。

## 正常原生主闭环

专项`NANFENG_NATIVE_G04_MEETING_LIFECYCLE_PROBE=1`，新模块`journal-meeting-lifecycle-native-probe.mjs`，全部通过正常表单和历史读取，不内部写库、不修改金融时钟。

`g04-meeting-lifecycle-native-complete.log`实际1/1、0skip、37.622秒，stderr0。原计划48ac121416dede22ad258762e09f8ba7→修订dd5c9605f4e547a3744434a12f28e0d3→本人取消→恢复31849a1caf1e1b396fbca0f17c632ea4。新计划候选不继承旧归档为已完成；原版本保留。

原八月自然月收益661b6c83d50af2be362c5966a3ab9645、本人复盘ffb669735b6d35f56deb768a4d59bc39；原归档38aae1ba76151037914a2c220f14fc70追加纠错2da221f2d01fd1971f1178648b1d9bf5。原归档1772字符保持，第二版1752字符；正常关闭与重登后所有计划状态链、取消记录及两份归档可见内容逐字一致。来源明确仍为`Missing August source-backed prices and cash history`，不冒充完整行情/真实金融资料。

首轮native.log31.792秒已走通修订/取消/恢复，默认日历跳最早未归档期，探针未用“从起始期间读取”而找不到旧期纠错按钮。第二轮native-final.log35.551秒已到旧期纠错，在异步预览挂载前读取空DOM。只补正常入口与预览就绪等待，不删来源断言或放宽历史计划纠错规则。失败日志全部保留，已绿主链不无理由重复运行。

## 范围与继续

这是隔离合成身份、当前Debug下的Journal版本链与恢复证据；不是真实业务、OS通知点击、全部表单或正式发布。G04/G12/G17/G21及G01–G24仍未整体放行。下一继续原来源支持的卖后报告保存/修订主闭环；缺真实资料/凭据暂跳，不以此绿灯结束。禁止connected*AndroidTest、主设备操作、真实数据或凭据变更、发布。普通Release129372/SHA4F78184B及旧G10根保留。
