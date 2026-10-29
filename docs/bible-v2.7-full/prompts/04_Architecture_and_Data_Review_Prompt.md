# Codex Prompt：架构与数据审查

请仅审查，不修改代码。

重点检查：

1. 是否与用户已确认需求冲突。
2. Transaction/Position、Currency/FX、Cost Basis 是否正确。
3. 是否存在静默数据错误。
4. 是否保留历史和 provenance。
5. AI/Hub 是否越权写入核心数据。
6. Provider/Connector 是否被业务代码绑定。
7. Migration、备份和回滚是否完整。
8. 测试是否真正验证金融答案。

输出：已确认问题、严重度、证据位置、影响、最小修复建议。不要泛泛重构。
