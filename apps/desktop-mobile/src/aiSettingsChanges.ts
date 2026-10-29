const readers=new Set<(scope:string)=>void>();
export function publishAiSettings(scope:string){for(const reader of readers)reader(scope)}
export function observeAiSettings(reader:(scope:string)=>void){readers.add(reader);return()=>{readers.delete(reader)}}
