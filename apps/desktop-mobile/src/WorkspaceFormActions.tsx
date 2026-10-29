import type {ReactNode} from 'react';
import './workspace-form-layout.css';

/** Geometry only; page owners retain actions, validation and write permissions. */
export function WorkspaceFormActions({children,className=''}:{children:ReactNode;className?:string}){
 return <div className={`workspace-form-actions ${className}`}>{children}</div>;
}
