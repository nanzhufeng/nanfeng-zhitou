# G10 区间内跨日期权益与再投归因：第一行为金标

2026-10-04 v5同区间实现补充：下文“候选/未实现”保留为第一red时的历史方案。现已分列at_ms权益时点与可选reinvestment_at_ms确认时点，跨日期才输出v5，旧v1–v4字段None省略、原冻结算法/Schema不改。新原件DistributionRights可选fee_effective_ms/tax_effective_ms，跨日期非零扣除缺字段实际拒绝，零扣除不伪造时间；明确日期必须权益<=扣除<=确认，确认及披露/原件收到/known继续原来源审计。同日旧原件缺字段保原合同，不能把旧原件改写成新增日期。

非零实际费用与税款分别通过fee_conversion/tax_conversion按独立原件时点、同owner/币种/known、固定closing-prefix内FX换算。v5零扣除及旧版不输出conversion字段。设权益R、实际费F、税T、净N=R-F-T，权益FX rd、费rf、税rt、末rb：NAV=(末基金值-初基金值-本金-N)*rb，dividend=R*rd，fee=-F*rf，tax=-T*rt；carry FX=N*(rb-rd)+F*(rf-rd)+T*(rt-rd)，加原期初价值FX变化。必须独立净額=实际份额*确认NAV，精确回对同一冻结PNL，不能仅更换费税FX却漏差额。

独立新金标权益225毛28/净25、费230=1/税240=2/确认250新增10份NAV2.5，FX .82/.83/.84/.85/末.9；NAV94.5/dividend22.96/fee-.83/tax-1.68/FX122.05/total237；同币105/28/-1/-2/0/130。公开Ledger、正常与readonly恢复、实际Native JSON/锁定重开及actualDTO原界面已验，详见G10_CROSS_DATE_REINVESTMENT_V5_CHECKPOINT_20261004.md。原界面分列四时点及各费税换算/FX来源，无新常驻按键。权益在from前、权益期内确认在to后与独立未到账仍未实现：现明确拒绝/Unknown只表当前边界，不作为永久终态；须继续独立来源与端点净资产合同并防双算，不以本子集完成G10或完整G01–G24。

2026-10-04；MC-00/04/12/13，当前增量进行中，未实现/验收。沿既有来源域原件、独立权益字段与确认份额/NAV，新增只读报告v5，不改旧冻结、Schema或v1–v4输出。金融写入口不变。

第一个red仅处理原件独立毛权益=净再投、明确费用税款均0、权益时点早于确认且两者严格在同一冻结(from,to]内。权益时点换算分红与carry FX，实际确认时点核份额/NAV；不得将确认FX错当权益FX。端点仍须原完整净资产/来源审计，无独立未到账估值，不增虚构现金事件。权益在from之前、确认在to之后、权益晚于确认、无法证明原件/费用时间保持Unknown。零费税是同一主能力的第一行为金标，下一仍须复用现有v4独立毛权益/实际费税/净金额来源闭合跨日期非零费税，先核各费用时间语义，不以零费税局部绿结束或转走。独立未到账/跨端点权利和完整一般范围仍保持后续合同。

独立金标：USD现金1000不变，基金100份NAV2；225权益25USD，250确认新增10份NAV2.5，末110份NAV3；EUR FX200=.8、225=.82、250=.85、400=.9，opening960/closing1197/PNL237。NAV94.5，dividend20.5，FX122（现金100+基金22），total237；用确认日FX会错误分成dividend21.25/FX121.25。同币NAV105/dividend25/FX0/total130。不从终点倒算权益，所有原始值来自合成且独立的原件字段。

候选新ReinvestmentLeg保留at_ms为权益换算时点，新增仅v5存在的reinvestment_at_ms为实际确认时点；同日旧腿字段缺省省略，旧报告序列化保持。v5拒同日冗余字段、缺独立原件时间依据的费用税款、日期/源身份/原件/FX篡改；必须完整来源重放和总额精确回对同一冻结收益。以上为待red证明后实现的方案，不能称已实现。原UI沿既有贡献入口分列权益与确认日期，功能审阅同步，无新常驻按键。

先公开Ledger原净资产/收益成立后的新分解断言red，green及错误日期/跨端点拒、冻结原bytes/正常与readonly恢复，再Native实际JSON/actualDTO UI、相邻v1–v4、tsc与新源码普通App。缺真实来源/本人GUI/Key/签名发布只跳相应真实层，不冒完成。所有WIP/旧manifest/正式保护/历史单日志失败与限定例外继续，固定D缓存，Node2048/concurrency1，全部手工apply_patch；所有环境禁止connectedAndroidTest。
