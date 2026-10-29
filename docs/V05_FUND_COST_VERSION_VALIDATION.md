# V05 基金成本投影版本化验收

2026-09-09；基线7020407，范围提交1f3804d；MC-04/05/12/13，ADR-077。版本化成本修复本地闭环完成，完整V05未关闭。

## 计算与版本规则

project当前默认fund-moving-average-v2；project_version唯一接受v1/v2，其他字符串返回错误。v2全部赎回直接分摊剩余book_cost，不先求可能溢出的均价；部分赎回继续16位MidpointNearestEven平均成本×赎回份额，尾数留到最后一次赎回。v1公式、执行顺序及输入指纹常量保持原样。

Ready仍以projection.version为版本；Unknown/Blocked新增显式version，缺字段仅表示既有v1且序列化省略v1，v2非Ready必须写出v2。统一version()使调用方不猜测Ready；显式未知字符串在重放/读取时拒绝，不fallback。页面显示当前与历史算法版本，并显示已实现盈亏。

| 消费者 | 路由 |
|---|---|
| identity_funds旧Receipt | source_prefix按收据report.version映射v1/v2；校验原前缀和原字节 |
| identity_fund_orders旧Anchor | 按Anchor.report.version重放，对比原fingerprint |
| 旧Confirmation | 按其嵌入Result统一version()重放，包含非Ready版本语义 |
| 当前fund_order_view、新确认及提交校验 | 显式v2，旧/未知预览不机械降级 |
| 当前基金估值/对账 | reconciliation::source/inspect默认报告v2+投影v2 |
| 工程持仓缓存load/audit | 按缓存自身Result版本重放；refresh写v2 |
| 工程对账缓存load/audit | 按report.version映射报告与投影版本；refresh写v2 |

reconciliation-v1继续使用原报告/投影版本常量参与指纹，v2使用新常量。缓存审计canonical标识保持原样，不自动改写旧缓存。新增inspect_version提供显式历史只读重放；没有新schema或第二份金融事实。

## 红绿与兼容证据

- 红灯来自独立字面样例：申购1份成本0.5、再投2份成本0.5、全赎3份价值1。v1成本与已实现残留1e-16，原red.log及前轮cost-tail-red.log保留。v2份额/成本/已实现均0。
- 核心4/4：全赎修复；固定v1 Ready/Unknown/Blocked字节；部分赎回→全赎；均价不可表示时v2全赎成功而v1仍Numeric。部分剩余2份、成本0.6666666666666667、已实现0.1666666666666667；最终v2成本/已实现0，v1第二次全赎留下负1e-16。
- 修改核心前已由旧代码导出固定v1三状态JSON，1212字节，SHA-256 d2ecc3c16a43669a007925cef2ffd65fa943115763a7277f80506063da70aa63，位于crates/core/tests/fixtures/fund-position-v1.json。测试校验完整hash、旧JSON往返原字节及v1重放相等；不是用新序列化器临时生成旧期望。新v2三状态保留版本，显式future字符串拒绝。
- 存储34/34：持仓缓存4、独立进程1、对账缓存8、独立进程1、身份20。旧缓存三状态读取原字节、刷新v2、未知版本拒绝；对账缓存旧Ready/Unknown版本读取与当前新版本分开。身份新Unknown收据显式v2，重开/恢复保留。
- Native29/29、TypeScript、前端、固定EXE构建通过。权威core-final.log/storage-final.log/native-tests.log/build.log。独立rustc采集尝试因serde依赖版本不一致失败，随后使用原Cargo依赖在核心修改前完成基线采集；该失败不列为验证通过。

## Windows实际闭环

在替换固定EXE前，用旧EXE只读捕获6份基金资料与14条订单审阅事实，旧EXE SHA与基线JSON SHA见下文。新程序逐项对比旧文件、Receipt和所有订单事实，覆盖既有Anchor/Confirmation及旧非Ready收据。两个截图已目视检查。

Windows10项通过：旧v1基线保真；当前v2与旧确认v1同屏；新Unknown收据显式v2；非整除部分赎回；真实UI最终确认预览0份/0成本/0已实现；新Confirmation和Anchor为v2；当前资料估值/对账为v2；重启新旧历史一致；独立恢复一致且只读；普通现金及其他领域保真。

有意新增一个独立合成基金、来源声明和三笔订单及其独立确认（申购1取得3份，先赎回1份价值0.5，再赎回2份价值0.5）。订单审阅事实14→23，资料6→7；原基金及原历史保留。新声明最初的Unknown收据不随后续确认改写；其当前对账difference也不自动改成matched。三个普通账户现金1093/799/6995、成交8/1/1及FX/研究/估值/AI/监控/同步事实保持。

本轮只证明所列Windows合成路径和合同，不代表真实资金、真实平台或完整基金中心。源码新增测试及固定fixture，绑定文件数由492变为494。没有真实数据/API/外部服务/设备操作；仅既有回环身份服务。自有进程finally退出，9349/17365无监听。context_gate仍因全局审计脚本缺失失败；SQLCipher VirtualLock1453、链接器提示如实保留。

## 回退和余项

不将新v2数据盲目交给旧程序：旧读取器不能识别新增非Ready版本字段，也不能按v2重放；使用支持双版本的程序或独立变更前备份。旧v1收据展示原结果，包括原尾差，不静默重写。此轮已完成上一交接指定的成本版本化修复；V05转换、费用、撤单/失败、份额调整、真实来源、基金现金桥及资产去重仍未完成。

## 精确产物

固定EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`；SHA-256 `a32eeed34d890ff977888f8cfb67fc34c88501900f57f483d6d72109bbb32d22`。

源码 494 文件，manifest SHA-256 `e71dfbee6b50b952e6a12db12d6be644aa2841fd63b5e3d6027eb516582121e2`。QA：`.runtime/validation/identity-fund-cost-version/`；最终Git/交接绑定见final-binding.json。

旧EXE `18eb74fb553d0ab4f5ff219ed7bd39288bb3f431951f43145da09af395c96e1f`；旧JSON基线SHA-256 `a94914f4f934bf3bd5fe0f054e1938cdd09a5da078c6d254cfb751d4cdad0b89`。

基金 `COST_1788967715337`；声明 `dabe9625cc4ea5158ab1fa2fb08fbcae`；订单：`481a3da9a242f706e166c911ef6f28c3`, `b561bd1ca2f9b83d1dc1cde74bec67ae`, `b7bacf7db84788efc5fc71f98636e6eb`；恢复 `082503fc8c13370b895f931132d819a6`。
