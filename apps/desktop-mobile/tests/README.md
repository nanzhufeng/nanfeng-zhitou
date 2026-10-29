# 资产分析真实浏览器阅读回归

`npm run test:asset-reading` 通过正常资产入口和真实 Chromium wheel 验证同一冻结记录恢复，不使用 fake DOM 几何。需要本机已有 Playwright 模块和 Chrome，不安装或下载依赖。

可给已有运行时传入独立证据目录、Playwright 模块和 Chrome 路径：

```powershell
npm run test:asset-reading -- <evidence-directory> <playwright-module-path> <chrome-executable>
```

每个 Node 进程固定 2048MiB，单组串行。来源为明确的合成只读 fixture；全部请求都是读取，不连接身份服务，不保存账本或调用 AI。覆盖不同查询时间的相同冻结来源、窄视口及更大字体重建、来源指纹变化、owner 切换、迟到资料与人工滚动、扩展 schema 和存储故障。实际组件重建的浏览器证据不等于 Android 进程、折叠、系统字号、IME 或真实资料证据；手机须另行验收。

源码中的原冻结报告及请求字段保持完整。本次 `.runtime/android-identity-qa/m2-reading-*` 收据仅是运行证据；长期入口为此目录的版本化 fixture 与 browser script。
