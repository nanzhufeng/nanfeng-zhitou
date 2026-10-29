import '../src/styles.css';
import '../src/compact-navigation.css';
import {createRoot} from 'react-dom/client';
import {InvestmentWorkspace} from '../src/InvestmentWorkspace';
const noop=()=>undefined;
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<InvestmentWorkspace profile={{username:'布局核对',email:'layout@local.invalid',device_id:'layout-only',verified_ms:1}} guest busy={false} devices={[]} sample="" sampleEnabled={false} onCheck={noop} onDevices={noop} onLogout={noop} onRevoke={noop} onSampleChange={noop} onSaveSample={noop}/>);
