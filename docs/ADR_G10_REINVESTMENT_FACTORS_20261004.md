# G10 一般再投因子：实际权益与新增份额来源合同

2026-10-04；MC-00/04/12/13。状态：下一纵向增量的工程合同与独立金标，尚未实现或验证；不改变已确定产品范围，不将此文档当实现证据。前置申赎v2检查点见G10_FUND_CAPITAL_NATIVE_UI_APP_CHECKPOINT_20261004.md；旧v1/v2输出、算法及冻结原bytes保持。完整G01–G24持续。

已确认源码：fund_cash_effects识别InternalReinvestment；fund_settlements::assess明确internal_reinvestment_has_no_external_cash；fund_position_projection把确认再投份额计入持仓。identity_fund_orders已有独立确认File原raw、Wire.distribution_ref及Candidate.draft.distribution_ref，原件与候选编号匹配并以分红来源去重，但稳定编号不是独立权益金额。mixed_factors适配器当前要求期间订单/确认有实际cash receipt，因而拒合法内部再投；v2核心本金腿也要求现金/基金双端，不能拿零现金receipt或虚构申购转换绕过。

推荐来源增量：复用独立confirmation File的原raw、SHA、本人归属及publication prefix，在Wire添加可选、缺省不序列化的实际分红权益对象。对象至少明确稳定分配编号、实际原币权益金额、权益生效时点、币种、明确实际费与税及独立来源说明；同一真实确认原件另有已存在的实际新增份额/NAV/value/确认时点。对象的权益金额必须是原件独立提供的字段，不能从shares×NAV、请求金额或端点差反推；实际新增份额×确认NAV只用于交叉核对实际再投净额。读取完整候选和独立已确认原件，保留两种事实及其源bytes，不在页面或归因代码生成权益事实。确认来源不得从候选distribution_ref补字段。新增可选对象只对新具证据再投使用，旧再投账本仍按原语义重放；旧缺独立权益的归因具体Unknown，后续可通过新确认事实明确增加来源，不能回填旧冻结。

第一纵向合同限定独立明确零费零税、权益与实际再投确认同一业务时点的内部再投，无外部现金腿；跨日期未再投权益、非零实际费税、现金分红和修订终止随后独立继续。适配器按同冻结publication prefix核owner/account/catalog/fund/currency、原raw/wire和fingerprint、稳定分配编号双方一致、权益金额=实际确认value=实际份额×NAV、正份额/NAV、知识时点及实际权益FX。基金期末份额=期初+实际申赎份额+实际再投份额。期间pending/未确认/晚到/重复分配/未证明权益/未知费税不能用本人完整性声明绕过。没有新增现金事实，不调用fund settlement给再投写cash。

因子建议为新增只读v3，再投legs与dividend字段空时缺省省略，保持旧v1/v2完整bytes。单基金原币申赎本金P和实际内部再投权益R，实际时点汇率r；NAV=(期末价值−期初价值−ΣP−ΣR)×期末FX；分红=ΣR×各实际权益FX；FX=期初价值×(期末FX−期初FX)+ΣP×(期末FX−本金FX)+ΣR×(期末FX−权益FX)。基金合计=NAV+分红+FX=报告币端点差−Σ换算外部本金；内部再投权益不会作为外部本金扣掉最终收益。现金仍只核真实cash flows；现金/基金申赎双腿保持逐笔本金相抵。组合总额精确回对同冻结money_pnl，不叠旧基金贡献、声明分红小计或证券独立additive。

独立金标：USD现金1000不变；基金期初100份NAV2=200，实际分红权益25，实际内部再投10份NAV2.5=25，期末110份NAV3=330。EUR FX期初.8/权益与再投.85/期末.9。opening960/closing1197/pnl237。基金NAV(330−200−25)×.9=94.5、分红25×.85=21.25、FX200×.1+25×.05=21.25，基金总137=297−160；现金FX100；组合NAV94.5+分红21.25+FX121.25=237。同币基金收益130=105 NAV+25分红，现金0，无FX观察/虚构rate。这个答案独立算定，不由被测代码生成。先正向原冻结收益237成立后观察新因子缺口才算有效red，先核核心/存储已有能力，不把夹具错当产品缺口。

最小充分证据：公开核心篡改/清金额与独立算术、公开Ledger来源→原收益审阅冻结→贡献→正常及同TestKeys readonly恢复重开完整history/frozen bytes/拒写；旧v1/v2 bytes和申赎金标相邻；再实际Native JSON确认/覆盖声明冻结/lock/Offline重开→actual DTO原UI精确三因子/权益与新增份额来源展示及篡改→当前源码普通App。面向用户入口沿原贡献与功能审阅，无新常驻按键。若实际来源契约被证据否定，应修正本合同并明确记录，不删一般再投目标或永久Unknown替代实现。后续实际费税/转移/定存与既有证券分解继续；房产私募保险第一版不做。全部WIP/历史bytes/正式数据凭据provider设备可信锚新Key发布边界保持，所有环境禁止connectedAndroidTest。
