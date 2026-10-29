import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SettingsPageLayout} from '../src/SettingsPageLayout';
import {NotificationSettingsView} from '../src/NotificationSettingsView';
const previewOnly=()=>undefined;
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="settings"><SettingsPageLayout title="通知设置" onBack={previewOnly}><NotificationSettingsView onAlerts={previewOnly} onTasks={previewOnly}/></SettingsPageLayout></PreviewShell>);
