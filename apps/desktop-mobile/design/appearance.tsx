import {useLayoutEffect,useState} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SettingsPageLayout} from '../src/SettingsPageLayout';
import {AppearanceSettings,readDisplayPreferences,themeColors} from '../src/SettingsIndex';
function Preview(){const [value,onChange]=useState(readDisplayPreferences);useLayoutEffect(()=>{const root=document.querySelector<HTMLElement>('.investment-workspace');if(root){root.style.setProperty('--ui-accent',themeColors[value.theme]);root.dataset.density=value.density;root.dataset.up=value.up}},[value]);return <PreviewShell page="settings"><SettingsPageLayout title="外观与行情" onBack={()=>undefined}><AppearanceSettings value={value} onChange={onChange}/></SettingsPageLayout></PreviewShell>}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
