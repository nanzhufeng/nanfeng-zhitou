import {formatWorkspaceTime} from './workspaceTime';
type Publication={id?:string;version?:number;reason?:string;confirmed_ms?:number};
// Version numbers belong to each publication lineage, not the company as a whole.
export function valuationPublicationLabel(publication:Publication,peers:Publication[]):string{
 const version=`已确认 v${publication.version??'未知'}`;
 const sameVersion=peers.filter(other=>other.version===publication.version);
 if(sameVersion.length<2)return version;
 const reason=publication.reason?.trim();
 const detail=reason||formatWorkspaceTime(publication.confirmed_ms??NaN,true);
 const sameDetail=sameVersion.filter(other=>(other.reason?.trim()||formatWorkspaceTime(other.confirmed_ms??NaN,true))===detail);
 if(sameDetail.length<2)return `${version} · ${detail}`;
 const id=publication.id??'';
 let length=6;
 while(length<id.length&&sameDetail.some(other=>other.id!==id&&other.id?.slice(0,length)===id.slice(0,length)))length++;
 return `${version} · ${detail} · ${id.slice(0,length)||'编号待核对'}`;
}
