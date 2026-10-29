import { randomBytes } from 'node:crypto';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createIdentityService } from './service.mjs';
import { preparePrivateRoot } from './runtime.mjs';
const [email,username]=process.argv.slice(2);
if(!email||!username)throw new Error('Usage: node src/invite.mjs email username (no secrets on command line)');
const root=preparePrivateRoot();const service=await createIdentityService(root);
try {
  const invitation=await service.issueInvite(email,username);
  const target=join(root,'invite-'+randomBytes(8).toString('hex')+'.txt');
  writeFileSync(target,invitation,{flag:'wx',mode:0o600});
  console.log('Invitation saved to restricted local file: '+target);
}finally{await service.close();}
