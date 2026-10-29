import { StrictMode, useEffect, useState } from "react";
import {startSystemSurfaceSync} from './systemSurface';
import { Ledger } from "./Ledger";
import { Identity } from "./Identity";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./styles.css";
import "./compact-navigation.css";
import { OcrProbe } from "./OcrProbe";
import { FileProbe } from "./FileProbe";
import { FxProbe } from "./FxProbe";
import { RecoveryProbe } from "./RecoveryProbe";

type ProbeCheck = { name: string; passed: boolean; detail: string };
type ProbeReport = { cipherVersion: string; decimalEcho: string; checks: ProbeCheck[] };
type PersistentProbeReport = { revision: string; decimalEcho: string; location: string };
type NotificationReport = { status: "submitted" | "submittedSettingsUnavailable" | "disabled" | "failed"; requestId: string; history: "present" | "absent" | "unavailable" | "notChecked"; historyError: string | null; failedCode: string | null; activated: boolean };
type ActivationReceipt = { schema: number; requestId: string; senderPid: number; receiverPid: number; receivedAtMs: number };
type ActivationSnapshot = { registered: boolean; receipt: ActivationReceipt | null; error: string | null };

function FoundationProbe() {
  const [report, setReport] = useState<ProbeReport | null>(null);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState("");
  const native = isTauri();
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [persistentEnabled, setPersistentEnabled] = useState(false);
  const [platform, setPlatform] = useState("");
  const [savedReport, setSavedReport] = useState<PersistentProbeReport | null>(null);
  const [savedStatus, setSavedStatus] = useState("");
  const [notificationEnabled, setNotificationEnabled] = useState(false);
  const [ocrEnabled, setOcrEnabled] = useState(false);
  const [fileEnabled, setFileEnabled] = useState(false);
  const [recoveryEnabled, setRecoveryEnabled] = useState(false);
  const [fxEnabled, setFxEnabled] = useState(false);
  const [notificationStatus, setNotificationStatus] = useState("");
  const [activation, setActivation] = useState<ActivationSnapshot | null>(null);
  useEffect(() => {
    if (!notificationEnabled || !native) return;
    let active = true;
    let delivered = false;
    let stop: (() => void) | undefined;
    listen<ActivationSnapshot>("notification-probe-activation", ({ payload }) => {
      if (active) { delivered = true; setActivation(payload); }
    }).then((unlisten) => {
      if (!active) { unlisten(); return; }
      stop = unlisten;
      return invoke<ActivationSnapshot>("read_notification_activation").then((value) => {
        if (active && !delivered) setActivation(value);
      });
    }).catch(() => {
      if (active && !delivered) setActivation({ registered: false, receipt: null, error: "通知激活状态暂不可用。" });
    });
    return () => { active = false; stop?.(); };
  }, [native, notificationEnabled]);
  useEffect(() => {
    if (!native) return;
    let active = true;
    invoke<{ foundationProbe: boolean; persistentProbe: boolean; notificationProbe: boolean; ocrProbe: boolean; fileProbe: boolean; fxProbe: boolean; recoveryProbe: boolean; platform: string }>("build_capabilities")
      .then((caps) => { if (active) { setEnabled(caps.foundationProbe); setPersistentEnabled(caps.persistentProbe); setNotificationEnabled(caps.notificationProbe); setOcrEnabled(caps.ocrProbe); setFileEnabled(caps.fileProbe); setFxEnabled(caps.fxProbe); setRecoveryEnabled(caps.recoveryProbe); setPlatform(caps.platform); } })
      .catch(() => { if (active) setError("无法读取应用能力，请重新启动。"); });
    return () => { active = false; };
  }, [native]);

  async function runProbe() {
    setRunning(true);
    setError("");
    setReport(null);
    try {
      setReport(await invoke<ProbeReport>("run_storage_probe", { amount: "9007199254740993.12345678" }));
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "验证未完成，请查看本地诊断记录。");
    } finally {
      setRunning(false);
    }
  }

  async function runPersistent(action: "prepare" | "read" | "rotate") {
    setRunning(true);
    setError("");
    setSavedStatus("");
    setSavedReport(null);
    try {
      const commands = { prepare: "prepare_persistent_probe", read: "read_persistent_probe", rotate: "rotate_persistent_probe" };
      setSavedReport(await invoke<PersistentProbeReport>(commands[action], action === "prepare" ? { amount: "9007199254740993.12345678" } : undefined));
      setSavedStatus({ prepare: "样本已保存", read: "样本已恢复", rotate: "样本密钥已轮换" }[action]);
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "持久化验证未完成，请重试。");
    } finally {
      setRunning(false);
    }
  }

  async function runNotification(action: "send" | "read" = "send") {
    setRunning(true);
    setError("");
    setNotificationStatus("");
    try {
      const result = await invoke<NotificationReport>(action === "send" ? "run_notification_probe" : "read_notification_probe");
      const submission = {
        submitted: "已向 Windows 提交通知。是否实际展示，请核对系统通知；勿扰模式可能隐藏横幅。",
        submittedSettingsUnavailable: "已向 Windows 提交通知，但系统未提供此来源的设置状态。是否展示需现场核对，不能视为已送达。",
        disabled: "Windows 已禁止此来源的通知。未发送；请检查系统通知设置后重试。",
        failed: `Windows 异步报告通知失败（${result.failedCode ?? "错误码未知"}）。`,
      }[result.status];
      const history = { present: "已在本应用通知中心历史中找到本次工程标识。此证据不等于横幅展示或用户已读。", absent: "尚未在本应用历史中找到本次通知，可稍后核对。", unavailable: result.historyError ?? "本应用通知历史暂不可用。", notChecked: "" }[result.history];
      setNotificationStatus(`${result.history === "present" && result.status !== "failed" ? history : `${submission} ${history}`}${result.requestId ? ` 工程标识：${result.requestId}` : ""}${result.activated ? " 已收到进程内激活回调。" : ""}`);
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "通知验证未完成，请重试。");
    } finally {
      setRunning(false);
    }
  }

  return (
    <main>
      <header>
        <p className="brand">南枫智投</p>
        <h1>本地数据基础验证</h1>
        <p>检查精确数值与加密文件能否保存、重开和恢复。本窗口用于 V00 工程验证。</p>
      </header>
      {ocrEnabled && <OcrProbe />}
      {fileEnabled && <FileProbe />}
      {recoveryEnabled && <RecoveryProbe />}
      {fxEnabled && <FxProbe enabled={fxEnabled} busy={running} setBusy={setRunning} />}
      <section aria-labelledby="probe-heading">
        <h2 id="probe-heading">隔离样本</h2>
        <p>使用临时目录，不读取真实账户或账本，也不调用外部 API。</p>
        <button disabled={running || enabled !== true} onClick={runProbe}>
          {running ? "正在验证…" : "运行验证"}
        </button>
        {!native && <p role="status">请在安装的应用中运行；浏览器预览不具备本地加密存储能力。</p>}
        {native && enabled === null && !error && <p role="status">正在读取应用能力…</p>}
        {native && enabled === false && <p role="status">此构建未启用工程验证。</p>}
        {error && <p role="alert" className="error">{error}</p>}
        {running && <p role="status">操作处理中，请稍候。</p>}
      </section>
      <section aria-labelledby="persistent-heading">
        <h2 id="persistent-heading">关闭程序后的恢复</h2>
        <p>样本保存在本应用独立的工程目录。{platform === "android" ? "数据库密钥由 Android Keystore 包装保护。" : platform === "windows" ? "随机密钥保存在 Windows 本机凭据中。" : "密钥由本机平台存储保护。"}保存后可关闭并重新打开程序，再读取样本。</p>
        <div className="actions">
          <button disabled={running || !persistentEnabled} onClick={() => runPersistent("prepare")}>保存样本</button>
          <button disabled={running || !persistentEnabled} onClick={() => runPersistent("read")}>读取样本</button>
          <button disabled={running || !persistentEnabled} onClick={() => runPersistent("rotate")}>轮换样本密钥</button>
        </div>
        {savedStatus && <p role="status">{savedStatus}</p>}
        {savedReport && <dl>
          <dt>当前数据代次</dt><dd>{savedReport.revision}</dd>
          <dt>精确数值回读</dt><dd className="number">{savedReport.decimalEcho}</dd>
          <dt>隔离目录</dt><dd className="location">{savedReport.location}</dd>
        </dl>}
      </section>
      <section aria-labelledby="notification-heading">
        <h2 id="notification-heading">Windows 通知</h2>
        <p>发送一条无声工程提醒，使用南枫智投独立的工程通知来源。正式安装包另行验收。</p>
        <div className="actions">
          <button disabled={running || !notificationEnabled} onClick={() => runNotification()}>发送验证通知</button>
          <button disabled={running || !notificationEnabled} onClick={() => runNotification("read")}>核对本次通知</button>
        </div>
        {notificationStatus && <p role="status">{notificationStatus}</p>}
        {activation?.error && <p role="alert" className="error">{activation.error}</p>}
        {activation?.registered && !activation.receipt && <p>本进程激活接收器已就绪；系统冷启动仍需准备本应用工程身份。</p>}
        {activation?.receipt && <p role="status">最近收到的本应用 COM 激活回执：工程标识 {activation.receipt.requestId}；发送进程：{activation.receipt.senderPid}；首次接收进程：{activation.receipt.receiverPid}；首次接收时间：{new Date(activation.receipt.receivedAtMs).toISOString()}。重复回调保留首次回执。</p>}
      </section>
      {report && (
        <section aria-labelledby="results-heading">
          <h2 id="results-heading">实际检查结果</h2>
          <dl>
            <dt>加密引擎</dt><dd>{report.cipherVersion}</dd>
            <dt>精确数值回读</dt><dd className="number">{report.decimalEcho}</dd>
          </dl>
          <ul>
            {report.checks.map((check) => (
              <li key={check.name}>
                <strong className={check.passed ? "success" : "error"}>
                  {check.passed ? "通过" : "未通过"}
                </strong>
                <div><b>{check.name}</b><p>{check.detail}</p></div>
              </li>
            ))}
          </ul>
        </section>
      )}
    </main>
  );
}

const stopSystemSurface=startSystemSurfaceSync();
if(import.meta.hot)import.meta.hot.dispose(stopSystemSurface);
createRoot(document.getElementById("root")!).render(
  <StrictMode><Identity engineering={<><details className="probe-access"><summary>独立工程账本（不代表登录）</summary><Ledger /></details><details className="probe-access"><summary>其他工程探针</summary><FoundationProbe /></details></>} /></StrictMode>,
);
