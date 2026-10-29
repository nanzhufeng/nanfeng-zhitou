# M3 手动 PDF 凭证与原金融档案（实现方案，待验）

对应 MC-14.6–14.9、MC-12/13/16/18。唯一业务所有者仍为原身份金融 Ledger；官方 Activity PDF 是来源凭证，不创建第二账本，也不自动生成金融事实。入口复用 IBKR 单月设置和资产账户归档，列入功能审阅，无新增常驻导航。

本机原 PDFJS 6.3.289 提取仅 Windows；基础 PDF 文法不是通用移动解析器。拟采用 `lopdf =0.45.0`，关闭默认 chrono-clock/rayon 特性，只读取 PDF 内容。2026-10-09 crates.io 官方元数据实核版本 0.45.0、MIT、MSRV 1.88，项目已要求 Rust 1.89，不提高工具链下限。官方接口具备 LoadOptions.max_decompressed_size 与 extract_text_with_limit；旧本机0.42缓存不替代该安全接口。上线前检查实际锁文件/依赖树、源码限额和 ARM 构建；未验证不得宣称移动支持完成。

限原件字节、物理流数量、单流解压、对象/页面/字体资源与文字总量；不执行 PDF JS、动作或外部链接，不能识别或安全提取时只进入加密隔离候选。账户/月必须从实际文字层独立识别并与本人选择一致；人工填写不能冒自动识别。模板匹配及来源声明不等于真实性认证，真实官方文书验收仍待用户实际材料。

原件 Hash 与加密存储完整性分开核验；同 Hash 不重复存 Raw，同账户/月不同 Hash 追加不可变版本。元数据和提取版本保留，解析升级不覆盖原件或旧提取。取消和失败不写档案；保存状态不明先查 Hash/回执。四态仅描述 Flex/PDF 归档，数字校验、人工对账和正式提交分别显示。

原金融库 SQLCipher/KeyStore、完整备份及只读恢复边界复用；凭据、PDF及完整账户信息仅私有运行证据，不进入 Git、普通备份或公共明文文件。Android PDF 查看须真实移动入口，不用 Windows helper/桌面截图代替。原 AVD仍受12.5GiB提交余量门禁，真实手机层缺条件时单列待验。

来源：[lopdf 官方 API](https://docs.rs/lopdf/latest/lopdf/)、[官方发布元数据](https://crates.io/api/v1/crates/lopdf)、[Android PdfRenderer](https://developer.android.com/reference/android/graphics/pdf/PdfRenderer)。
