# G10 同日实际费税与净再投归因

2026-10-04；MC-00/04/12/13。当前增量：同一业务时点的独立原件毛权益、明确实际费用和税款、实际新增份额与确认 NAV。跨日期权益/在途归属、现金分红、转移、定存及完整 G01–G24 继续，不用同日子集冒完整一般归因。

复用 DistributionRights 来源域与完整 frozen publication prefix 候选/File/Confirmed/raw 重放审计；毛权益 R、实际费 F、税 T 均由独立原字段给出，净 N=R-F-T 必须正且等于原确认 value 与实际份额×NAV。缺费税不能补零，不写虚构现金腿。NAV=(末值-初值-外部本金-N)×末FX；毛 dividend=R×实际时点FX；fee=-F×时点FX；tax=-T×时点FX；权益carry FX=N×(末FX-时点FX)。旧 v1/v2/v3、零费再投输出保持；非零费用新增只读 v4，fee/tax 可选字段缺省不序列化，旧版本不能借新字段冒已支持。报告金额拒绝时全部清空。真实数据/provider/凭据/设备/安装/发布边界不扩。

独立金标：原 USD 现金1000不变，基金100份NAV2；原确认独立毛权益28、fee1、tax2、净25，实际新增10份NAV2.5；末110份NAV3。EUR FX .8/.85/.9：原opening960/closing1197/PNL237无外部流；NAV94.5、dividend23.8、fee-0.85、tax-1.7、FX121.25、total237；同币NAV105/dividend28/fee-1/tax-2/FX0/total130。毛权益不从终点倒算。

先公开Ledger原收益成立后观察新因子red；green及错误来源/净额/负费用/篡改拒绝、正常及readonly恢复完整history/frozen bytes；随后实际Native JSON与actual DTO原UI逐leg精确核算、旧版本相邻/typecheck及当前源码普通App。新证据文件存在即拒覆盖。历史v2日志原SHA未恢复是获现有用户授权覆盖的单日志已知例外，旧manifest不重采，不冒零差，见CURRENT_HANDOFF首行与独立取证报告。
