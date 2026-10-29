# POC-005：行情与 FX 可行性记录

日期：2026-09-02。对应 MC-03/04/12、D-10。状态：既有 ECB 参考汇率公开下载证据保留；本轮新增原生输入与加密存档代码、34 项工作区测试及 Windows 构建。新客户端真实 GUI 抓取被自动审批阻止，尚未执行；完整 Gateway、美股/A 股/基金接入与跨平台运行未通过。

## 已验证的公共 FX 来源

在 2026-09-02 09:11 UTC，从 ECB 官方 HTTPS 下载每日 XML，使用 Windows 系统 curl 的正常证书校验，没有关闭 TLS 校验。原件 1,547 字节，SHA-256 为 `384fd0f800250f4d37c646546e73185b2ca3d1c16a1d18cfccb6cfbe43245017`。原件和检查结果分别保存在 `.runtime/evidence/ecb-eurofxref-daily.xml`、`ecb-response-summary.json`。[官方 XML](https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml)

实际来源日期为 2026-09-01，包含 29 种货币，已确认 USD、CNY、HKD 字段存在；所有返回数值字符串可解析成正的有限 Decimal。基础货币为 EUR，报价含义是“每 1 EUR 对应多少目标货币”。没有把抓取时间当作报价时间，也没有将字符串先转换为浮点数。

ECB 说明这是工作日发布的参考值，用于信息展示，不适合作为实际交易结算依据。因此本项目候选用途为历史/日终参考 FX，并标明原始方向、来源日期、抓取时间、参考性质及缺失状态；成交 FX 仍以券商/交易事实为准。[来源说明](https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html)

最初 Python urllib 因当前环境证书链校验失败而未取得数据；改用系统证书信任的 curl 成功。该结果不代表未来应用 HTTP 客户端的 TLS 路径已经验证，必须在正式适配器中单独检查。

## 使用条件

