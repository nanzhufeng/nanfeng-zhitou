import {isAccountAvatarSource} from './AccountAvatar';
type Receipt={google_account?:boolean;google_avatar?:string|null;profile?:{authority:string;user_id:string}|null};
/** A missing optional avatar in a same-identity receipt is not an avatar deletion. */
export function retainVerifiedAccountAvatar<T extends Receipt>(next:T,previous:Receipt|null,action:string):T{
 if(['logout','google_login','login','reset_password'].includes(action)||!next.google_account||!previous?.google_account||!next.profile||!previous.profile||next.profile.authority!==previous.profile.authority||next.profile.user_id!==previous.profile.user_id||next.google_avatar!=null||!isAccountAvatarSource(previous.google_avatar))return next;
 return {...next,google_avatar:previous.google_avatar};
}
