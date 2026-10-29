import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-series-empty.css';

/** Missing series have no axes or implied samples; existing source actions remain with the page. */
export function WorkspaceSeriesEmpty({title,description}:{title:string;description:string}){
 return <div className="workspace-series-empty"><WorkspaceIcon name="trend"/><strong>{title}</strong><p>{description}</p></div>;
}
