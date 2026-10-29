# Codex Prompt：Financial Data Foundation

请实现第一批金融数据基础层。开始前阅读：

- `docs/05_Core_Ledger_and_Financial_Data_Model.md`
- `docs/06_Market_Data_Instrument_and_Corporate_Actions.md`
- `docs/07_Transaction_Cost_Basis_and_Return_Engine.md`
- `docs/24_Testing_Data_Quality_and_Release_Gates.md`

## 本任务范围

- Currency / FXRate 领域模型
- Instrument / Listing 基础模型
- Account 生命周期
- Transaction append-only 事件
- 移动加权平均成本纯函数
- Position 投影和重建
- 最小黄金测试

## 开始前输出

- 字段和不变量
- Decimal 处理方式（必须引用已有 ADR；没有则先提出 ADR）
- Migration 计划
- 测试样例和已知答案

## 禁止

- 使用 float 作为持久化金额真相。
- 直接编辑 Position。
- 在 UI 层计算持仓。
- 顺手加入 AI、同步、基金 UI。

## 完成后

运行全部相关测试，输出结果、Migration 版本、重建一致性和风险。
