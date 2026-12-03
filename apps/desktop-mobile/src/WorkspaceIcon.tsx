import {workspaceMaterialIcons} from './workspaceMaterialIcons';

export type WorkspaceIconName=keyof typeof workspaceMaterialIcons;

// React compares this prop by identity before applying innerHTML. Keep the
// bundled, immutable markup stable so unrelated updates do not rebuild paths.
const iconMarkup=Object.fromEntries(Object.entries(workspaceMaterialIcons).map(([name,__html])=>[name,{__html}])) as Record<WorkspaceIconName,{__html:string}>;

/** Material Icons Round matches Nanfengji v1.0.20; paths are bundled locally. */
export function WorkspaceIcon({name}:{name:keyof typeof workspaceMaterialIcons}) {
  return <svg className="workspace-icon" data-icon={name} viewBox="0 0 24 24" style={{fill:'currentColor',stroke:'none'}} aria-hidden="true" focusable="false" dangerouslySetInnerHTML={iconMarkup[name]}/>;
}
