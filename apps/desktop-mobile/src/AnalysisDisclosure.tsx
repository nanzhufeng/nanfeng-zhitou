import type {ReactNode} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
export function AnalysisDisclosure({children}:{children:ReactNode}){
 return <summary>{children}<WorkspaceIcon name="arrow"/></summary>;
}
