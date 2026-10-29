import {useState} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {PersonalMenu} from '../src/PersonalMenu';
function Preview(){const [page,onPage]=useState<'personal'|'all'>(location.pathname.endsWith('all-functions.html')?'all':'personal');const previewOnly=()=>undefined;return <PreviewShell page="overview"><PersonalMenu page={page} onPage={onPage} username="" guest onClose={previewOnly} onNavigate={previewOnly}/></PreviewShell>}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
