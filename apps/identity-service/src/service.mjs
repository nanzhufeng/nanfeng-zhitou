import { betterAuth } from 'better-auth';
import { admin, bearer, username } from 'better-auth/plugins';
import { getMigrations } from 'better-auth/db/migration';
import { DatabaseSync } from 'node:sqlite';
import { randomBytes, createHash } from 'node:crypto';
import { mkdirSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const digest = value => createHash('sha256').update(value).digest('hex');
const json = (value, status = 200) => Response.json(value, { status, headers: { 'Cache-Control': 'no-store' } });
const failure = (code, status = 400) => json({ code }, status);
export async function createIdentityService(root, baseURL = 'http://127.0.0.1:17365', delivery = undefined) {
  if (new URL(baseURL).hostname !== '127.0.0.1') throw new Error('Local test service must bind loopback');
  mkdirSync(root, { recursive: true, mode: 0o700 });
  const secretPath = join(root, 'service-secret');
  if (!existsSync(secretPath) && existsSync(join(root,'identity.sqlite'))) throw new Error('Existing identity database needs its original secret');
  if (!existsSync(secretPath)) writeFileSync(secretPath, randomBytes(48).toString('base64url'), { flag: 'wx', mode: 0o600 });
  const secret = readFileSync(secretPath, 'utf8');
  const db = new DatabaseSync(join(root, 'identity.sqlite'));
  db.exec('PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000;');
  const auth = betterAuth({
    baseURL, secret, database: db, trustedOrigins: [baseURL],
    emailAndPassword: { enabled: true, disableSignUp: true, minPasswordLength: 12, maxPasswordLength: 128, revokeSessionsOnPasswordReset: true,
      sendResetPassword: async ({user,token}) => {
        if(delivery)await delivery({email:user.email,token});
        else writeFileSync(join(root,'reset-'+randomBytes(12).toString('hex')+'.json'),JSON.stringify({email:user.email,token}),{flag:'wx',mode:0o600});
      } },
    plugins: [admin(), username(), bearer({ requireSignature: true })],
    advanced: { database: { generateId: () => randomBytes(16).toString('hex') } },
    session: { expiresIn: 60 * 60 * 24 * 7, cookieCache: { enabled: false } },
    telemetry: { enabled: false }, logger: { disabled: true },
  });
  const migration = await getMigrations(auth.options);
  if (migration.unsafeChanges?.length || migration.schemaProblems?.length) throw new Error('Identity schema needs review');
  await migration.runMigrations();
  db.exec(`CREATE TABLE IF NOT EXISTS nf_invites(hash TEXT PRIMARY KEY,email TEXT NOT NULL,username TEXT NOT NULL,expires INTEGER NOT NULL,consumed INTEGER, user_id TEXT);
    CREATE TABLE IF NOT EXISTS nf_rate(key TEXT PRIMARY KEY,count INTEGER NOT NULL,until_ms INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS nf_devices(id TEXT PRIMARY KEY,user_id TEXT NOT NULL,session_id TEXT NOT NULL UNIQUE,label TEXT NOT NULL,revoked INTEGER NOT NULL DEFAULT 0,token_hash TEXT NOT NULL UNIQUE,expires INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS nf_meta(id INTEGER PRIMARY KEY CHECK(id=1),authority TEXT NOT NULL);
    INSERT OR IGNORE INTO nf_meta VALUES(1,'${randomBytes(16).toString('hex')}');`);
  const authority = db.prepare('SELECT authority FROM nf_meta WHERE id=1').get().authority;
  // All API operations on this connection are serialized; BEGIN IMMEDIATE also
  // excludes other SQLite writers throughout async library credential creation.
  let queue = Promise.resolve();
  const serial = fn => { const next = queue.then(fn); queue = next.catch(() => {}); return next; };
  const limit = (key, max = 10) => {
    const now = Date.now();
    const row = db.prepare('SELECT count,until_ms FROM nf_rate WHERE key=?').get(key);
    if (row && row.until_ms > now && row.count >= max) return false;
    db.prepare('INSERT INTO nf_rate VALUES(?,1,?) ON CONFLICT(key) DO UPDATE SET count=CASE WHEN until_ms>? THEN count+1 ELSE 1 END,until_ms=CASE WHEN until_ms>? THEN until_ms ELSE excluded.until_ms END')
      .run(key, now + 60_000, now, now);
    return true;
  };
  async function session(headers) {
    const value = await auth.api.getSession({ headers, query: { disableCookieCache: true } });
    if (!value) return null;
    const device = db.prepare('SELECT * FROM nf_devices WHERE session_id=? AND user_id=? AND revoked=0').get(value.session.id, value.user.id);
    return device ? { ...value, device } : null;
  }
  const profile = value => ({ authority, user_id: value.user.id, username: value.user.username, email: value.user.email,
    device_id: value.device.id, device_label: value.device.label, verified_ms: Date.now(), expires_ms: new Date(value.session.expiresAt).getTime() });
  async function handle(request) {
    if (request.url.length > 1024 || new URL(request.url).origin !== baseURL) return failure('INVALID_ORIGIN',403);
    if (request.headers.get('origin') !== baseURL || request.headers.get('x-nanfeng-native') !== '1') return failure('INVALID_ORIGIN',403);
    const path = new URL(request.url).pathname;
    if (path === '/health' && request.method === 'GET') return json({ service: 'nanfeng-local-identity', protocol: 1 });
    if (request.method !== 'POST') return failure('NOT_FOUND',404);
    if (!limit('global',120)) return failure('RATE_LIMITED',429);
    let body;
    try { const raw = await request.text(); if (Buffer.byteLength(raw)>8192) return failure('INVALID_INPUT'); body = JSON.parse(raw); } catch { return failure('INVALID_INPUT'); }
    if (!body || Array.isArray(body) || typeof body !== 'object') return failure('INVALID_INPUT');
    // Never forward arbitrary endpoints, header overrides, owner, or admin data.
    if (Object.keys(body).some(k=>['owner','user_id','role','data','headers'].includes(k))) return failure('INVALID_INPUT');
    if (path === '/activate') {
      if (!limit('activate')) return failure('RATE_LIMITED',429);
      if (typeof body.invite !== 'string' || body.invite.length > 128 || typeof body.password !== 'string' || body.password.length<12 || body.password.length>128) return failure('INVALID_INPUT');
      const key = digest(body.invite);
      const invitation = db.prepare('SELECT * FROM nf_invites WHERE hash=? AND consumed IS NULL AND expires>?').get(key,Date.now());
      if (!invitation) return failure('INVITE_INVALID');
      db.exec('BEGIN IMMEDIATE');
      try {
        const changed=db.prepare('UPDATE nf_invites SET consumed=? WHERE hash=? AND consumed IS NULL AND expires>?').run(Date.now(),key,Date.now());
        if(changed.changes!==1) throw new Error('invitation already used');
        // Documented server-only admin API; this endpoint is NEVER publicly routed.
        // Better Auth owns password hashing and credential-account creation.
        const created = await auth.api.createUser({ body: { email: invitation.email, name: invitation.username, password: body.password,
          role: 'user', data: { username: invitation.username, displayUsername: invitation.username } } });
        db.prepare('UPDATE nf_invites SET user_id=? WHERE hash=?').run(created.user.id,key);
        db.exec('COMMIT');
        return json({ activated:true });
      } catch { db.exec('ROLLBACK'); return failure('ACTIVATION_FAILED'); }
    }
    if (path === '/login') {
      if(typeof body.identifier!=='string'||body.identifier.length>254||typeof body.password!=='string'||body.password.length>128||typeof body.device_label!=='string'||body.device_label.length<1||body.device_label.length>64)return failure('INVALID_INPUT');
      const identifier=body.identifier.trim().toLowerCase();
      if(!limit('login:'+digest(identifier),5))return failure('RATE_LIMITED',429);
      const api = identifier.includes('@') ? '/sign-in/email' : '/sign-in/username';
      const loginBody = identifier.includes('@') ? {email:identifier,password:body.password} : {username:identifier,password:body.password};
      const result=await auth.handler(new Request(baseURL+'/api/auth'+api,{method:'POST',headers:{'Content-Type':'application/json',Origin:baseURL},body:JSON.stringify(loginBody)}));
      if(!result.ok)return failure('INVALID_CREDENTIALS',401);
      const token=result.headers.get('set-auth-token');
      if(!token)return failure('AUTH_PROTOCOL',503);
      const headers=new Headers({Authorization:'Bearer '+token,Origin:baseURL});
      const value=await auth.api.getSession({headers,query:{disableCookieCache:true}});
      if(!value)return failure('AUTH_PROTOCOL',503);
      const device={id:randomBytes(16).toString('hex'),label:body.device_label};
      db.prepare('INSERT INTO nf_devices(id,user_id,session_id,label,token_hash,expires) VALUES(?,?,?,?,?,?)').run(device.id,value.user.id,value.session.id,device.label,digest(token),new Date(value.session.expiresAt).getTime());
      return json({ ...profile({...value,device}), token });
    }
    if(path==='/request-reset') {
      if(!limit('reset-request',5))return failure('RATE_LIMITED',429);
      if(typeof body.email!=='string'||body.email.length>254)return failure('INVALID_INPUT');
      try {await auth.api.requestPasswordReset({body:{email:body.email,redirectTo:baseURL+'/reset'}});}catch{}
      return json({accepted:true});
    }
    if(path==='/reset-password') {
      if(!limit('reset',5))return failure('RATE_LIMITED',429);
      if(typeof body.token!=='string'||body.token.length>256||typeof body.password!=='string'||body.password.length<12||body.password.length>128)return failure('INVALID_INPUT');
      try {await auth.api.resetPassword({body:{token:body.token,newPassword:body.password}});return json({reset:true});}catch{return failure('RESET_INVALID');}
    }
    const value=await session(request.headers);
    if(!value){
      const presented=(request.headers.get('authorization')??'').replace(/^Bearer /i,'');
      const known=db.prepare('SELECT revoked,expires FROM nf_devices WHERE token_hash=?').get(digest(presented));
      return failure(known?.revoked ? 'DEVICE_REVOKED' : known && known.expires<=Date.now() ? 'SESSION_EXPIRED' : 'SESSION_INVALID',401);
    }
    if(path==='/session')return json(profile(value));
    if(path==='/devices')return json({devices:db.prepare('SELECT d.id,d.label,d.revoked,CASE WHEN s.id IS NOT NULL THEN 1 ELSE 0 END AS active FROM nf_devices d LEFT JOIN session s ON s.id=d.session_id WHERE d.user_id=? ORDER BY d.rowid').all(value.user.id)});
    if(path==='/revoke') {
      const target=db.prepare('SELECT * FROM nf_devices WHERE id=? AND user_id=?').get(body.device_id ?? '',value.user.id);
      if(!target)return failure('DEVICE_NOT_FOUND',404);
      db.exec('BEGIN IMMEDIATE');
      try {
        // Use the library's authoritative ownership check and session deletion.
        const row=db.prepare('SELECT token FROM session WHERE id=? AND userId=?').get(target.session_id,value.user.id);
        if(row)await auth.api.revokeSession({headers:request.headers,body:{token:row.token}});
        db.prepare('UPDATE nf_devices SET revoked=1 WHERE id=?').run(target.id); db.exec('COMMIT');
      }catch{db.exec('ROLLBACK');return failure('REVOKE_FAILED',503);}
      return json({revoked:true});
    }
    if(path==='/logout') {
      const result=await auth.handler(new Request(baseURL+'/api/auth/sign-out',{method:'POST',headers:request.headers,body:'{}'}));
      if(!result.ok)return failure('LOGOUT_FAILED',503);
      return json({signed_out:true});
    }
    return failure('NOT_FOUND',404);
  }
  return {
    handle: request => serial(()=>handle(request)).catch(()=>failure('SERVICE_FAILURE',503)),
    issueInvite: (email, name, expires=Date.now()+3600_000) => serial(()=>{
      if(!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)||! /^[a-z0-9_]{3,30}$/.test(name))throw new Error('Invalid invitation subject');
      const token=randomBytes(32).toString('base64url');
      db.prepare('INSERT INTO nf_invites(hash,email,username,expires) VALUES(?,?,?,?)').run(digest(token),email.toLowerCase(),name,expires);
      return token;
    }),
    close:()=>serial(()=>db.close()),
    authority,
  };
}
