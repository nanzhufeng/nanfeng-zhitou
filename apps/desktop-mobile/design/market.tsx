import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {MarketWorkspace} from '../src/MarketWorkspace';
// Show the current public market UI; a browser without native transport shows its honest unavailable state.
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="market"><MarketWorkspace readonly/></PreviewShell>);