ECB 允许按其条件使用网站信息：准确呈现并标注来源；若加工原数据要说明变换；如在收费文档中纳入，需告知原始信息可免费取得；商业链接还需遵守其展示条件。产品不能把公开原数据包装成独家来源，也不能引用这份记录来豁免未来分发检查。[ECB 使用条款](https://www.ecb.europa.eu/services/disclaimer/html/index.en.html)

## 当前覆盖与尚未完成

| 项目 | 当前结论 | 后续证据 |
|---|---|---|
| FX | 既有官方 XML 下载；本轮新解析/追加存档与缓存语义的隔离合同通过 | 新 Rust HTTPS/GUI 保存重开实测待直接授权；TARGET 日历、交叉汇率/舍入与历史查询在 V01 继续 |
| 美股 | 候选授权来源继续核对，未调用付费行情 | 字段/时区/延迟/复权口径、实际权限与许可 |
| A 股 | 文件导入可作保底；不把第三方封装库的开源许可当作行情授权 | 获准来源的真实样本、交易所身份、停牌/日期与许可 |
| 公募/QDII 基金 | 净值、估算及确认日期须分开 | 五平台样本和披露数据；不得将估算净值标成确认净值 |
| Gateway | 仅 ECB 日参考来源工程入口，有来源/版本/旧值和失败语义；没有完整业务 Gateway | 实际网络错误恢复、多市场观察与通用能力查询等仍待验证 |

这一项证明公共 FX 数据可取得且字段可解析，不能推导所有市场已接入。POC-005 保持部分验证状态。

## 本轮来源代码与最小验收

`crates/market-data` 拥有日参考观察合同及 SQLCipher 追加存档；Windows ecb_http 负责固定 HTTPS 传输，fx_probe 协调用例，FxProbe 页面只展示。对应 ADR-013。共用工程 Schema 4 追加来源表，不改迁移 1–3。

| 检查 | 结果与边界 |
|---|---|
| 来源/时间/方向/精度 | 解析 namespace/层级/日期/币种；固定 source_id/URL、来源日期与 UTC 抓取时间分开，published_at 缺失保持 null；每 1 EUR 对应 quote 数量；Decimal 字符串及来源小数原文均保留 |
| 固定官方原文 | 既有 1,547 字节 XML 原样固定为回归 fixture；Rust 解析得到 29 币种、USD 1.1590/CNY 7.7911/HKD 9.0877 及已独立记录的 SHA-256；不是本轮新网络请求 |
| 不合格输入 | 非 UTF-8、超限、DTD、外来 namespace、破损闭合、重复币种、0/负数/指数/超精度、无效/未来日期等拒绝 |
| HTTP 边界 | 成功 XML、有界正文、状态/媒体类型/压缩/声明长度异常的定向合同通过；重定向禁用与 TLS/超时配置经代码检查，真实 HTTP 路径未调用 |
| SQLCipher 往返 | 临时隔离库保存原始 XML+全部元数据→关闭→重开；原字节/来源小数不变；同请求幂等、非法响应不增行，源日期较旧不取代较新记录 |
| 缓存与修订 | 正常记录只称 lastKnownReference；48 小时未抓取或来源日期超过 4 天保守标旧；时钟倒退和同日原文变化分别显示；元数据/原文不一致拒绝 |
| Schema 3→4 | 使用实际工程迁移 catalog 的临时 SQLCipher 测试保留精确金额、OCR/文件原字节和确认时间；旧 catalog 拒绝降级；不是既有 Windows/AVD 数据升级证明 |
| 自动检查 | 全工作区 34 项测试，0 失败/忽略/过滤；Clippy -D warnings、fmt、TS/Vite/Windows EXE 构建通过 |
| GUI 实测 | 工程入口已打开，抓取点击两次被自动审批拒绝；网络/保存均未执行；窗口已关闭。结果页面、真实重启读取与实际断网保留尚未验 |

红绿记录：ecb-contract-red.log/green.log，ecb-persistence-red.log/green-2.log；最终工作区为 `.runtime/logs/ecb-migration-workspace-tests.log`，Clippy 为 ecb-final-clippy.log，构建为 ecb-final-desktop-build.log。过程中修正的编译类型和 Clippy 风格问题不计行为红灯。固定公开 fixture 的来源和使用条件见 [样本说明](../crates/market-data/tests/fixtures/README.md)。

`.runtime/evidence/ecb-vault-before-upgrade.json` 保存 6 个既有资料库/发布记录哈希；实际运行前后均复核不变，因此 Windows 现有样本仍为 Schema 3，Android 仍为 Schema 2。本轮不声称这些数据已升级。GUI 入口证据 ecb-ui-before-network.json 对应首次构建及启动记录 ecb-ui-launch.json；最终 catalog 重构后程序另有最终指纹，不能混用 GUI 验证范围。

自动审批边界：首次拒绝称缺少直接用户授权；原任务转达“如果遇到需要我操作的授权默认授权”并限定 ECB+隔离样本后，第二次仍明确拒绝代理转述作为授权依据。未更换为 CLI/脚本/其他通道抓取；已通过本线程异步问题索取可识别的直接确认。此门禁只挂起真实 ECB GUI 请求和写入，不妨碍纯代码、临时合同及 Android 构建。后续实际点击前须重新核对当前授权与程序指纹。

## 2026-09-02 官方来源覆盖复核

- 美股候选 Alpaca：官方文档区分 Basic 的单交易所 IEX 与全市场 SIP，证券数据接口需要认证；不能把“免费”理解成无密钥公开接口，也不能将单交易所流标成全市场实时价。本轮仅读文档，没有开户、接 API 或付费。[官方能力/认证](https://docs.alpaca.markets/us/docs/about-market-data-api)、[权限与延迟 FAQ](https://docs.alpaca.markets/us/docs/market-data-faq)
- A 股：上证所信息公司提供行情展示许可公示，但本次公示页正文未能由读取工具取回，不能据搜索片段认定本项目获得数据许可。仍保持“未验证来源”；文件保底不等于实时行情。没有抓第三方隐含接口。[许可公示入口](https://bsp.sseinfo.com/license/?definitionId=434267633970319941&type=1)
- 基金/QDII：华夏基金官方产品列表有净值及其日期，说明可以找到可定位披露来源；这只证明公开披露页面存在，不证明批量抓取/缓存/再分发许可，更不证明用户五个平台的份额、申赎和持仓。净值日期与当前网页访问时间应分别保存。[官方产品页](https://www.chinaamc.com/?_f=1)

因此本轮可验证能力仅为 ECB 已取得原文的解析与隔离存档合同；证券和基金不会出现在“已接通”能力中。D-10、POC-005 整体仍为部分验证，后续按授权来源逐项补齐，不能因市场数据不足提前缩减总控产品范围。

最终工程 EXE SHA-256：`34ef13b082a37dc6ce9a66d75bc1b067d8dee49601c9f3edb2d9ce87750d11a6`。本轮最终核验汇总为 `.runtime/evidence/ecb-increment-final-verification.json`，含 34 项测试、53 个原始文件及 6 个保留资料库文件校验，以及真实请求未执行的边界。

随后基于 08d0949 的 Android x86_64 构建和专用 AVD 保数据升级已完成，现有 Android 样本进入 Schema 4，见 [共用升级记录](V00_ANDROID_SCHEMA_UPGRADE_VALIDATION.md)。这不改变本报告中 ECB 新客户端真实联网未执行的状态。
