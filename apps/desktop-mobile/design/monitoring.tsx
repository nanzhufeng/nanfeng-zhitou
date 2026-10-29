import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SettingsPageLayout} from '../src/SettingsPageLayout';
import {MonitoringSettingsView} from '../src/MonitoringSettingsView';
const previewOnly=()=>undefined;
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="settings"><SettingsPageLayout title="指标监测" onBack={previewOnly}><MonitoringSettingsView onWatchlist={previewOnly} onMarket={previewOnly} onTasks={previewOnly}/></SettingsPageLayout></PreviewShell>);
