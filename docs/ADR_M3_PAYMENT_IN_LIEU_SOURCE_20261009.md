# M3 PIL 来源分类与确认边界

对应 MC-00、MC-12、MC-13、MC-16。金融真相仍归原 Journal；月档解析与 Raw 只是来源。

IBKR 将 PIL 与普通股息区别，并明确可能为现金贷记或借记：[官方定义](https://www.interactivebrokers.com/campus/glossary-terms/payment-in-lieu-of-dividends/)。因此使用独立 `payment_in_lieu` 经济事件和收益来源分类，仅接收明确的 `Payment In Lieu Of Dividends` 来源。保留原正负数，不推断公司分红权益、税务、税前净额或被冲销旧事件。普通 Dividend 确认器与历史 reader 保持原规则。

原经济事件 owner 继续负责账户、证券、币种、时间、内部边界、明确确认、完整回执、跨 Raw 稳定源占用和取消。原加密 TaskDrafts marker 仅扩 Fee/PIL 两个明确能力；PIL 必须匹配来源类型、内部边界及证券/原币，owner/CAS/严格字段保留。保存失败不确认，恢复标识不恢复许可。另一类别 marker 未核清之前，不替换旧 marker。

PIL 不自动变成普通 dividend 收益分类。当前证券归因细分计算仍对 PIL 失败关闭，不能以普通股息补齐。

本决策不证明实际 IBKR、App IPC、完整手机或正式签名。运行证据及未验边界归当前手机交接。4e69 QA 包在本增量之前构建，不含后续 PIL 修改；旧 reader 对新分类可能拒读，不承诺可读降级，不回滚金融数据。
