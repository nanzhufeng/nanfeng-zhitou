# 盈透表单与账号头像优化 — 2026-10-27

## 用户目标与边界
对应 MC-12 的 V04 资产入口及 MC-19 共享界面：整理盈透连接、月报更新和同类设置表单；个人中心显示当前 Google 头像与姓名。保留原凭据版本、账号隔离、草稿、确认与下载处理，不更改账本算法或真实记录。

## 实现
- 个人中心复用 AccountAvatar，传入与顶栏相同的 Google 图像和账号 owner；姓名沿现有 Google user_metadata.full_name/name 映射，头像失败与退出有安全回退。
- 盈透连接区分令牌状态与访问令牌配置；月报页区分账户/月份与自动月报更新。删除重复技术说明与普通读取成功小字，保留失败和真实待核对状态。
- 共享表单同时拥有按钮文字和底色；全局透明导航规则不再清空表单按钮背景。统一确认行对齐、间距、换行、禁用态，外屏单列、内屏双列。
- 普通手机控制 helper 修复 OPPO 的 dumpsys window 焦点读取，以及折叠屏显式 display-id 截图；未使用 UiAutomation、uiautomator 或仪器测试。

## 验证
- BrokerTokenSettings 5/5，BrokerMonthSettings 20/20。
- BrokerConnectionLayout：真实 Identity/Ledger 入口内外屏、访客/已登录四场景；原保存/删除/失败恢复及草稿 DOM 保留。
- BrokerFormLayout：外屏 413×947、内屏 814×898、桌面1280×900；可见主按钮、字段对齐、显式下载确认、自动更新未暗中开启。
- GoogleAvatar：两屏头像/姓名切换、坏图回退、退出清除、拒绝外链。
- 数据备份与隐私页两屏回归通过。前端类型检查及正式 ARM64 构建通过。
- 本人 OPPO 真机内屏已实际核对个人中心 Google 头像/姓名与令牌页面。真机外屏、TalkBack、放大字体未补验；浏览器尺寸不等于真机外屏验收。

## 交付
正式包 `南枫智投-Android-arm64-v8a-2a72e3b7aa6c.apk`，SHA-256 `2a72e3b7aa6c2ac8c3ff79a6f9cd12436aced0757379bf86ac3303ce27905051`，正式证书 `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`。通过原证书 pm install -r --user 0 保数据覆盖；安装字节一致、appId/数据目录/首次安装时间/ceDataInode保持。未卸载、未清数据、未提交推送。
Windows此次未重新打包；源码入口 `启动当前源码界面.bat`。

## 私人连接信息
历史记录中的真实账号与查询标识已从GitHub迁移副本移除。本机原件保留。当前接续状态见 MAC_CONTINUE.md。
