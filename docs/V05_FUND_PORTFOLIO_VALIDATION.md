# V05 基金进入身份组合总览 v3 验收

2026-09-10；MC-01/04/05/12/13；ADR-081；范围提交 `4177c09e928aed0257bb712ac8a92851e40e1c80`。本报告完成明确账户范围的基金纳入增量，完整 V05 与总控仍未关闭。

## 实现与边界

`financial_summary` 继续唯一拥有身份组合总额和冻结。迁移30的不可变范围元数据只保存现金账户、精确 owner/account/catalog/fund 持仓组、锚点及审阅说明；用户预览、复选确认后选择范围。库存读取完整 canonical 声明，不依赖最近30份显示列表。同组多来源只投影一次，不同明确账户的同基金分别计入；旧逻辑槽不自动认领，不支持跨平台、跨代码或份额类别别名猜合并。当前与冻结报告展示范围版本及未覆盖资产。

FundAssetsV3 复用核心份额投影、唯一 NAV 精确乘法、现有现金/证券与 FX 所有者。冻结包含基金订单、确认、终止、声明、发布、结算前缀，与现金前缀和业务/知识截止共同重放。截止外未来事实排除；截止内待确认、缺结算、现金链接冲正、NAV 缺失/冲突/过期、估算或 FX 缺口均明确不完整。旧 v1/v2 可选字段缺省和指纹路径保留，旧冻结不使用当前基金视图补数。新写入口继续执行身份、只读和预览失效门禁。

## 最小充分验证

证据目录：`.runtime/validation/identity-fund-portfolio/`（本地忽略目录，保留原始证据）。

| 验证层 | 结果 | 证据 |
| --- | --- | --- |
| 核心契约 | 4通过 | core-green.log；NAV边界/零份额、显式知识截止与旧生命周期语义 |
| 身份存储契约 | 24通过 | storage-final.log |
| Native身份客户端 | 17通过，默认栈 | native-final.log；lib目标，非0测试bin目标 |
| TypeScript、前端构建 | 通过 | frontend.log |
| 固定Windows EXE构建 | 通过 | build.log、build-source.json |
| 实际Windows WebView2 | 6组通过 | result.json、ui-resume.log、两张截图 |

`crates/storage/tests/identity_workspace_contract.rs` 的 `explicit_fund_accounts_same_platform_same_fund_are_independent` 覆盖：A现金80+基金20=100、AB160+40=200；同组33份证据仍只计一次且超出最近30份的A仍可选择；取消无事实、重复选择拒绝；未来业务、晚到知识及终止的截止重放；截止内确认已知但结算未发布列具体订单和已知金额；同日期 NAV 冲突；人工所有者现金冲正使链接不完整，历史截止仍正确；旧v2及新v3冻结完整对象不变；只读拒写。缺失FX最小业务断言位于约4840行：从有效AB v3查询仅将报告币种改USD，无汇率时 `total.is_none()`；没有重复运行此断言。

隔离测试中的现金冲正使用既有人工现金再关联基金结算，以符合现金所有者权限。最初对结算工作流所建现金直接人工冲正的测试被正确拒绝；修正样本而未扩大产品权限。该失败及修正见 boundaries.log / boundaries-green.log。

## Windows 已执行的六组行为

1. 实际预览和复选确认A、AB两范围，当前分别100、200；实际冻结AB200。
2. 增加同一B持仓的两份独立相同证据，AB仍200，A仍100。
3. 再增加B同日期净值3的冲突证据，AB明确不完整且指向B，A仍100；此前AB冻结200完整对象保持不变。
4. 原6现金账户、47条基金订单工作流事实、旧11份File/Receipt完整对象、旧v1/v2冻结及研究/AI/关注/估值/同步保持。资料11→14仅为上述3份新增合成证据；未新增账户、订单或现金写入。
5. 实际关闭并重开固定EXE，当前A100、AB Unknown和旧冻结200正确重放。
6. 创建一次独立只读恢复，原始基金、范围和冻结一致；恢复中当前A100、AB Unknown，冻结200；范围prepare/finish及freeze写入被拒绝，最后返回主库。

范围A `b47158666748c25818a01021d022dcff`，AB `cf2a430578d073452cfa5e9fb1791f86`；冻结 `3224113b1cdee2b87252f72024c212ec`；独立恢复 `3fcbe996bff3fe988c4960a7dcb0621b`。最终主库保留故意加入的冲突，不将当前AB误报为200。6现金余额仍1093/799/6995/898/80/80。所有旧资料、备份和恢复保留。

截图 selected-portfolio-200.png、recovered-frozen-200.png 已目视核对：A/B各10份×NAV2=20，范围和未覆盖资产可见；恢复冻结显示200。首次 ui.log 仅在恢复冻结DOM定位时失败，已完成的创建及只读检查写入checkpoint；修正相对定位后 ui-resume.log 复用同一恢复完成，没有重复金融写入。测试自有EXE/回环服务已退出，复核17365/9349无监听。

## 默认栈问题与失败证据

新增较大的报告类型使原有Native watch测试默认线程栈溢出。将可选报告/预览装箱后单独仍失败；临时探针及PE unwind数据定位到 Runtime::act 大栈帧，继而将仅用于范围的处理分支抽到按操作匹配调用的独立handler，保持授权顺序和序列化JSON契约。

诊断构建 frame-sizes.json / frame-sizes-after.json 中act帧由1612440降到1503816字节（108624字节）；这些是诊断构建指标，不宣称为最终EXE逐帧测量。原watch复现通过 watch-scope-frame-green.log，最终native-final.log全部17项通过；未提高RUST_MIN_STACK。临时探针和footprint测试已移除后才运行最终Native与构建。

red.log保留最初现金160未计基金、期待200的业务红灯；core.log保留初始fixture缺id编译失败。watch-stack-red.log、watch-stack-green.log及native-green.log保留栈失败，文件名green不代表通过。初始Native借用参数编译错误的native.log随后被启动脚本重定向覆盖，无法再作为该失败的完整日志；已改用native-runtime.log / native-runtime-error.log，明确不声称全部失败日志均保留。

## 构建与交付绑定

- 固定验收程序：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`。
- EXE SHA-256：`40ffdc20df490211dc86e27892c5fd2356a17321e988319d2b04983a6ed796e2`。
- 源文件506份，最终原始字节逐份与build-source.json一致；路径集合也一致。
- source_manifest_sha256：`f0fe4a53d6da1ed05d99ff42d4e7327f22ebe0b38deebc55c1a8ca2a01ff14e1`。
- Bible原包53文件SHA-256均保持；git diff --check通过。最终本地提交与handoff SHA见同目录 final-binding.json。
- context_gate再次因全局缺失 `.codex/bin/codex_thread_token_audit.py` 失败，未改全局环境，不冒充门禁成功。

仅合成本地数据和Windows运行证据；没有真实账户/API、Android设备、推送或发布。跨身份别名认领、复杂基金业务、收益及总控其他缺口继续按后续范围推进；不得以本增量报告关闭完整V05。
