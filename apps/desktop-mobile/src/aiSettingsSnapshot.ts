import type {ServiceSettings,ServiceSettingsStore} from './AiServiceConfiguration';

export type AiSettingsSnapshot={
 epoch:string;
 current:{scope:string;settings:ServiceSettings}|null;
 pending?:{scope:string;promise:Promise<ServiceSettings>};
};

export function aiSettingsScope(snapshot:AiSettingsSnapshot|undefined,store:ServiceSettingsStore|undefined){
 return JSON.stringify([snapshot?.epoch,store?.scope,store?.writable]);
}

/** The shell and the page share only the confirmed local settings and credential references. */
export function readAiSettings(snapshot:AiSettingsSnapshot|undefined,store:ServiceSettingsStore|undefined){
 const scope=aiSettingsScope(snapshot,store);
 if(snapshot?.pending?.scope===scope)return snapshot.pending.promise;
 const promise=Promise.resolve().then(async()=>{
  const settings=await store?.read();
  if(!settings||!Array.isArray(settings.services)||!Number.isSafeInteger(settings.revision)||settings.revision<0)throw Error('模型设置读取失败');
  return settings;
 });
 if(snapshot){
  const pending={scope,promise};
  snapshot.pending=pending;
  void promise.then(settings=>{
   if(snapshot.pending===pending){snapshot.current={scope,settings};snapshot.pending=undefined;}
  },()=>{
   if(snapshot.pending===pending)snapshot.pending=undefined;
  });
 }
 return promise;
}
