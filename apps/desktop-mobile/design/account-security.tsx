import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SettingsPageLayout} from '../src/SettingsPageLayout';
import {AccountSecurityView} from '../src/AccountSecuritySettings';
const previewOnly=()=>undefined;
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="settings"><SettingsPageLayout title="账号与安全" onBack={previewOnly}><AccountSecurityView guest onDevices={previewOnly} onRecovery={previewOnly} onUnlock={previewOnly} unlockCaption="使用系统安全验证" autoLockCaption="退后台、锁屏或切换账号" privacyCaption="自动遮挡敏感内容"/></SettingsPageLayout></PreviewShell>);
