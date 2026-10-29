# V05 身份基金资料与只读对账验收

2026-09-09；基线f3c0834；MC-05/08/12 V05、MC-13；ADR-064。本资料闭环已完成，完整V05/V00–V10未关闭。

## 用户流程与所有权

五平台南方/建信/华安/景顺长城/广发以只读disabled占位显示，首次读取不写profile/binding；明确确认才追加本地配置版本。绑定精确profile_id/owner/platform，本地账户引用由身份/平台派生为不透明ID，界面不显示账号引用。configured、enabled与connected/verified分开；后两项始终false。

本地合成JSON至多16KiB，原文、SHA、解析结果/问题和profile版本组成不可变文件收据。归档需本地权限声明及当前enabled/ImportFile配置；重复原文同profile返回同文件。未确认文件不参与对账；解析失败原文仍保留。预览→取消或复选确认→既有FundStatementSnapshot及不可变确认收据在同一事务写入；预览5分钟过期、锁定/身份切换/配置变化后拒绝旧确认。估算、范围、币种、份额、净值日期、披露日期、估值截止和来源均可见，外部未验证。

fund_platform_profiles、fund_statement_snapshots、fund_orders/fund_position_projection及fund_reconciliation仍是唯一领域所有者；增加纯读inspect/source_prefix复用原算法，不生成或更新对账缓存。历史收据冻结当时profile/statement/订单/confirmation前缀和报告，后续事实不改写；当前读与当时收据分别展示。净值仅为来源声明，未自动发布fund_nav官方观测；fund_overlap穿透未扩展。

本轮不提供基金订单UI：当前身份账本缺基金证券/现金生命周期完整闭环。无独立已确认订单时unknown，绝不从对账单制造订单、现金或调账，也不把估算当matched。

## 迁移、审计和隔离

身份catalog16–19追加既有profile/order/statement表及身份文件/绑定/收据表，历史SQL不变。旧库审计缺新模块时不建表，正常显式打开再迁移。恢复及ActiveControl事实指纹包含新事实，无基金事实时保持此前指纹。恢复只读允许查看配置/文件/当时收据/当前比较，拒绝配置、归档、预览确认。工程库及实际账户/API/凭据/CSV/网络不接入。

## 定向验证

- 身份存储合同8项通过，新增基金合同验证默认占位与profile/binding/文件0行、授权、原文幂等、未确认不参与、取消等价无确认、估算Unknown、解析失败保留、配置变更拒绝旧文件确认、冲突后当时收据不变、备份/独立重开一致。
- 合成测试显式注入独立已确认订单，验证当前Unknown→matched、旧收据因冻结订单前缀仍Unknown；另一截止份额差异为difference。此注入仅在隔离测试中，不是用户文件归档流程。最后订单/确认各1为测试主动播入，现金0，未创建对账缓存表。
- 收据写入故障注入：在隔离库用拒绝收据INSERT的测试触发器，确认失败后statement与receipt均0；移除该精确测试触发器后重试成功。单项复跑通过。
- 既有profile1、statement6、reconciliation7项通过；包括matched/difference/估算Unknown、缓存、来源冲突/权限/精确证据等原合同。
- native23项通过，新增基金预览取消、明确确认、锁定清理、readonly配置/归档/预览/确认拒绝；身份访问沿用既有绑定门禁。
- TypeScript/前端构建/Windows EXE通过；当前Bible清单53文件SHA一致；git diff --check通过。

## 真实Windows合成验收

固定EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`。首轮完整流程SHA-256为`f9638e5ae4255a0245dd35c1da4c4270399d0fd2e756cff882fe8a1efddcba67`；最终提交后复建重新链接，当前SHA为`c9af77bdfd620088c3b739ec1a9ef5b775ec395be9298089c4a38141abc6c246`。最终程序另行真实启动验证全部基金视图/历史逐字段一致、UI估算Unknown、独立恢复只读及返回原主，见final-replay.json/log。未把首轮截图称为最终二进制的截图。

真实WebView2中读取五平台默认disabled→明确配置南方本地导入→选择statement.json归档→取消预览不确认→复选明确确认。合成SYNFUND/CNY/10份/净值2显示unknown:projection_not_ready；invalid.json保留解析问题，estimated.json确认后仍unknown:estimated_snapshot。界面保留原文入口、SHA、范围、日期和当时/当前对账指纹，不宣称官方来源已验证。

原生重启、备份选包/独立码确认恢复后，平台/原文/解析/历史收据/当前比较逐字段一致。恢复只读UI无配置/确认入口，四类原生写请求全部拒绝；返回原主库后现金1093/799/6995和交易2/1/1不变。五平台中只有显式配置的南方enabled，其余仍disabled。保留合成原文、备份和新恢复目录，本轮服务与EXE已关闭，17365/9349监听0。

证据位于`.runtime/validation/identity-funds/`：result.json、confirmed-unknown.png、estimated-unknown.png、ui-run.log、storage.log、atomic.log、native-test.log、frontend.log、build.log、bible.json、final-replay.json/log及final-binding.json。两个截图已目视核对关键内容，未宣称视觉设计基线验收。

## 已知限制与回退

真实平台、真实基金确认记录、真实NAV源、跨端及订单现金生命周期均未验收；当前UI的matched/difference真实数据路径依赖未来独立订单接入，本轮Windows合成用户流程只证明诚实Unknown。测试日志有SQLCipher VirtualLock资源警告，测试通过；构建仅链接器提示。context_gate因全局codex_thread_token_audit.py缺失未完成，未修改全局工具。

回退依赖Git、EXE SHA与对应加密备份；不得用旧程序直接写catalog19库或删除新事实。若需旧版本，使用相应旧备份在独立工作区审阅，正式主库切换仍按明确确认流程。设置功能审阅已同步本轮入口建议，不新增常驻导航。
