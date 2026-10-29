import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SettingsPageLayout} from '../src/SettingsPageLayout';
import {SettingsIndex} from '../src/SettingsIndex';
const previewOnly=()=>undefined;
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="settings"><SettingsPageLayout title="设置" onBack={previewOnly}><SettingsIndex onOpen={previewOnly}/></SettingsPageLayout></PreviewShell>);
