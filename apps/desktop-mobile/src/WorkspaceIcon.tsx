import {workspaceMaterialIcons} from './workspaceMaterialIcons';

/** Material Icons Round matches Nanfengji v1.0.20; paths are bundled locally. */
export function WorkspaceIcon({name}:{name:keyof typeof workspaceMaterialIcons}) {
  return <svg className="workspace-icon" data-icon={name} viewBox="0 0 24 24" style={{fill:'currentColor',stroke:'none'}} aria-hidden="true" focusable="false" dangerouslySetInnerHTML={{__html:workspaceMaterialIcons[name]}}/>;
}
