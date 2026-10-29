# M3 标准来源与可重建解析档案

完整目标仍为总控 MC-14.6–14.8 的八标准对象、原 Import/Ledger 人工映射与确认、完整月档、官方 PDF、首次对账及验证后 Active 保旧切换。本文只界定本轮已加入的来源和解析存储，不缩减最终目标。

## 事实和所有权

`broker_flex_positions` 保留券商声明数量、multiplier、成本、市价、价值和可缺失未实现盈亏，不把它们用于自动校准。当前明确支持 STK/SUMMARY/报表末日；LOT、模型和其他资产尚未完成。相同账户/Conid/币种/日期/详细层级的重复 Summary 拒绝，不静默选一条。

`broker_flex_statement` 把现有 Trade、Position、CashFlow、Dividend、Fee、Interest 与新增 CorporateAction、NAVSnapshot 组成同一来源对象。CorporateAction 保原 Type 和腿值，缺金额保持 None；未知两字母 Type 可作为来源保留，但尚未映射为已支持经济事件，不能猜拆股比例或自动派生分红。无外部 ID 的规范指纹加 occurrence 仅保合法同值多笔，不授予跨改版自动去重许可。

NAV 保留 Starting/Ending 及实际出现的组成项。基币来自同账户 AccountInformation 的明确 Currency，缺失拒绝；不默认 USD、不换币、不通过差额反推缺项。研究依据为 [IBKR Account Information](https://www.ibkrguides.com/reportingreference/reportguide/account%20information%20activity%20flex.htm)、[Corporate Actions](https://www.ibkrguides.com/reportingreference/reportguide/corporate%20actionsfq.htm) 与 [Change in NAV](https://www.ibkrguides.com/reportingreference/reportguide/changeinnav_fq.htm)。官方字段说明不能代替实际用户 Query 的 XML 轮廓验收。当前精确 XML1.0 和日期格式限制、选定 section 轮廓仍有支持边界，`complete_numeric_schema_verified` 保持 false。

## 原加密档案中的解析缓存

原 Ledger 增加 `broker_month_rebuild_parsed` 和 `broker_month_parsed`，由原 owner 定位 Raw。迁移66追加 `broker_month_parsed`，不改变迁移65或 Raw/metadata。键为 owner + Raw ID + parser pipeline version；版本同时包含标准、Trade、Position、Cash parser 的版本。重建只读原件并核 Hash，再解析、校验缓存 Hash 和账户/月范围，以 INSERT 保存并精确读回；同版本不同内容拒绝覆盖。未来算法变化必须更新对应 parser 版本，新版本从同一 Raw 重建，旧版本保留。

这张表是可重建派生档案，不是第二账本。重建不产生正式现金、成交、公司行为或校准，也不把 RawMetadata.numericVerified 或 parser_version 改成已完成。只读恢复可读取已保存解析，拒绝重建写入。备份包含同一加密 owner 中的解析；正式真相仍是原确认链。

## 本轮证据及待完成层

公开 Position 字面合同已 red→green；标准来源合同已 red→green；真实原 Ledger 解析档案合同已 red→green，并扩为八类均非空的同月组合，包含负分红、费退款、EUR来源、原STK成交和原成本精度。验证原现金不变、Raw/metadata不改、相同版本幂等、改版保旧、实际重开、备份恢复可读及只读拒绝重建。原成交人工映射/取消/确认/改版冲突/合法同值多笔合同回归，当前 ARM64 CheckOnly 单独验证。

全八类解析存储不是全八类财务确认。非Trade到原经济事件/资金边界/映射/确认及可操作 UI 尚未完成；税不能当资本流入，NAV汇总与逐笔现金不能重计。parsed/API尚未接新的手机入口，不冒手机实际验收、完整 Schema、Active 或完整 M3。当前 QA 包仍是解析前且未安装，真实 IBKR 和正式发行签名层仍待验证。
